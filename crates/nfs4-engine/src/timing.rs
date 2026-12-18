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

        match self.mode {
            SyncMode::Fixed => 1.0 / self.fixed_hz as f32,
            SyncMode::Off => raw_dt.clamp(0.0, 0.25),
            SyncMode::AudioMaster => {
                let clamped = raw_dt.clamp(0.0, self.max_dt);
                // Exponential smoothing keeps the timestep stable while still
                // following the audio clock.
                self.smoothed_dt += (clamped - self.smoothed_dt) * 0.2;
                self.smoothed_dt
            }
        }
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

/// The retail simulation tick rate: `dword_853B5C` (race.sim_tick) counts
/// 64 per second, and `sub_4D5100` formats lap times (`a2 / 64` seconds,
/// `100*(a2%64)/64` hundredths) from the same ticks.
pub const RETAIL_SIM_HZ: u32 = 64;

/// Fixed 64 Hz tick accumulator (P2).
///
/// Feed the frame's `dt`; returns the number of whole simulation ticks that
/// elapsed and keeps the fractional remainder, so the tick count never drifts
/// regardless of the display rate. The engine's `sim_tick` advances in this
/// unit, matching retail's `dword_853B5C`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedTick64 {
    accum_s: f64,
    ticks: u64,
}

impl Default for FixedTick64 {
    fn default() -> Self {
        Self::new()
    }
}

impl FixedTick64 {
    /// Duration of one retail simulation tick: 1/64 s.
    pub const DT: f32 = 1.0 / RETAIL_SIM_HZ as f32;

    pub const fn new() -> Self {
        Self {
            accum_s: 0.0,
            ticks: 0,
        }
    }

    /// Adds `dt` seconds and returns how many whole 64 Hz ticks elapsed.
    /// Negative/NaN/infinite dt is ignored.
    pub fn advance(&mut self, dt: f32) -> u32 {
        if !dt.is_finite() || dt <= 0.0 {
            return 0;
        }
        self.accum_s += dt as f64;
        let n = (self.accum_s * RETAIL_SIM_HZ as f64).floor();
        if n < 1.0 {
            return 0;
        }
        self.accum_s -= n / RETAIL_SIM_HZ as f64;
        if self.accum_s < 0.0 {
            self.accum_s = 0.0;
        }
        self.ticks = self.ticks.saturating_add(n as u64);
        n as u32
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Fraction of the next tick already accumulated, in `[0, 1)`.
    pub fn alpha(&self) -> f32 {
        (self.accum_s * RETAIL_SIM_HZ as f64) as f32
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


#[cfg(test)]
mod fixed_tick_tests {
    use super::*;

    #[test]
    fn exact_64hz_frames_give_exactly_64_ticks_per_second() {
        let mut c = FixedTick64::new();
        let mut total = 0u32;
        for _ in 0..64 {
            total += c.advance(FixedTick64::DT);
        }
        assert_eq!(total, 64);
        assert_eq!(c.ticks(), 64);
        assert!(c.alpha() < 1e-4);
    }

    #[test]
    fn no_drift_at_60hz_and_144hz() {
        for (hz, frames) in [(60u32, 600u32), (144, 1440), (30, 300), (100, 1000)] {
            let mut c = FixedTick64::new();
            let dt = 1.0f32 / hz as f32;
            let mut total = 0u32;
            for _ in 0..frames {
                total += c.advance(dt);
            }
            let want = (frames as f64 / hz as f64 * 64.0).round() as u32;
            assert!(
                total.abs_diff(want) <= 1,
                "hz={hz} total={total} want~{want}"
            );
            assert!(c.alpha() >= 0.0 && c.alpha() < 1.0001);
        }
    }

    #[test]
    fn bad_dt_is_ignored_and_remainder_carries() {
        let mut c = FixedTick64::new();
        assert_eq!(c.advance(-1.0), 0);
        assert_eq!(c.advance(f32::NAN), 0);
        assert_eq!(c.advance(f32::INFINITY), 0);
        assert_eq!(c.advance(0.0), 0);
        assert_eq!(c.ticks(), 0);
        // 1.5 ticks' worth -> 1 tick, half a tick carried to the next call.
        let n = c.advance(FixedTick64::DT * 1.5);
        assert_eq!(n, 1);
        assert!((c.alpha() - 0.5).abs() < 0.01);
        let n2 = c.advance(FixedTick64::DT);
        assert_eq!(n2, 1);
        assert_eq!(c.ticks(), 2);
    }

    #[test]
    fn ten_seconds_is_640_ticks() {
        let mut c = FixedTick64::new();
        let mut total = 0u32;
        for _ in 0..10 {
            total += c.advance(1.0);
        }
        assert_eq!(total, 640);
        assert_eq!(c.ticks(), 640);
    }

    #[test]
    fn retail_tick_format_matches_sub_4d5100() {
        // sub_4D5100: minutes = (a2/64)/60, sec = (a2/64)%60,
        // hundredths = 100*(a2%64)/64.  5964 ticks -> 1:33.18.
        let a2: u32 = 5964;
        let secs = a2 / 64;
        assert_eq!(secs / 60, 1);
        assert_eq!(secs % 60, 33);
        assert_eq!(100 * (a2 % 64) / 64, 18);
    }
}
