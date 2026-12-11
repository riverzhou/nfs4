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
    /// Full file bytes (header + payload).
    pub raw: Vec<u8>,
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
                        self.raw[o],
                        self.raw[o + 1],
                        self.raw[o + 2],
                        self.raw[o + 3],
                    ]) as usize;
                    v + o
                })
                .collect()
        };
        (raw(296), raw(328))
    }

    /// Number of engine segments (`header[16] >> 24`, byte at +19).
    ///
    /// `0x42F350` loops `j < (*(u32*)(base+16) >> 24)` and uses byte
    /// `base[32 + j]` as the bank slot for that segment.
    pub fn segment_count(&self) -> usize {
        // 0x42FA90: for j in 0..16, if raw[32 + j/8] has the top bit clear,
        // the count becomes j + 1 (i.e. 16 while those bytes are < 0x80).
        let mut count = 0usize;
        for j in 0..16 {
            let b = self.raw.get(32 + j / 8).copied().unwrap_or(0x80);
            if b < 0x80 {
                count = j + 1;
            }
        }
        count
    }

    /// Per-segment bank slot ids at `+32`.
    ///
    /// B911 LTB: `37, 38, 39, 40, 117, 118, 119, 120` — these are exactly the
    /// careng.bnk slots that exist, proving the array is a slot list rather than
    /// a generic prefix.
    pub fn segment_slot_ids(&self) -> Vec<u8> {
        let n = self.segment_count().min(64);
        (0..n)
            .filter_map(|i| self.raw.get(32 + i).copied())
            .collect()
    }

    /// 16 segment-count bytes at `+29` (high byte of the loader's dword reads).
    pub fn segment_counts(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        for (i, b) in out.iter_mut().enumerate() {
            *b = self.raw.get(29 + i).copied().unwrap_or(0);
        }
        out
    }

    /// Variant/loop-id curve at `+296 + 4*k` and gain curve at `+328 + 4*k`
    /// (both point into the per-block 1 KiB region, 512 bytes each).
    ///
    /// Verified against `0x42F350`: `+296` byte -> loop/variant id (`v20`),
    /// `+328` signed byte -> amplitude (multiplied by channel gain, >>7).
    pub fn curves(&self, k: usize) -> Option<(&[u8], &[u8])> {
        let (variant_ptrs, gain_ptrs) = self.table_offsets();
        let v_off = *variant_ptrs.get(k)?;
        let g_off = *gain_ptrs.get(k)?;
        Some((self.table(v_off, 512), self.table(g_off, 512)))
    }

    /// One 512-byte CTB table and one 512-byte LTB table per block.
    ///
    /// B911: tables are interleaved in 1 KiB blocks starting at 0x168
    /// (CTB at `0x168 + k*0x400`, LTB at `0x368 + k*0x400`), ending exactly at
    /// the 8,552-byte EOF.
    pub fn table(&self, offset: usize, len: usize) -> &[u8] {
        let start = offset.min(self.raw.len());
        let end = (start + len).min(self.raw.len());
        &self.raw[start..end]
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
        raw: bytes.to_vec(),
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
    fn segment_count_follows_high_bit_scan() {
        let mut bytes = fake(&[0u8; 32]);
        bytes[32] = 37;
        bytes[33] = 38;
        let ltb = parse(&bytes).unwrap();
        assert_eq!(ltb.segment_count(), 16);
        assert_eq!(&ltb.segment_slot_ids()[..2], &[37, 38]);

        bytes[32] = 0xFF;
        bytes[33] = 0xFF;
        let ltb = parse(&bytes).unwrap();
        assert_eq!(ltb.segment_count(), 0);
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
