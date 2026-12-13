//! SoundEditor works in stereo frames. Sessions keep the PCM, never device handles.
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{io::Cursor, ops::Range, sync::Arc};
pub type Frame = [i16; 2];
pub const RATE: u32 = 48000;
pub const MAX_FRAMES: usize = RATE as usize * 30;

#[derive(Clone)]
pub struct Editor {
    peaks: Vec<[(i16, i16); 2]>,
    peak_view: Range<usize>,
    pub frames: Arc<Vec<Frame>>,
    pub rate: u32,
    pub selection: Range<usize>,
    pub view: Range<usize>,
    pub repeat: bool,
    pub undo: Option<(Arc<Vec<Frame>>, u32)>,
    pub capture: Option<(f64, u32)>,
    pub mic: bool,
    pub anchor: usize,
    pub transport: Option<crate::platform::sound::Transport>,
}
impl Default for Editor {
    fn default() -> Self {
        let frames = (0..RATE * 2)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let sample = |f: f32| {
                    let phase = std::f32::consts::TAU * f * t;
                    ((phase.sin() + 0.44 * (phase * 2.01).sin() + 0.18 * (phase * 3.91).sin())
                        * (t * 180.).min(1.)
                        * (-2.7 * t).exp()
                        * 19000.) as i16
                };
                [sample(330.), sample(332.)]
            })
            .collect();
        Self::new(frames, RATE)
    }
}
impl Editor {
    pub fn new(frames: Vec<Frame>, rate: u32) -> Self {
        let len = frames.len();
        Self {
            peaks: Vec::new(),
            peak_view: 0..0,
            frames: Arc::new(frames),
            rate,
            selection: 0..len,
            view: 0..len,
            repeat: false,
            capture: None,
            mic: false,
            anchor: 0,
            undo: None,
            transport: None,
        }
    }
    // A repaint or moving playhead should cost only one pass over screen columns.
    pub fn columns(&mut self, count: usize) -> &[[(i16, i16); 2]] {
        if self.peaks.len() != count || self.peak_view != self.view {
            self.peaks.clear();
            self.peak_view = self.view.clone();
            let boundary = |x: usize| {
                self.view.start + (self.view.len() as u64 * x as u64 / count as u64) as usize
            };
            for x in 0..count {
                let start = boundary(x);
                let end = boundary(x + 1).max(start + 1);
                self.peaks.push(std::array::from_fn(|ch| {
                    self.frames[start..end]
                        .iter()
                        .fold((i16::MAX, i16::MIN), |(lo, hi), f| {
                            (lo.min(f[ch]), hi.max(f[ch]))
                        })
                }));
            }
        }
        &self.peaks
    }
    pub fn open(data: &[u8]) -> Result<Self, String> {
        let mut reader = hound::WavReader::new(Cursor::new(data)).map_err(|e| e.to_string())?;
        let spec = reader.spec();
        if !(1..=2).contains(&spec.channels)
            || spec.bits_per_sample != 16
            || spec.sample_format != hound::SampleFormat::Int
            || !(8000..=96000).contains(&spec.sample_rate)
        {
            return Err("Choose 16-bit PCM WAV, mono or stereo, 8–96 kHz".into());
        }
        if reader.duration() == 0 || reader.duration() as usize > MAX_FRAMES {
            return Err("Choose a nonempty WAV up to 1,440,000 frames".into());
        }
        let mut frames = Vec::with_capacity(reader.duration() as usize);
        let mut samples = reader.samples::<i16>();
        while let Some(sample) = samples.next() {
            let left = sample.map_err(|e| e.to_string())?;
            let right = if spec.channels == 2 {
                samples
                    .next()
                    .ok_or("Incomplete stereo frame")?
                    .map_err(|e| e.to_string())?
            } else {
                left
            };
            frames.push([left, right]);
        }
        Ok(Self::new(frames, spec.sample_rate))
    }
    pub fn wav(&self) -> Result<Vec<u8>, String> {
        let mut out = Cursor::new(Vec::with_capacity(self.frames.len() * 4 + 44));
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: self.rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut out, spec).map_err(|e| e.to_string())?;
        for sample in self.frames.iter().flatten() {
            writer.write_sample(*sample).map_err(|e| e.to_string())?;
        }
        writer.finalize().map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }
    pub fn finish_capture(&mut self, now: f64, mixer: &crate::audio::Mixer) -> bool {
        let Some((start, rate)) = self.capture.take() else {
            return false;
        };
        let frames = if let Some(mic) = self.transport.take() {
            mic.stop();
            mic.take_recording().unwrap_or_default()
        } else {
            let length = (((now - start) * rate as f64) as usize).min(MAX_FRAMES);
            (0..length)
                .map(|i| {
                    std::array::from_fn(|channel| {
                        let freq = if channel == 0 { 440. } else { 660. };
                        let phase = i as f32 * freq * std::f32::consts::TAU / rate as f32;
                        (phase.sin() * 6553. * mixer.input[channel]) as i16
                    })
                })
                .collect()
        };
        if frames.is_empty() {
            return false;
        }
        self.undo = Some((self.frames.clone(), self.rate));
        self.rate = rate;
        self.peaks.clear();
        self.frames = Arc::new(frames);
        self.view = 0..self.frames.len();
        self.selection = self.view.clone();
        true
    }
    pub fn stop(&mut self) {
        if let Some(transport) = self.transport.take() {
            transport.stop();
        }
    }
    pub fn zoom(&mut self, length: usize) {
        let length = length.max(1).min(self.frames.len());
        let start = (self.selection.start + self.selection.len() / 2)
            .saturating_sub(length / 2)
            .min(self.frames.len() - length);
        self.view = start..start + length;
    }
    pub fn change(&mut self, edit: Edit) {
        self.peaks.clear();
        self.stop();
        if matches!(edit, Edit::Undo) {
            if let Some(previous) = self.undo.take() {
                (self.frames, self.rate) = previous;
            } else {
                return;
            }
        } else {
            self.undo = Some((self.frames.clone(), self.rate));
            let range = self.selection.clone();
            if matches!(edit, Edit::Trim) {
                self.frames = Arc::new(self.frames[range].to_vec());
            } else {
                let part = &mut Arc::make_mut(&mut self.frames)[range];
                match edit {
                    Edit::Reverse => part.reverse(),
                    Edit::Silence => part.fill([0, 0]),
                    Edit::Normalize => {
                        let peak = part
                            .iter()
                            .flatten()
                            .map(|x| x.unsigned_abs())
                            .max()
                            .unwrap_or(0)
                            .max(1);
                        for x in part.iter_mut().flatten() {
                            *x = (*x as i32 * 32767 / i32::from(peak)) as i16;
                        }
                    }
                    Edit::FadeIn | Edit::FadeOut => {
                        let n = part.len().saturating_sub(1).max(1);
                        for (i, f) in part.iter_mut().enumerate() {
                            let k = if matches!(edit, Edit::FadeIn) {
                                i
                            } else {
                                n - i
                            };
                            for x in f {
                                *x = (*x as f32 * k as f32 / n as f32) as i16;
                            }
                        }
                    }
                    _ => unreachable!(),
                }
                return;
            }
        }
        self.view = 0..self.frames.len();
        self.selection = self.view.clone();
    }
}
#[derive(Clone, Copy)]
pub enum Edit {
    Trim,
    Reverse,
    FadeIn,
    FadeOut,
    Silence,
    Normalize,
    Undo,
}

impl serde::Serialize for Editor {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(self.wav().map_err(serde::ser::Error::custom)?))
    }
}
impl<'de> serde::Deserialize<'de> for Editor {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let data = String::deserialize(d)?;
        let bytes = STANDARD.decode(data).map_err(serde::de::Error::custom)?;
        Self::open(&bytes).map_err(serde::de::Error::custom)
    }
}
