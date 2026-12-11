//! BNK bank adapter: decoded PCM -> mixer `Sample` (resampled to device rate).
//!
//! Format parsing lives in `nfs4-assets`; this module only converts samples and
//! loop points, so the mixer stays format-agnostic.

use std::sync::Arc;

use nfs4_assets::audio as assets_audio;

use crate::{AudioError, Sample};

/// One playable clip from a bank slot variant.
#[derive(Debug, Clone)]
pub struct Clip {
    pub sample: Arc<Sample>,
    /// Original sample rate of the source clip.
    pub source_rate: u32,
    pub channels: u16,
}

/// All slot variants of a BNK file, resampled to the mixer rate.
#[derive(Debug, Clone, Default)]
pub struct AudioBank {
    pub clips: Vec<Vec<Clip>>,
    pub target_rate: u32,
}

impl AudioBank {
    pub fn clip(&self, slot: usize, variant: usize) -> Option<&Clip> {
        self.clips.get(slot).and_then(|v| v.get(variant))
    }

    pub fn filled_slots(&self) -> usize {
        self.clips.iter().filter(|s| !s.is_empty()).count()
    }

    /// Bank slot numbers that contain at least one variant.
    ///
    /// `careng.bnk` uses sparse ids: `2, 3, 36..40, 69..72, 117..120` — the
    /// groups matter when mapping the LTB/CTB curves to samples.
    pub fn filled_slot_ids(&self) -> Vec<usize> {
        self.clips
            .iter()
            .enumerate()
            .filter(|(_, variants)| !variants.is_empty())
            .map(|(slot, _)| slot)
            .collect()
    }
}

/// Convert interleaved i16 PCM to a stereo `Sample` at `target_rate`.
///
/// Loop points are given in source frames and scaled to the output rate.
pub fn pcm_to_sample(
    pcm: &[i16],
    channels: u16,
    rate: u32,
    target_rate: u32,
    loop_start: u32,
    loop_end: u32,
) -> Result<Sample, AudioError> {
    if rate == 0 || target_rate == 0 {
        return Err(AudioError::BadRate);
    }
    let ch = channels.max(1) as usize;
    let frames = pcm.len() / ch;
    if frames == 0 {
        return Err(AudioError::EmptySample);
    }
    let ratio = target_rate as f64 / rate as f64;
    let out_frames = ((frames as f64) * ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_frames * 2);
    for i in 0..out_frames {
        let src = i as f64 / ratio;
        let i0 = src.floor() as usize;
        let frac = (src - i0 as f64) as f32;
        let i1 = (i0 + 1).min(frames - 1);
        let sample_at = |frame: usize, channel: usize| -> f32 {
            let c = if ch == 1 { 0 } else { channel.min(ch - 1) };
            pcm[frame * ch + c] as f32 / 32768.0
        };
        let l0 = sample_at(i0, 0);
        let l1 = sample_at(i1, 0);
        let r0 = sample_at(i0, 1);
        let r1 = sample_at(i1, 1);
        out.push(l0 + (l1 - l0) * frac);
        out.push(r0 + (r1 - r0) * frac);
    }
    let mut sample = Sample::new(out)?;
    if loop_start < loop_end && loop_end as usize <= frames {
        let len = sample.len();
        let ls = ((loop_start as f64) * ratio).round() as usize;
        let le = ((loop_end as f64) * ratio).round() as usize;
        sample = sample.with_loop(ls.min(len - 1), le.min(len))?;
    }
    Ok(sample)
}

/// Parse a BNK file and convert every slot variant to mixer-rate samples.
pub fn load_bnk(bytes: &[u8], target_rate: u32) -> Result<AudioBank, AudioError> {
    let bank = assets_audio::parse_bank(bytes)?;
    let mut clips = Vec::with_capacity(bank.slots.len());
    for (slot, variants) in bank.slots.iter().enumerate() {
        let mut converted = Vec::with_capacity(variants.len());
        for (variant, h) in variants.iter().enumerate() {
            let pcm = bank.decode(slot, variant)?;
            let sample = pcm_to_sample(
                &pcm,
                h.channels as u16,
                h.sample_rate,
                target_rate,
                h.loop_start,
                h.loop_end,
            )?;
            converted.push(Clip {
                sample: Arc::new(sample),
                source_rate: h.sample_rate,
                channels: h.channels as u16,
            });
        }
        clips.push(converted);
    }
    Ok(AudioBank { clips, target_rate })
}
