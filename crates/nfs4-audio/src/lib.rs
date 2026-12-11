//! Offline, sample-accurate audio mixing.
//!
//! Design (see `docs/REBUILD_ARCHITECTURE.md` §7):
//! * the audio callback thread owns the `Mixer` and an `EventQueue`;
//! * game code pushes timestamped commands (`at_frame`), never plays directly;
//! * `render()` writes interleaved stereo `f32` and advances the sample clock.
//!
//! The module is deterministic and device-free, so it can be unit-tested and
//! rendered to a WAV in CI without an audio device.

pub mod bank;
pub mod device;
pub mod spatial;

use std::collections::BinaryHeap;
use std::sync::Arc;

pub const DEFAULT_SAMPLE_RATE: u32 = 48_000;

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("sample has no frames")]
    EmptySample,
    #[error("invalid loop range {start}..{end} for {len} frames")]
    BadLoop {
        start: usize,
        end: usize,
        len: usize,
    },
    #[error("sample rate must be positive")]
    BadRate,
    #[error(transparent)]
    Asset(#[from] nfs4_assets::AssetError),
    #[error("audio device: {0}")]
    Device(String),
}

/// A decoded, loopable stereo sample at the mixer rate.
#[derive(Debug, Clone)]
pub struct Sample {
    /// Interleaved stereo `f32` frames (left, right, ...).
    pub frames: Vec<f32>,
    pub loop_start: usize,
    pub loop_end: usize,
}

impl Sample {
    pub fn new(frames: Vec<f32>) -> Result<Self, AudioError> {
        if frames.is_empty() || !frames.len().is_multiple_of(2) {
            return Err(AudioError::EmptySample);
        }
        let n = frames.len() / 2;
        Ok(Self {
            frames,
            loop_start: 0,
            loop_end: n,
        })
    }

    pub fn from_mono(samples: &[f32]) -> Result<Self, AudioError> {
        if samples.is_empty() {
            return Err(AudioError::EmptySample);
        }
        let mut frames = Vec::with_capacity(samples.len() * 2);
        for s in samples {
            frames.push(*s);
            frames.push(*s);
        }
        Self::new(frames)
    }

    pub fn with_loop(mut self, start: usize, end: usize) -> Result<Self, AudioError> {
        let len = self.len();
        if start >= end || end > len {
            return Err(AudioError::BadLoop { start, end, len });
        }
        self.loop_start = start;
        self.loop_end = end;
        Ok(self)
    }

    pub fn len(&self) -> usize {
        self.frames.len() / 2
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

/// One playing voice. `position` is in sample frames (fractional for pitch).
#[derive(Debug, Clone)]
pub struct Voice {
    pub id: u64,
    pub sample: Arc<Sample>,
    pub position: f64,
    /// Playback rate multiplier (1.0 = original pitch).
    pub rate: f64,
    pub gain: f32,
    /// -1.0 = hard left, 0.0 = centre, 1.0 = hard right.
    pub pan: f32,
    pub looping: bool,
    pub playing: bool,
}

impl Voice {
    pub fn new(sample: Arc<Sample>) -> Self {
        Self {
            id: 0,
            sample,
            position: 0.0,
            rate: 1.0,
            gain: 1.0,
            pan: 0.0,
            looping: false,
            playing: true,
        }
    }
}

/// Constant-power pan gains for `pan` in [-1, 1].
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0);
    let angle = (p + 1.0) * std::f32::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

#[derive(Debug, Default)]
/// Small Schroeder reverb (4 combs + 2 allpass per channel).
#[allow(clippy::chunks_exact_to_as_chunks)]
pub struct Reverb {
    combs: Vec<(Vec<f32>, usize)>,
    allpass: Vec<(Vec<f32>, usize)>,
    #[allow(dead_code)]
    damp: f32,
}

impl Reverb {
    pub fn new(rate: u32) -> Self {
        let r = rate as f32 / 44100.0;
        let comb_ms = [29.7f32, 37.1, 41.1, 43.7];
        let ap_ms = [5.0f32, 1.7];
        let combs = comb_ms
            .iter()
            .map(|ms| {
                let n = ((ms / 1000.0) * rate as f32 * r).max(1.0) as usize;
                (vec![0.0f32; n], 0usize)
            })
            .collect();
        let allpass = ap_ms
            .iter()
            .map(|ms| {
                let n = ((ms / 1000.0) * rate as f32 * r).max(1.0) as usize;
                (vec![0.0f32; n], 0usize)
            })
            .collect();
        Self {
            combs,
            allpass,
            damp: 0.6,
        }
    }

    fn process(&mut self, frame: &mut [f32], wet: f32) {
        if frame.len() < 2 {
            return;
        }
        let mut mono = (frame[0] + frame[1]) * 0.5;
        let feedback = 0.82;
        let mut acc = 0.0;
        for (buf, idx) in self.combs.iter_mut() {
            let out = buf[*idx];
            buf[*idx] = mono + out * feedback;
            *idx = (*idx + 1) % buf.len();
            acc += out;
        }
        acc *= 0.25;
        for (buf, idx) in self.allpass.iter_mut() {
            let out = buf[*idx];
            let input = acc;
            buf[*idx] = input + out * 0.5;
            *idx = (*idx + 1) % buf.len();
            acc = out - input * 0.5;
        }
        mono = frame[0] * (1.0 - wet) + (mono * 0.3 + acc) * wet;
        frame[0] = mono;
        frame[1] = mono;
    }
}

#[allow(clippy::chunks_exact_to_as_chunks)]
pub struct Mixer {
    voices: Vec<Voice>,
    next_voice_id: u64,
    pub master_gain: f32,
    /// Frames rendered so far; the authoritative audio clock.
    pub frame_clock: u64,
    pub reverb: Option<Reverb>,
    pub reverb_wet: f32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    pub fn new() -> Self {
        Self {
            voices: Vec::new(),
            next_voice_id: 1,
            master_gain: 1.0,
            frame_clock: 0,
            reverb: None,
            reverb_wet: 0.0,
        }
    }

    pub fn voices(&self) -> &[Voice] {
        &self.voices
    }

    pub fn add(&mut self, voice: Voice) {
        self.voices.push(voice);
    }

    /// Add a voice and return its stable id.
    pub fn add_tracked(&mut self, mut voice: Voice) -> u64 {
        let id = self.next_voice_id;
        self.next_voice_id += 1;
        voice.id = id;
        self.voices.push(voice);
        id
    }

    /// Mutate a voice by id (rate/gain for engine loops).
    pub fn voice_mut(&mut self, id: u64) -> Option<&mut Voice> {
        self.voices.iter_mut().find(|v| v.id == id)
    }

    pub fn stop_voice(&mut self, id: u64) {
        if let Some(v) = self.voice_mut(id) {
            v.playing = false;
        }
    }

    pub fn stop_all(&mut self) {
        for v in &mut self.voices {
            v.playing = false;
        }
    }

    /// Render `out.len() / 2` stereo frames, advancing the clock.
    pub fn set_reverb(&mut self, rate: u32, wet: f32) {
        if wet <= 0.0 {
            self.reverb = None;
            self.reverb_wet = 0.0;
            return;
        }
        if self.reverb.is_none() {
            self.reverb = Some(Reverb::new(rate));
        }
        self.reverb_wet = wet.clamp(0.0, 1.0);
    }

    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let frames = out.len() / 2;
        for voice in &mut self.voices {
            if !voice.playing {
                continue;
            }
            Self::render_voice(voice, &mut out[..frames * 2]);
        }
        let gain = self.master_gain;
        for s in out.iter_mut() {
            *s = (*s * gain).clamp(-1.0, 1.0);
        }
        if let Some(reverb) = self.reverb.as_mut() {
            if self.reverb_wet > 0.0 {
                for frame in out.chunks_exact_mut(2) {
                    reverb.process(frame, self.reverb_wet);
                }
            }
        }
        self.frame_clock += frames as u64;
        self.voices.retain(|v| v.playing);
    }

    fn render_voice(voice: &mut Voice, out: &mut [f32]) {
        let len = voice.sample.len();
        if len == 0 {
            voice.playing = false;
            return;
        }
        let (gl, gr) = pan_gains(voice.pan);
        let frames_out = out.len() / 2;
        for i in 0..frames_out {
            if !voice.playing {
                break;
            }
            // Wrap / stop at the end.
            if voice.position >= len as f64 {
                if voice.looping {
                    let span = (voice.sample.loop_end - voice.sample.loop_start).max(1) as f64;
                    voice.position = voice.sample.loop_start as f64
                        + (voice.position - voice.sample.loop_end as f64).rem_euclid(span);
                } else {
                    voice.playing = false;
                    break;
                }
            }
            let idx = voice.position.floor() as usize;
            let frac = (voice.position - idx as f64) as f32;
            let (l0, r0) = if idx < len {
                (
                    voice.sample.frames[idx * 2],
                    voice.sample.frames[idx * 2 + 1],
                )
            } else {
                (0.0, 0.0)
            };
            let (l1, r1) = if idx + 1 < len {
                (
                    voice.sample.frames[(idx + 1) * 2],
                    voice.sample.frames[(idx + 1) * 2 + 1],
                )
            } else {
                (l0, r0)
            };
            let l = l0 + (l1 - l0) * frac;
            let r = r0 + (r1 - r0) * frac;
            let g = voice.gain;
            out[i * 2] += l * g * gl;
            out[i * 2 + 1] += r * g * gr;
            voice.position += voice.rate;
        }
    }
}

/// Time-stamped audio command; `at_frame` uses the mixer clock.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioCommand {
    Play {
        name: String,
        gain: f32,
        pan: f32,
        looping: bool,
    },
    StopAll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioEvent {
    pub at_frame: u64,
    pub command: AudioCommand,
}

impl Eq for AudioEvent {}

impl PartialOrd for AudioEvent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AudioEvent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Reverse order: BinaryHeap is a max-heap, we need the earliest event.
        other.at_frame.cmp(&self.at_frame)
    }
}

/// Sample-accurate event schedule owned by the audio thread.
#[derive(Debug, Default)]
pub struct EventQueue {
    events: BinaryHeap<AudioEvent>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self {
            events: BinaryHeap::new(),
        }
    }

    pub fn push(&mut self, event: AudioEvent) {
        self.events.push(event);
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Pop every event due at or before `frame` (inclusive), with timestamps.
    pub fn pop_due(&mut self, frame: u64) -> Vec<(u64, AudioCommand)> {
        let mut due = Vec::new();
        while let Some(top) = self.events.peek() {
            if top.at_frame > frame {
                break;
            }
            let event = self.events.pop().expect("peeked");
            due.push((event.at_frame, event.command));
        }
        due
    }
}

#[cfg(test)]
mod reverb_tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn reverb_produces_a_decaying_tail() {
        let frames = 4800 * 2;
        let mut data = vec![0.0f32; frames];
        for s in data.iter_mut().take(2) {
            *s = 0.8;
        }
        let sample = Arc::new(Sample::new(data).unwrap());
        let mut mixer = Mixer::new();
        let v = Voice::new(sample);
        mixer.add(v);
        mixer.set_reverb(48000, 0.5);
        let mut out = vec![0.0f32; 4800 * 2];
        mixer.render(&mut out);
        let early: f32 = out[0..200].iter().map(|s| s.abs()).sum();
        let late: f32 = out[2000..4000].iter().map(|s| s.abs()).sum();
        assert!(early > 0.0, "impulse should be audible");
        assert!(late > 0.0, "reverb tail should be present");
        assert!(late < early, "tail should decay");
    }
}
