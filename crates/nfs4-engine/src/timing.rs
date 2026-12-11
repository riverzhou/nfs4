//! Presentation/audio clock plumbing.
//!
//! Requirement: picture and sound must stay in sync exactly. The mixer will own
//! the master clock (samples actually handed to SDL3); the frame loop derives
//! its delta from that clock and reports drift, instead of trusting `Instant`.
//!
//! Original game evidence: `0x4933C0` advances the music/voice scheduler before
//! `flush/pageflip` and stores the stream time in `dword_729430`; `0x491390`
//! scans active voices for the newest timestamp. We keep the same order:
//! audio tick -> simulation -> draw -> present.

/// Monotonic audio clock driven by mixed sample frames.
#[derive(Debug, Clone)]
pub struct AudioClock {
    sample_rate: u32,
    frames: u64,
}

impl AudioClock {
    pub fn new(sample_rate: u32) -> Self {
        assert!(sample_rate > 0, "sample rate must be positive");
        Self {
            sample_rate,
            frames: 0,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Advance by the number of sample frames the device actually consumed.
    pub fn advance(&mut self, frames: u64) {
        self.frames = self.frames.saturating_add(frames);
    }

    pub fn elapsed_seconds(&self) -> f64 {
        self.frames as f64 / self.sample_rate as f64
    }

    pub fn elapsed_seconds_f32(&self) -> f32 {
        self.elapsed_seconds() as f32
    }

    /// Sample frames needed for `seconds` of audio.
    pub fn frames_for(&self, seconds: f64) -> u64 {
        (seconds.max(0.0) * self.sample_rate as f64).round() as u64
    }
}

/// How the frame loop derives its timestep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    /// Audio device clock is authoritative (default, matches the precision goal).
    #[default]
    AudioMaster,
    /// Fixed timestep (original 30/60 Hz behaviour) with no drift correction.
    Fixed,
    /// No pacing (uncapped debug mode).
    Off,
}

/// Frame pacing and drift accounting.
#[derive(Debug, Clone)]
pub struct FramePacer {
    mode: SyncMode,
    fixed_hz: u32,
    max_dt: f32,
    smoothed_dt: f32,
    frames: u64,
}

impl FramePacer {
    pub fn new(mode: SyncMode, fixed_hz: u32) -> Self {
        assert!(fixed_hz > 0, "fixed timestep must be positive");
        Self {
            mode,
            fixed_hz,
            max_dt: 0.1,
            smoothed_dt: 1.0 / fixed_hz as f32,
            frames: 0,
        }
    }

    pub fn mode(&self) -> SyncMode {
        self.mode
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn smoothed_dt(&self) -> f32 {
        self.smoothed_dt
    }

    /// Convert a wall-clock delta into this frame's simulation delta.
    ///
    /// * `Fixed`: returns the fixed step.
    /// * `Off`: returns the raw delta (clamped only against pathological stalls).
    /// * `AudioMaster`: returns the raw delta clamped to `max_dt`, smoothed, so a
    ///   single hitch does not teleport the simulation.
    pub fn next_dt(&mut self, raw_dt: f32) -> f32 {
        self.frames += 1;
        let dt = match self.mode {
            SyncMode::Fixed => 1.0 / self.fixed_hz as f32,
            SyncMode::Off => raw_dt.clamp(0.0, 0.25),
            SyncMode::AudioMaster => {
                let clamped = raw_dt.clamp(0.0, self.max_dt);
                // Exponential smoothing keeps the timestep stable while still
                // following the audio clock.
                self.smoothed_dt += (clamped - self.smoothed_dt) * 0.2;
                self.smoothed_dt
            }
        };
        dt
    }

    /// Drift between the video clock and the audio clock in seconds.
    ///
    /// Positive means video is ahead of audio (presenting early).
    pub fn drift_seconds(video_seconds: f64, audio_seconds: f64) -> f64 {
        video_seconds - audio_seconds
    }

    /// True when drift exceeds `threshold`; the caller should hold one frame
    /// (video ahead) or skip a simulation step (audio ahead).
    pub fn needs_correction(video_seconds: f64, audio_seconds: f64, threshold: f64) -> bool {
        Self::drift_seconds(video_seconds, audio_seconds).abs() > threshold.max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_clock_tracks_samples() {
        let mut clock = AudioClock::new(48_000);
        clock.advance(24_000);
        assert!((clock.elapsed_seconds() - 0.5).abs() < 1e-9);
        assert_eq!(clock.frames_for(0.5), 24_000);
    }

    #[test]
    fn fixed_mode_ignores_wall_clock() {
        let mut pacer = FramePacer::new(SyncMode::Fixed, 60);
        assert!((pacer.next_dt(0.5) - 1.0 / 60.0).abs() < 1e-6);
        assert!((pacer.next_dt(0.001) - 1.0 / 60.0).abs() < 1e-6);
    }

    #[test]
    fn audio_mode_clamps_stalls() {
        let mut pacer = FramePacer::new(SyncMode::AudioMaster, 60);
        let dt = pacer.next_dt(5.0);
        assert!(dt <= 0.1 + 1e-6, "dt must be clamped: {dt}");
        assert!(dt > 0.0);
    }

    #[test]
    fn drift_detection() {
        assert!(!FramePacer::needs_correction(10.0, 10.01, 0.02));
        assert!(FramePacer::needs_correction(10.0, 10.05, 0.02));
        assert!(FramePacer::needs_correction(10.05, 10.0, 0.02));
    }
}
