//! Virtual stereo mixer state and generated PCM test signal, independent of UI.
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub struct Mixer {
    pub input: [f32; 2],
    pub output: [f32; 2],
    pub mute: bool,
    pub monitor: bool,
    pub meter: bool,
    #[serde(skip)]
    pub test_tone: bool,
    #[serde(skip)]
    pub output_available: bool,
    #[serde(skip)]
    pub editor_peak: [f32; 2],
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            input: [0.5; 2],
            output: [0.65; 2],
            mute: false,
            monitor: true,
            meter: true,
            test_tone: false,
            output_available: false,
            editor_peak: [0.; 2],
        }
    }
}
impl Mixer {
    pub fn valid(&self) -> bool {
        self.input
            .iter()
            .chain(&self.output)
            .all(|v| v.is_finite() && (0. ..=1.).contains(v))
    }
    pub fn gain(&self, channel: usize) -> f32 {
        if self.mute || !self.monitor || !self.test_tone {
            0.
        } else {
            self.input[channel] * self.output[channel]
        }
    }
    pub fn level_db(&self, channel: usize, output: bool) -> f32 {
        let gain = if output {
            self.gain(channel)
        } else if self.test_tone {
            self.input[channel]
        } else {
            0.
        };
        let signal = if output && !self.mute {
            self.editor_peak[channel] * self.output[channel]
        } else {
            0.
        };
        20. * signal
            .max(0.2 * gain / std::f32::consts::SQRT_2)
            .max(0.001)
            .log10()
    }
}
/// One second of stereo PCM. One channel carries a sine, the other is silent.
pub fn tone_wav(channel: usize) -> Vec<u8> {
    let rate = 44_100_u32;
    let bytes = rate * 4;
    let mut wav = Vec::with_capacity(bytes as usize + 44);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(bytes + 36).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 4).to_le_bytes());
    wav.extend_from_slice(&4_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    let frequency = if channel == 0 { 440. } else { 660. };
    for frame in 0..rate {
        let sample = ((frame as f32 * frequency * std::f32::consts::TAU / rate as f32).sin()
            * 0.2
            * i16::MAX as f32) as i16;
        for side in 0..2 {
            wav.extend_from_slice(&if side == channel { sample } else { 0 }.to_le_bytes());
        }
    }
    wav
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stereo_mixer_mutes_and_restores_without_changing_levels() {
        let mut mixer = Mixer {
            test_tone: true,
            ..Mixer::default()
        };
        assert_eq!(mixer.gain(0), 0.325);
        mixer.mute = true;
        assert_eq!(mixer.gain(0), 0.);
        assert_eq!(mixer.level_db(0, true), -60.);
        mixer.mute = false;
        assert_eq!(mixer.gain(0), 0.325);
        let saved = serde_json::to_string(&mixer).unwrap();
        assert!(!serde_json::from_str::<Mixer>(&saved).unwrap().test_tone);
    }
    #[test]
    fn pcm_signal_has_stereo_isolation() {
        let wav = tone_wav(0);
        assert_eq!(&wav[..4], b"RIFF");
        assert!(wav[44..].chunks_exact(4).all(|frame| frame[2..] == [0, 0]));
        assert!(wav[44..].chunks_exact(4).any(|frame| frame[..2] != [0, 0]));
    }
}
