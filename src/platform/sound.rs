//! The stream stays on the UI thread. The callback owns only immutable PCM
//! and atomics, never the desktop or its windows.
use crate::{
    audio::Mixer,
    sound::{Editor, Frame, MAX_FRAMES},
};
use cpal::{
    SampleFormat, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    cell::RefCell,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed},
    },
};

thread_local! {
    static STREAMS:RefCell<Vec<(Weak<State>,Stream)>>=const{RefCell::new(Vec::new())};
}
struct State {
    cursor: AtomicUsize,
    stopped: AtomicBool,
    repeat: AtomicBool,
    volume: [AtomicU32; 2],
    error: Mutex<Option<String>>,
    recording: Option<Mutex<Vec<Frame>>>,
}
#[derive(Clone)]
pub struct Transport(Arc<State>);
impl Transport {
    fn new(recording: bool) -> Self {
        Self(Arc::new(State {
            cursor: AtomicUsize::new(0),
            stopped: AtomicBool::new(false),
            repeat: AtomicBool::new(false),
            volume: [AtomicU32::new(0), AtomicU32::new(0)],
            error: Mutex::new(None),
            recording: recording.then(|| Mutex::new(Vec::with_capacity(MAX_FRAMES))),
        }))
    }
    pub fn stop(&self) {
        self.0.stopped.store(true, Relaxed);
    }
    pub fn finished(&self) -> bool {
        self.0.stopped.load(Relaxed)
    }
    pub fn cursor(&self) -> usize {
        self.0.cursor.load(Relaxed)
    }
    pub fn error(&self) -> Option<String> {
        self.0.error.lock().ok()?.take()
    }
    pub fn take_recording(&self) -> Option<Vec<Frame>> {
        Some(std::mem::take(
            &mut *self.0.recording.as_ref()?.lock().ok()?,
        ))
    }
    pub fn recording(&self) -> bool {
        self.0.recording.is_some()
    }
    pub fn update(&self, mixer: &Mixer, repeat: bool) {
        self.0.repeat.store(repeat, Relaxed);
        for i in 0..2 {
            let gain = if self.recording() {
                mixer.input[i]
            } else if mixer.mute {
                0.
            } else {
                mixer.output[i]
            };
            self.0.volume[i].store(gain.to_bits(), Relaxed);
        }
    }
    fn attach(&self, stream: Stream) -> Result<(), String> {
        stream.play().map_err(|e| e.to_string())?;
        STREAMS.with_borrow_mut(|v| v.push((Arc::downgrade(&self.0), stream)));
        Ok(())
    }
    fn on_error(&self) -> impl FnMut(cpal::StreamError) + Send + 'static {
        let weak = Arc::downgrade(&self.0);
        move |error| {
            if let Some(s) = weak.upgrade() {
                if let Ok(mut err) = s.error.lock() {
                    *err = Some(error.to_string());
                }
                s.stopped.store(true, Relaxed);
            }
        }
    }
    pub fn play(editor: &Editor, mixer: &Mixer) -> Result<Self, String> {
        #[cfg(target_os = "android")]
        if !crate::platform::android::hardware_audio() {
            return Err("Enable hardware audio in the Android launcher to play clips".into());
        }
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No audio output device")?;
        let cfg = device.default_output_config().map_err(|e| e.to_string())?;
        let transport = Self::new(false);
        transport.update(mixer, editor.repeat);
        let data = editor.frames.clone();
        let range = editor.selection.clone();
        let step = editor.rate as f64 / cfg.sample_rate().0 as f64;
        let mut position = range.start as f64;
        let channels = cfg.channels() as usize;
        let weak = Arc::downgrade(&transport.0);
        let mut next = move || {
            let Some(state) = weak.upgrade() else {
                return [0.; 2];
            };
            if state.stopped.load(Relaxed) {
                return [0.; 2];
            }
            if position >= range.end as f64 {
                if !state.repeat.load(Relaxed) {
                    state.stopped.store(true, Relaxed);
                    return [0.; 2];
                }
                position =
                    range.start as f64 + (position - range.start as f64) % range.len() as f64;
            }
            let i = position as usize;
            let f = position.fract() as f32;
            let sample = std::array::from_fn(|ch| {
                let a = data[i][ch] as f32;
                let b = data[(i + 1).min(range.end - 1)][ch] as f32;
                (a + (b - a) * f) / 32768. * f32::from_bits(state.volume[ch].load(Relaxed))
            });
            position += step;
            state.cursor.store(i, Relaxed);
            sample
        };
        macro_rules! output {
            ($ty:ty) => {
                device.build_output_stream(
                    &cfg.config(),
                    move |buf: &mut [$ty], _| {
                        for frame in buf.chunks_exact_mut(channels) {
                            let sample = next();
                            for (i, v) in frame.iter_mut().enumerate() {
                                let x = if channels == 1 {
                                    (sample[0] + sample[1]) * 0.5
                                } else {
                                    sample.get(i).copied().unwrap_or(0.)
                                };
                                *v = <$ty as cpal::FromSample<f32>>::from_sample_(x);
                            }
                        }
                    },
                    transport.on_error(),
                    None,
                )
            };
        }
        let stream = match cfg.sample_format() {
            SampleFormat::F32 => output!(f32),
            SampleFormat::I16 => output!(i16),
            SampleFormat::U16 => output!(u16),
            _ => return Err("Unsupported output device format".into()),
        }
        .map_err(|e| e.to_string())?;
        transport.attach(stream)?;
        Ok(transport)
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub fn microphone(mixer: &Mixer) -> Result<(Self, u32), String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("No audio input device")?;
        let cfg = device.default_input_config().map_err(|e| e.to_string())?;
        let rate = cfg.sample_rate().0;
        if !(8000..=96000).contains(&rate) {
            return Err("Choose a device with an 8–96 kHz input rate".into());
        }
        let transport = Self::new(true);
        transport.update(mixer, false);
        let channels = cfg.channels() as usize;
        let weak = Arc::downgrade(&transport.0);
        macro_rules! input {
            ($ty:ty) => {
                device.build_input_stream(
                    &cfg.config(),
                    move |buf: &[$ty], _| {
                        let Some(state) = weak.upgrade() else { return };
                        if state.stopped.load(Relaxed) {
                            return;
                        }
                        let Some(mut data) =
                            state.recording.as_ref().and_then(|v| v.try_lock().ok())
                        else {
                            return;
                        };
                        for frame in buf.chunks_exact(channels) {
                            if data.len() >= MAX_FRAMES {
                                state.stopped.store(true, Relaxed);
                                break;
                            }
                            data.push(std::array::from_fn(|ch| {
                                let x = <f32 as cpal::FromSample<$ty>>::from_sample_(
                                    frame[ch % channels],
                                );
                                (x * 32767. * f32::from_bits(state.volume[ch].load(Relaxed))) as i16
                            }));
                        }
                        state.cursor.store(data.len(), Relaxed);
                    },
                    transport.on_error(),
                    None,
                )
            };
        }
        let stream = match cfg.sample_format() {
            SampleFormat::F32 => input!(f32),
            SampleFormat::I16 => input!(i16),
            SampleFormat::U16 => input!(u16),
            _ => return Err("Unsupported microphone format".into()),
        }
        .map_err(|e| e.to_string())?;
        transport.attach(stream)?;
        Ok((transport, rate))
    }
}
pub fn reap() {
    STREAMS.with_borrow_mut(|v| {
        v.retain(|(weak, _)| weak.upgrade().is_some_and(|s| !s.stopped.load(Relaxed)))
    });
}
