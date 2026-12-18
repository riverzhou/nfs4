//! `NFS4GST1`: a frame-exact game-globals blob written by the 32-bit THRASH
//! driver next to the `NFS4MEMJ` snapshot (`<snapshot>.gstate`).
//!
//! Why this exists: `pairfinal.full.bin` is taken **after** RenderDoc has
//! written its 150 MB capture, so the live game state inside it is a few
//! frames later than the journal snapshot (`memory_replay` frame 1455). This
//! blob is copied from the game's `.data`/`.bss` span at the present boundary
//! of the exact snapshot frame, so the semantic symbols extracted from it
//! belong to the same frame as the replayed picture.
//!
//! Format (all little-endian):
//!
//! ```text
//! +0x00  8  magic "NFS4GST1"
//! +0x08  u32 module_base   runtime base of nfs4.exe (ASLR)
//! +0x0c  u32 region_va     runtime VA of the copied globals span
//! +0x10  u32 region_len
//! +0x14  u64 frame_index   the driver's frame index (== *.mfs.done frame=)
//! +0x1c  u32 reserved (0)
//! +0x20  ... region bytes
//! ```
//!
//! The driver copies the span `0x5B0000..0x9EDAE0` (image-relative) which
//! contains every symbol of `docs/memory_symbols.yaml`, the racer objects
//! (`0x661D98..`) and the camera pose (`0x65B030`). It is a verification
//! artifact only; the rebuilt game never reads it.

use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::dump::{FullDump, ModuleInfo, Region};
use crate::extract::{extract_state, ExtractedState};
use crate::symbols::SymbolFile;

pub const MAGIC: &[u8; 8] = b"NFS4GST1";
pub const HEADER_LEN: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameStateBlob {
    /// Runtime base of `nfs4.exe` when the blob was captured.
    pub module_base: u32,
    /// Runtime VA of the first BLOB byte.
    pub region_va: u32,
    /// Value the driver's frame counter had at the snapshot present boundary;
    /// equal to the `frame=` written into `<snapshot>.mfs.done`.
    pub frame_index: u64,
    /// Copied `.data`/`.bss` span.
    pub bytes: Vec<u8>,
}

impl GameStateBlob {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_LEN {
            bail!(
                "NFS4GST1 blob is only {} bytes (header needs {HEADER_LEN})",
                bytes.len()
            );
        }
        if &bytes[0..8] != MAGIC {
            bail!("not an NFS4GST1 blob (bad magic {:?})", &bytes[0..8]);
        }
        let u32_at = |off: usize| -> u32 {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        };
        let module_base = u32_at(8);
        let region_va = u32_at(12);
        let region_len = u32_at(16) as usize;
        let frame_index = u64::from_le_bytes(bytes[20..28].try_into().unwrap());
        let reserved = u32_at(28);
        if reserved != 0 {
            bail!("NFS4GST1 reserved word is {reserved:#x}, expected 0");
        }
        if module_base == 0 || region_va == 0 || region_len == 0 {
            bail!(
                "NFS4GST1 header has zero module_base/region_va/region_len \
                 ({module_base:#x}, {region_va:#x}, {region_len})"
            );
        }
        let expected = HEADER_LEN
            .checked_add(region_len)
            .context("NFS4GST1 region_len overflow")?;
        if bytes.len() != expected {
            bail!(
                "NFS4GST1 length mismatch: file {} bytes, header says {region_len} byte region ({expected} total)",
                bytes.len()
            );
        }
        region_va
            .checked_add(region_len as u32)
            .context("NFS4GST1 region_va + len overflows u32")?;
        Ok(Self {
            module_base,
            region_va,
            frame_index,
            bytes: bytes[HEADER_LEN..].to_vec(),
        })
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&bytes).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn region_len(&self) -> usize {
        self.bytes.len()
    }

    /// Builds the same deterministic [`ExtractedState`] as `dump_state` does
    /// for a full dump, but from these copied globals only.
    pub fn to_state(&self, syms: &SymbolFile) -> Result<ExtractedState> {
        let start = self.region_va as u64;
        let end = start + self.bytes.len() as u64;
        let dump = FullDump::from_parts(
            self.bytes.clone(),
            vec![Region {
                start,
                end,
                offset: 0,
            }],
            vec![ModuleInfo {
                name: syms.module.clone(),
                base: self.module_base as u64,
                size: self.bytes.len() as u64,
            }],
        )
        .context("NFS4GST1 region table")?;
        extract_state(&dump, syms).context("extracting semantics from NFS4GST1")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbols::parse_symbols;

    const TEST_SYMBOLS: &str = r#"
version: 1
module: nfs4.exe
ida_image_base: 0x400000
scalars:
  - {name: a, va: 0x400100, type: u32, phase: frame, confidence: verified, evidence: test}
  - {name: b, va: 0x400104, type: f32, phase: frame, confidence: verified, evidence: test}
"#;

    fn blob(region_va: u32, module_base: u32, bytes: Vec<u8>, frame: u64) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&module_base.to_le_bytes());
        out.extend_from_slice(&region_va.to_le_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&frame.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&bytes);
        out
    }

    #[test]
    fn parses_and_extracts_a_synthetic_blob() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        let mut bytes = vec![0u8; 0x200];
        bytes[0x100..0x104].copy_from_slice(&42u32.to_le_bytes());
        bytes[0x104..0x108].copy_from_slice(&1.5f32.to_le_bytes());
        let raw = blob(0x400000, 0x400000, bytes, 1455);
        let b = GameStateBlob::parse(&raw).unwrap();
        assert_eq!(b.frame_index, 1455);
        assert_eq!(b.region_len(), 0x200);
        let state = b.to_state(&syms).unwrap();
        assert_eq!(state.scalar_u64("a"), Some(42));
        assert_eq!(state.scalar_f32("b"), Some(1.5));
        assert_eq!(state.module_base, 0x400000);
    }

    #[test]
    fn aslr_module_base_is_used_for_relocation() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        // module loaded at 0x71000000, so symbol 0x400100 -> 0x71000100
        let region_va = 0x71000000u32;
        let mut bytes = vec![0u8; 0x200];
        bytes[0x100..0x104].copy_from_slice(&7u32.to_le_bytes());
        let raw = blob(region_va, 0x71000000, bytes, 9);
        let b = GameStateBlob::parse(&raw).unwrap();
        let state = b.to_state(&syms).unwrap();
        assert_eq!(state.module_base, 0x71000000);
        assert_eq!(state.scalar_u64("a"), Some(7));
    }

    #[test]
    fn rejects_bad_magic_truncation_and_trailing_bytes() {
        let mut raw = blob(0x400000, 0x400000, vec![0u8; 0x10], 1);
        let ok = GameStateBlob::parse(&raw).unwrap();
        assert_eq!(ok.frame_index, 1);

        raw[0] = b'X';
        assert!(GameStateBlob::parse(&raw).is_err());

        let raw = blob(0x400000, 0x400000, vec![0u8; 0x10], 1);
        assert!(GameStateBlob::parse(&raw[..raw.len() - 1]).is_err());
        let mut extra = raw.clone();
        extra.push(0);
        assert!(GameStateBlob::parse(&extra).is_err());

        let mut bad_reserved = blob(0x400000, 0x400000, vec![0u8; 0x10], 1);
        bad_reserved[28] = 1;
        assert!(GameStateBlob::parse(&bad_reserved).is_err());

        assert!(GameStateBlob::parse(&[]).is_err());
    }
}
