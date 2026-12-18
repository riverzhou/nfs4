//! Loader for `tools/memory_recon/full_dump.py` output.
//!
//! A full dump is three files: the flat `.bin` (all readable committed
//! regions concatenated in VA order), `<name>.bin.ranges.json`
//! (`{start,end,offset}` maps a VA span to a file offset) and
//! `<name>.bin.modules.json` (`{name,base,size}`). The dump is **read-only**
//! and is never a runtime input of the rebuilt game.

use std::fs::File;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

/// One readable virtual-address region.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Region {
    pub start: u64,
    pub end: u64,
    pub offset: u64,
}

impl Region {
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// Entry of `*.modules.json`. Unknown JSON fields are ignored.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ModuleInfo {
    pub name: String,
    pub base: u64,
    #[serde(default)]
    pub size: u64,
}

enum Bytes {
    Mapped(memmap2::Mmap),
    Owned(Vec<u8>),
}

impl Deref for Bytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            Bytes::Mapped(m) => m,
            Bytes::Owned(v) => v,
        }
    }
}

pub struct FullDump {
    data: Bytes,
    regions: Vec<Region>,
    modules: Vec<ModuleInfo>,
}

impl std::fmt::Debug for FullDump {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FullDump")
            .field("bytes", &self.data.len())
            .field("regions", &self.regions.len())
            .field("modules", &self.modules.len())
            .finish()
    }
}

impl FullDump {
    /// Opens `<path>.bin` (or any flat dump) plus its `.ranges.json` and
    /// `.modules.json` sidecars (`<path>.ranges.json`, `<path>.modules.json`).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let ranges_path = sidecar(path, "ranges.json");
        // `full_dump.py --out prefix` writes prefix.bin, prefix.bin.ranges.json,
        // prefix.modules.json, prefix.meta.json. Accept both that layout and a
        // dump named without the .bin suffix (path + ".modules.json").
        let with_extension = path.with_extension("modules.json");
        let modules_path = if with_extension.is_file() {
            with_extension
        } else {
            sidecar(path, "modules.json")
        };
        let ranges_text = std::fs::read_to_string(&ranges_path)
            .with_context(|| format!("reading {}", ranges_path.display()))?;
        let modules_text = std::fs::read_to_string(&modules_path)
            .with_context(|| format!("reading {}", modules_path.display()))?;
        let regions: Vec<Region> = serde_json::from_str(&ranges_text)
            .with_context(|| format!("parsing {}", ranges_path.display()))?;
        let modules: Vec<ModuleInfo> = serde_json::from_str(&modules_text)
            .with_context(|| format!("parsing {}", modules_path.display()))?;
        let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
        // SAFETY: the dump is a read-only forensic artifact; mapping it
        // shared/read-only is the standard memmap2 use. Truncation while a
        // dump is being written is out of scope (the writers finish first).
        let map = unsafe { memmap2::Mmap::map(&file) }
            .with_context(|| format!("mapping {}", path.display()))?;
        Self::from_bytes(Bytes::Mapped(map), regions, modules)
    }

    /// Builds a dump from an owned buffer (tests, or dumps already in memory).
    pub fn from_parts(
        data: Vec<u8>,
        regions: Vec<Region>,
        modules: Vec<ModuleInfo>,
    ) -> Result<Self> {
        Self::from_bytes(Bytes::Owned(data), regions, modules)
    }

    fn from_bytes(data: Bytes, mut regions: Vec<Region>, modules: Vec<ModuleInfo>) -> Result<Self> {
        regions.sort_by_key(|r| r.start);
        let file_len = data.len() as u64;
        for (i, r) in regions.iter().enumerate() {
            if r.is_empty() {
                bail!(
                    "dump range #{i} [{:#x},{:#x}) is empty or inverted",
                    r.start,
                    r.end
                );
            }
            if r.start == 0 {
                bail!("dump range #{i} starts at VA 0");
            }
            let end_off = r
                .offset
                .checked_add(r.len())
                .context("dump range offset overflow")?;
            if end_off > file_len {
                bail!(
                    "dump range #{i} [{:#x},{:#x}) maps file [{:#x},{:#x}) but the file is {:#x} bytes",
                    r.start,
                    r.end,
                    r.offset,
                    end_off,
                    file_len
                );
            }
            if i > 0 && regions[i - 1].end > r.start {
                bail!(
                    "dump ranges overlap: [{:#x},{:#x}) and [{:#x},{:#x})",
                    regions[i - 1].start,
                    regions[i - 1].end,
                    r.start,
                    r.end
                );
            }
        }
        if modules.is_empty() {
            bail!("dump module table is empty");
        }
        Ok(Self {
            data,
            regions,
            modules,
        })
    }

    pub fn file_bytes(&self) -> usize {
        self.data.len()
    }

    /// The flat dump bytes (for magic scanning by forensic tools only).
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    pub fn modules(&self) -> &[ModuleInfo] {
        &self.modules
    }

    /// Base address of the first (lowest) module with this name, case
    /// insensitive. ASLR makes absolute VAs useless across runs, so every
    /// symbol lookup goes through this.
    pub fn module_base(&self, name: &str) -> Option<u64> {
        self.modules
            .iter()
            .filter(|m| m.name.eq_ignore_ascii_case(name))
            .map(|m| m.base)
            .min()
    }

    /// Reads exactly `len` bytes at `va` when they lie inside a single
    /// dumped region. No zero padding: an unreadable hole returns `None`.
    pub fn read(&self, va: u64, len: usize) -> Option<&[u8]> {
        let end_va = va.checked_add(len as u64)?;
        let idx = self.regions.partition_point(|r| r.start <= va);
        if idx == 0 {
            return None;
        }
        let r = &self.regions[idx - 1];
        if va < r.start || end_va > r.end {
            return None;
        }
        let start = r.offset.checked_add(va - r.start)? as usize;
        let end = start.checked_add(len)?;
        self.data.get(start..end)
    }

    /// Reads `len` bytes spanning consecutive regions (VA-contiguous).
    /// A gap or unreadable hole returns `None`.
    pub fn read_span(&self, mut va: u64, len: usize) -> Option<Vec<u8>> {
        let end_va = va.checked_add(len as u64)?;
        let mut out = Vec::with_capacity(len);
        while va < end_va {
            let idx = self.regions.partition_point(|r| r.start <= va);
            if idx == 0 {
                return None;
            }
            let r = &self.regions[idx - 1];
            if va < r.start || va >= r.end {
                return None;
            }
            let take = (r.end - va).min(end_va - va) as usize;
            let start = r.offset.checked_add(va - r.start)? as usize;
            out.extend_from_slice(self.data.get(start..start + take)?);
            va += take as u64;
        }
        Some(out)
    }

    /// Re‑anchors `len` bytes starting at an image `va` (IDA address) onto
    /// the runtime address `module_base + (va - ida_image_base)`.
    pub fn read_relocated(
        &self,
        module: &str,
        ida_image_base: u64,
        va: u64,
        len: usize,
    ) -> Option<Vec<u8>> {
        let base = self.module_base(module)?;
        if va < ida_image_base {
            return None;
        }
        let runtime = base.checked_add(va - ida_image_base)?;
        self.read_span(runtime, len)
    }
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}.{suffix}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dump_one_region() -> FullDump {
        let data: Vec<u8> = (0..0x2000u32).map(|i| (i & 0xff) as u8).collect();
        FullDump::from_parts(
            data,
            vec![Region {
                start: 0x400000,
                end: 0x402000,
                offset: 0,
            }],
            vec![ModuleInfo {
                name: "nfs4.exe".into(),
                base: 0x400000,
                size: 0x2000,
            }],
        )
        .unwrap()
    }

    #[test]
    fn reads_inside_region_and_rejects_outside() {
        let d = dump_one_region();
        assert_eq!(d.read(0x400000, 4).unwrap(), &[0, 1, 2, 3]);
        assert_eq!(d.read(0x401ffc, 4).unwrap(), &[0xfc, 0xfd, 0xfe, 0xff]);
        assert!(d.read(0x401ffc, 5).is_none());
        assert!(d.read(0x3ffffc, 4).is_none());
        assert!(d.read(u64::MAX, 4).is_none());
        assert!(d.read(0x400000, 0).is_some());
    }

    #[test]
    fn rejects_bad_range_tables() {
        let mods = vec![ModuleInfo {
            name: "nfs4.exe".into(),
            base: 0x400000,
            size: 0x2000,
        }];
        // inverted
        assert!(FullDump::from_parts(
            vec![0; 16],
            vec![Region {
                start: 0x5000,
                end: 0x4000,
                offset: 0
            }],
            mods.clone()
        )
        .is_err());
        // offset beyond file
        assert!(FullDump::from_parts(
            vec![0; 16],
            vec![Region {
                start: 0x5000,
                end: 0x6000,
                offset: 0
            }],
            mods.clone()
        )
        .is_err());
        // overlap
        assert!(FullDump::from_parts(
            vec![0; 64],
            vec![
                Region {
                    start: 0x5000,
                    end: 0x6000,
                    offset: 0
                },
                Region {
                    start: 0x5800,
                    end: 0x6800,
                    offset: 0x800
                }
            ],
            mods
        )
        .is_err());
    }

    #[test]
    fn module_lookup_is_aslr_safe_and_read_relocated_uses_it() {
        let d = FullDump::from_parts(
            vec![0xAA; 16],
            vec![Region {
                start: 0x7000_0000,
                end: 0x7000_0010,
                offset: 0,
            }],
            vec![ModuleInfo {
                name: "NFS4.EXE".into(),
                base: 0x7000_0000,
                size: 0x10,
            }],
        )
        .unwrap();
        assert_eq!(d.module_base("nfs4.exe"), Some(0x7000_0000));
        assert_eq!(d.module_base("missing.dll"), None);
        // ida VA 0x400000 -> runtime 0x7000_0000
        assert_eq!(
            d.read_relocated("nfs4.exe", 0x400000, 0x400000, 4).unwrap(),
            vec![0xAA; 4]
        );
        // ida VA below image base cannot be relocated
        assert!(d
            .read_relocated("nfs4.exe", 0x400000, 0x3fffff, 4)
            .is_none());
    }

    #[test]
    fn read_span_crosses_adjacent_regions() {
        let d = FullDump::from_parts(
            vec![1, 2, 3, 4, 5, 6, 7, 8],
            vec![
                Region {
                    start: 0x1000,
                    end: 0x1004,
                    offset: 0,
                },
                Region {
                    start: 0x1004,
                    end: 0x1008,
                    offset: 4,
                },
            ],
            vec![ModuleInfo {
                name: "x".into(),
                base: 0x1000,
                size: 8,
            }],
        )
        .unwrap();
        assert_eq!(d.read_span(0x1002, 4).unwrap(), vec![3, 4, 5, 6]);
        // a hole breaks the span
        let d2 = FullDump::from_parts(
            vec![1, 2, 3, 4],
            vec![
                Region {
                    start: 0x1000,
                    end: 0x1002,
                    offset: 0,
                },
                Region {
                    start: 0x1004,
                    end: 0x1006,
                    offset: 2,
                },
            ],
            vec![ModuleInfo {
                name: "x".into(),
                base: 0x1000,
                size: 8,
            }],
        )
        .unwrap();
        assert!(d2.read_span(0x1001, 2).is_none());
    }
}
