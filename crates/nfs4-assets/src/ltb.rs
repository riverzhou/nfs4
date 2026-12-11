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

    /// Relocated table offsets for the 8 CTB (`0x128`) and 8 LTB (`0x148`)
    /// pointer slots. In the file each entry is stored relative to its own slot
    /// address; the loader adds `slot_address` (verified in `0x42FA90`).
    pub fn table_offsets(&self) -> (Vec<usize>, Vec<usize>) {
        let raw = |base: usize| -> Vec<usize> {
            (0..8)
                .map(|j| {
                    let o = base + j * 4;
                    let v = u32::from_le_bytes([
                        self.data[o - 32],
                        self.data[o - 32 + 1],
                        self.data[o - 32 + 2],
                        self.data[o - 32 + 3],
                    ]) as usize;
                    v + o
                })
                .collect()
        };
        (raw(296), raw(328))
    }

    /// One 512-byte CTB table and one 512-byte LTB table per block.
    ///
    /// B911: tables are interleaved in 1 KiB blocks starting at 0x168
    /// (CTB at `0x168 + k*0x400`, LTB at `0x368 + k*0x400`), ending exactly at
    /// the 8,552-byte EOF.
    pub fn table(&self, offset: usize, len: usize) -> &[u8] {
        let start = offset.saturating_sub(32).min(self.data.len());
        let end = (start + len).min(self.data.len());
        &self.data[start..end]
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
    fn table_offsets_are_relocated() {
        let mut payload = vec![0u8; 0x400];
        // One CTB slot at file offset 296 stores 0x40, relocated to 0x168.
        payload[296 - 32..296 - 32 + 4].copy_from_slice(&0x40u32.to_le_bytes());
        let ltb = parse(&fake(&payload)).unwrap();
        let (ctb, _ltb) = ltb.table_offsets();
        assert_eq!(ctb[0], 0x168);
        assert_eq!(ltb.table(0x168, 4).len(), 4);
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
