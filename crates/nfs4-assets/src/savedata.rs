//! Original `SAVEDATA/config.dat` (NFS4 player settings).
//!
//! `0x4C1EA0` shows the file is a straight copy of the 6,308-byte settings
//! struct at `0x7C3C04` (entry 1016, i.e. byte 4064, is zeroed before writing).
//! The menu option variables are fields of that struct, so their addresses give
//! direct offsets here (e.g. `foglist` var `0x7C3D30` -> `0x12C`).

use crate::AssetError;

pub const CONFIG_DAT_SIZE: usize = 6308;

/// Field offsets recovered from the option table variables (`var - 0x7C3C04`).
pub mod offset {
    pub const LENS_FLARE: usize = 0x12C;
    pub const CAR_DETAIL: usize = 0x130;
    pub const CAR_LIGHT: usize = 0x134;
    pub const Z_BUFFER: usize = 0x138;
    pub const VIEW_LEVEL: usize = 0x13C;
    pub const HRZ_LEVEL: usize = 0x140;
    pub const VIEW_ANGLE: usize = 0x144;
    pub const TRIPLE_BUFFER: usize = 0x148;
    pub const PROJ_TEX: usize = 0x14C;
    pub const CARCHROME: usize = 0x150;
    pub const WIDESCREEN: usize = 0x154;
    pub const FOG: usize = 0x158;
    pub const HUD_PLAYER_LIST: usize = 0x160;
    /// Camera presets 2..4 (camera1 lives at runtime 0x7273A4, not in the file).
    pub const CAMERA_2: usize = 0x94;
    pub const CAMERA_3: usize = 0x98;
    pub const CAMERA_4: usize = 0x9C;
    pub const SFX_LEVEL: usize = 0x128;
    /// 0..127 volume values (getter/setter at 0x470430..0x470560).
    pub const MENU_MUSIC_VOLUME: usize = 0xEC;
    pub const RACE_MUSIC_VOLUME: usize = 0xF8;
    pub const SOUND_FX_VOLUME: usize = 0xFC;
    pub const ENGINE_VOLUME: usize = 0x100;
    pub const SPEECH_VOLUME: usize = 0x104;
}

/// Raw settings blob with typed accessors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDat {
    bytes: Vec<u8>,
}

impl ConfigDat {
    pub fn parse(bytes: &[u8]) -> Result<Self, AssetError> {
        if bytes.len() != CONFIG_DAT_SIZE {
            return Err(AssetError::BadValue("config.dat size"));
        }
        Ok(Self {
            bytes: bytes.to_vec(),
        })
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn get_u32(&self, offset: usize) -> u32 {
        self.bytes
            .get(offset..offset + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .unwrap_or(0)
    }

    pub fn set_u32(&mut self, offset: usize, value: u32) {
        if let Some(slot) = self.bytes.get_mut(offset..offset + 4) {
            slot.copy_from_slice(&value.to_le_bytes());
        }
    }

    /// The original clears the dword at byte 4,064 before saving.
    pub fn normalized_for_save(&self) -> Vec<u8> {
        let mut out = self.bytes.clone();
        if out.len() >= 4064 + 4 {
            out[4064..4068].fill(0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_fields() {
        let mut bytes = vec![0u8; CONFIG_DAT_SIZE];
        bytes[0] = 0xA4;
        let mut cfg = ConfigDat::parse(&bytes).unwrap();
        assert_eq!(cfg.get_u32(offset::FOG), 0);
        cfg.set_u32(offset::FOG, 2);
        assert_eq!(cfg.get_u32(offset::FOG), 2);
        let saved = cfg.normalized_for_save();
        assert_eq!(saved.len(), CONFIG_DAT_SIZE);
        assert_eq!(saved[0], 0xA4);
    }

    #[test]
    fn rejects_wrong_size() {
        assert!(ConfigDat::parse(&[0u8; 10]).is_err());
    }
}

/// One ghost keyframe (every 8 ticks / ~0.133 s in the retail game).
#[derive(Debug, Clone, Copy)]
pub struct GhostKey {
    /// VRoad slice index the keyframe belongs to.
    pub slice: u16,
    /// Fixed-point offsets (1/256 m) from the slice reference point.
    pub offset: [f32; 3],
}

/// Parse `SAVEDATA/ghost.gst`: a `config.dat` copy (6,308 B), a `u32` keyframe
/// count and `count` records of 9 little-endian `i16` values. `i16[1]` is the
/// slice index, `i16[2..5]` are xyz offsets in 1/256 m (decompiled from
/// `sub_4C6380`: `(delta << 8) + node*65536`, then `* 1/65536`).
pub fn parse_ghost(data: &[u8]) -> Result<Vec<GhostKey>, AssetError> {
    let head = CONFIG_DAT_SIZE;
    if data.len() < head + 4 {
        return Err(AssetError::BadValue("ghost: short header"));
    }
    let count =
        u32::from_le_bytes([data[head], data[head + 1], data[head + 2], data[head + 3]]) as usize;
    let need = head + 4 + count * 18;
    if count == 0 || count > 1_000_000 || data.len() < need {
        return Err(AssetError::BadValue("ghost: bad keyframe count"));
    }
    let mut keys = Vec::with_capacity(count);
    for i in 0..count {
        let r = &data[head + 4 + i * 18..head + 4 + (i + 1) * 18];
        let f = |o: usize| i16::from_le_bytes([r[o], r[o + 1]]);
        let slice = f(2) as u16;
        keys.push(GhostKey {
            slice,
            offset: [
                f(4) as f32 / 256.0,
                f(6) as f32 / 256.0,
                f(8) as f32 / 256.0,
            ],
        });
    }
    Ok(keys)
}

#[cfg(test)]
mod ghost_tests {
    use super::*;

    #[test]
    fn parses_synthetic_ghost() {
        let mut d = vec![0u8; CONFIG_DAT_SIZE + 4 + 2 * 18];
        d[CONFIG_DAT_SIZE..CONFIG_DAT_SIZE + 4].copy_from_slice(&2u32.to_le_bytes());
        let put = |d: &mut Vec<u8>, i: usize, f: usize, v: i16| {
            let o = CONFIG_DAT_SIZE + 4 + i * 18 + f * 2;
            d[o..o + 2].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut d, 0, 1, 100);
        put(&mut d, 0, 2, 256);
        put(&mut d, 1, 1, 101);
        let k = parse_ghost(&d).expect("ghost");
        assert_eq!(k.len(), 2);
        assert_eq!(k[0].slice, 100);
        assert!((k[0].offset[0] - 1.0).abs() < 1e-6);
        assert_eq!(k[1].slice, 101);
    }

    #[test]
    fn rejects_bad_count() {
        let d = vec![0u8; CONFIG_DAT_SIZE + 4];
        assert!(parse_ghost(&d).is_err());
    }
}
