//! Engine sound metadata (`.ltb` loop table / `.ctb` crossfade table).
//!
//! Header (magic `CRDl`, 32 bytes total) is verified against B911
//! `careng.ltb` / `careng.ctb`; the payload after the header is an index table
//! whose exact segmentation is still being recovered from the audio callbacks,
//! so it is exposed as raw bytes with a helper for the plausible slot list.

use crate::AssetError;

#[derive(Debug, Clone)]
pub struct Ltb {
    pub version: u16,
    pub flags: u16,
    /// Six 32-bit fields from the header (rpm/loop thresholds, INFERRED).
    pub params: [u32; 6],
    /// Payload after the 32-byte header.
    pub data: Vec<u8>,
}

impl Ltb {
    /// Leading non-zero bytes, interpreted as bank-slot indices.
    ///
    /// B911: LTB starts `25 26 27 28 75 76 77 78`, CTB starts
    /// `24 26 27 28 45 46 47 48` — both are ascending slot numbers, which is why
    /// this view is exposed while the full segmentation is still unknown.
    pub fn slot_prefix(&self) -> Vec<u8> {
        self.data.iter().copied().take_while(|b| *b != 0).collect()
    }

    pub fn params_u16(&self) -> Vec<u16> {
        self.params
            .iter()
            .flat_map(|v| [(v & 0xFFFF) as u16, (v >> 16) as u16])
            .collect()
    }
}

/// Parse an LTB/CTB file.
pub fn parse(bytes: &[u8]) -> Result<Ltb, AssetError> {
    if bytes.len() < 32 || &bytes[0..4] != b"CRDl" {
        return Err(AssetError::BadMagic("CRDl"));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
    if version > 8 {
        return Err(AssetError::BadValue("LTB version"));
    }
    let mut params = [0u32; 6];
    for (i, p) in params.iter_mut().enumerate() {
        let o = 8 + i * 4;
        *p = u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
    }
    Ok(Ltb {
        version,
        flags,
        params,
        data: bytes[32..].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(payload: &[u8]) -> Vec<u8> {
        let mut v = b"CRDl".to_vec();
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&0u16.to_le_bytes());
        for i in 0..6u32 {
            v.extend_from_slice(&(i * 100).to_le_bytes());
        }
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn parses_header_and_payload() {
        let ltb = parse(&fake(&[0x25, 0x26, 0x27, 0])).unwrap();
        assert_eq!(ltb.version, 2);
        assert_eq!(ltb.params[2], 200);
        assert_eq!(ltb.slot_prefix(), vec![0x25, 0x26, 0x27]);
    }

    #[test]
    fn rejects_bad_magic() {
        assert!(parse(&[0u8; 40]).is_err());
    }

    #[test]
    fn u16_view_is_low_high() {
        let mut bytes = fake(&[]);
        bytes[8..12].copy_from_slice(&0x0000_0F00u32.to_le_bytes());
        let ltb = parse(&bytes).unwrap();
        let u = ltb.params_u16();
        assert_eq!(u[0], 0x0F00);
        assert_eq!(u[1], 0x0000);
    }
}
