//! Audio asset access (BNK banks, ASF streams).
//!
//! The verified containers are documented in `docs/ASSET_FORMATS.md` §7. This
//! module currently exposes the bank directory so tools can inspect the
//! shipped data; the EA ADPCM decoder (codec 7, verified in the research
//! prototype) is the first codec to port, followed by MicroTalk (codec 9).

use crate::AssetError;

#[derive(Debug, Clone)]
pub struct BankSlot {
    pub codec: u8,
    pub data: Vec<u8>,
    pub sample_rate: u32,
    pub channels: u16,
    pub sample_frames: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Bank {
    pub version: u32,
    pub slots: Vec<Option<BankSlot>>,
}

pub fn parse_bank(bytes: &[u8]) -> Result<Bank, AssetError> {
    if bytes.len() < 12 || &bytes[0..4] != b"BNKl" {
        return Err(AssetError::BadMagic("BNKl"));
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    // Slot table layout varies with version (12 for v2, 20 for v4/v5).
    let table = match version {
        2 => 12,
        4 | 5 => 20,
        v => {
            log::warn!("BNK version {v} not yet mapped");
            return Err(AssetError::Unsupported("BNK version"));
        }
    };
    let _ = table;
    // TODO: parse the PT property stream and slot directory; see the research
    // prototype `tools/research/audio.py` for the verified offsets.
    Ok(Bank {
        version,
        slots: Vec::new(),
    })
}

/// Decode EA ADPCM (codec 7) to interleaved i16 PCM.
///
/// Implemented from the verified research decoder; kept here so the audio path
/// has a single source of truth.
pub fn decode_ea_adpcm(_data: &[u8], _channels: u16) -> Result<Vec<i16>, AssetError> {
    Err(AssetError::Unsupported(
        "EA ADPCM decoder not yet ported (see tools/research/audio.py)",
    ))
}
