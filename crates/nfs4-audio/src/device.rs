//! SDL3 playback device driving the offline mixer.
//!
//! The callback thread owns `AudioState` behind a mutex (v1; the architecture
//! target is a lock-free queue). Events are timestamped on the mixer clock and
//! applied at buffer granularity.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use sdl3::audio::{AudioFormat, AudioSpec, AudioStream};
use sdl3::Sdl;

use crate::{
    AudioCommand, AudioError, AudioEvent, EventQueue, Mixer, Sample, Voice, DEFAULT_SAMPLE_RATE,
};

/// State shared between the game thread and the audio callback.
pub struct AudioState {
    pub mixer: Mixer,
    pub queue: EventQueue,
    pub clips: HashMap<String, Arc<Sample>>,
    scratch: Vec<f32>,
}

impl AudioState {
    pub fn new(rate: u32) -> Self {
        let _ = rate;
        Self {
            mixer: Mixer::new(),
            queue: EventQueue::new(),
            clips: HashMap::new(),
            scratch: Vec::new(),
        }
    }

    pub fn add_clip(&mut self, name: impl Into<String>, sample: Arc<Sample>) {
        self.clips.insert(name.into(), sample);
    }

    pub fn push(&mut self, event: AudioEvent) {
        self.queue.push(event);
    }

    /// Start a looping clip immediately and return its voice id.
    pub fn play_looping(&mut self, name: &str, gain: f32, pan: f32) -> Option<u64> {
        let sample = self.clips.get(name).cloned()?;
        let mut voice = Voice::new(sample);
        voice.gain = gain;
        voice.pan = pan;
        voice.looping = true;
        Some(self.mixer.add_tracked(voice))
    }

    /// Play a one-shot clip immediately and return its voice id.
    pub fn play_once(&mut self, name: &str, gain: f32, pan: f32) -> Option<u64> {
        let sample = self.clips.get(name).cloned()?;
        let mut voice = Voice::new(sample);
        voice.gain = gain;
        voice.pan = pan;
        voice.looping = false;
        Some(self.mixer.add_tracked(voice))
    }

    pub fn set_voice(&mut self, id: u64, rate: f32, gain: f32) {
        if let Some(v) = self.mixer.voice_mut(id) {
            v.rate = rate.clamp(0.25, 4.0) as f64;
            v.gain = gain.clamp(0.0, 1.0);
        }
    }

    /// Apply due events sample-accurately and render interleaved stereo.
    ///
    /// The buffer is split at each event frame, so a command scheduled at
    /// `frame_clock + 5` starts exactly 5 frames into the callback.
    pub fn process(&mut self, frames: usize) -> &[f32] {
        self.scratch.resize(frames * 2, 0.0);
        let start = self.mixer.frame_clock;
        let end = start + frames as u64;
        let due = self.queue.pop_due(end);
        let mut cursor = 0usize;
        for (at, command) in due {
            let offset = at.saturating_sub(start).min(frames as u64) as usize;
            if offset > cursor {
                self.mixer.render(&mut self.scratch[cursor * 2..offset * 2]);
                cursor = offset;
            }
            self.apply(command);
        }
        if cursor < frames {
            self.mixer.render(&mut self.scratch[cursor * 2..frames * 2]);
        }
        &self.scratch
    }

    fn apply(&mut self, command: AudioCommand) {
        match command {
            AudioCommand::Play {
                name,
                gain,
                pan,
                looping,
            } => {
                if let Some(sample) = self.clips.get(&name).cloned() {
                    let mut voice = Voice::new(sample);
                    voice.gain = gain;
                    voice.pan = pan;
                    voice.looping = looping;
                    self.mixer.add(voice);
                } else {
                    log::warn!("audio: missing clip {name}");
                }
            }
            AudioCommand::StopAll => self.mixer.stop_all(),
        }
    }
}

struct Callback {
    state: Arc<Mutex<AudioState>>,
    logged: bool,
}

impl sdl3::audio::AudioCallback<f32> for Callback {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        if !self.logged {
            self.logged = true;
            unsafe {
                let mut src = core::mem::zeroed::<sdl3::sys::audio::SDL_AudioSpec>();
                let mut dst = core::mem::zeroed::<sdl3::sys::audio::SDL_AudioSpec>();
                let ok =
                    sdl3::sys::audio::SDL_GetAudioStreamFormat(stream.raw(), &mut src, &mut dst);
                log::info!(
                    "audio: first callback requested={requested} B ok={ok} src={}Hz/{}ch/{} dst={}Hz/{}ch/{}",
                    src.freq, src.channels, src.format.0,
                    dst.freq, dst.channels, dst.format.0
                );
            }
        }
        // Verified via SDL_GetAudioStreamFormat: the stream is F32 stereo
        // (8 bytes per frame), so the request is expressed in those bytes.
        let frames = (requested.max(0) as usize) / 8;
        let mut state = match self.state.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        let data = state.process(frames).to_vec();
        if let Err(e) = stream.put_data_f32(&data) {
            log::warn!("audio: put_data_f32 failed: {e}");
        }
    }
}

pub struct AudioEngine {
    stream: sdl3::audio::AudioStreamWithCallback<Callback>,
    pub state: Arc<Mutex<AudioState>>,
    pub rate: u32,
}

impl AudioEngine {
    /// Open the default playback device at `rate` and start the callback.
    pub fn start(sdl: &Sdl, rate: u32) -> Result<Self, AudioError> {
        let audio = sdl
            .audio()
            .map_err(|e| AudioError::Device(format!("SDL audio init: {e}")))?;
        let spec = AudioSpec {
            freq: Some(rate as i32),
            channels: Some(2),
            format: Some(AudioFormat::f32_sys()),
        };
        let state = Arc::new(Mutex::new(AudioState::new(rate)));
        let stream = audio
            .open_playback_stream(
                &spec,
                Callback {
                    state: state.clone(),
                    logged: false,
                },
            )
            .map_err(|e| AudioError::Device(format!("open playback stream: {e}")))?;
        stream
            .resume()
            .map_err(|e| AudioError::Device(format!("resume stream: {e}")))?;
        log::info!(
            "audio: SDL3 stream started at {rate} Hz (driver {})",
            audio.current_audio_driver()
        );
        Ok(Self {
            stream,
            state,
            rate,
        })
    }

    pub fn add_clip(&self, name: impl Into<String>, sample: Arc<Sample>) {
        if let Ok(mut s) = self.state.lock() {
            s.add_clip(name, sample);
        }
    }

    pub fn push(&self, event: AudioEvent) {
        if let Ok(mut s) = self.state.lock() {
            s.push(event);
        }
    }

    /// Queued audio bytes converted to milliseconds (device buffer excluded).
    pub fn latency_ms(&self) -> f32 {
        match self.stream.available_bytes() {
            Ok(bytes) if bytes > 0 => (bytes as f32 / (self.rate as f32 * 8.0)) * 1000.0,
            _ => 0.0,
        }
    }

    pub fn frame_clock(&self) -> u64 {
        self.state.lock().map(|s| s.mixer.frame_clock).unwrap_or(0)
    }
}

/// A loopable sine used for the device smoke test / demo mode.
pub fn sine_clip(freq: f32, seconds: f32, rate: u32) -> Result<Sample, AudioError> {
    let frames = (seconds * rate as f32).max(1.0) as usize;
    let mut data = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = i as f32 / rate as f32;
        let s = (t * freq * std::f32::consts::TAU).sin() * 0.2;
        data.push(s);
        data.push(s);
    }
    Sample::new(data)?.with_loop(0, frames)
}

#[allow(dead_code)]
fn _default_rate() -> u32 {
    DEFAULT_SAMPLE_RATE
}
