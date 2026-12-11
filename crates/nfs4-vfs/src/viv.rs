//! EA `BIGF` archive reader (`.VIV` files).
//!
//! Layout (big endian), verified on retail NFS4 data:
//!
//! ```text
//! 0x00  "BIGF"
//! 0x04  u32 total file size
//! 0x08  u32 entry count
//! 0x0C  u32 offset of the first payload == end of directory
//! 0x10  entry[0]: u32 offset, u32 size, name (NUL terminated, ASCII)
//!       entry[1] ...
//! ```
//!
//! There is no per-entry compression flag. Members of a VIV may individually
//! be QFS streams; [`VivArchive::read_member`] handles that transparently.

use std::sync::Arc;

use crate::{decompress_qfs, is_qfs, member_key, VfsError};

const MAGIC: &[u8; 4] = b"BIGF";
const MAX_ENTRIES: u32 = 1 << 20;

#[derive(Debug, Clone)]
pub struct VivEntry {
    pub name: String,
    pub offset: u32,
    pub size: u32,
}

/// A parsed `.VIV` archive. Cheap to clone (payload is reference counted).
#[derive(Debug, Clone)]
pub struct VivArchive {
    bytes: Arc<[u8]>,
    entries: Vec<VivEntry>,
}

impl VivArchive {
    pub fn parse(bytes: Vec<u8>) -> Result<Self, VfsError> {
        Self::parse_shared(bytes.into())
    }

    pub fn parse_shared(bytes: Arc<[u8]>) -> Result<Self, VfsError> {
        if bytes.len() < 0x10 || &bytes[0..4] != MAGIC {
            return Err(VfsError::NotBigf(Default::default()));
        }
        let be = |o: usize| -> u32 {
            u32::from_be_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]])
        };
        let file_size = be(4) as usize;
        let count = be(8);
        let data_offset = be(12);
        if count > MAX_ENTRIES {
            return Err(VfsError::BadBigf {
                path: Default::default(),
                reason: format!("entry count {count} exceeds sanity limit"),
            });
        }
        if file_size > bytes.len() {
            // Some repacked archives lie about the size; only warn via the
            // bounds checks below.
        }
        let mut entries = Vec::with_capacity(count as usize);
        let mut pos = 0x10usize;
        for i in 0..count {
            if pos + 8 > bytes.len() {
                return Err(VfsError::BadBigf {
                    path: Default::default(),
                    reason: format!("directory truncated at entry {i}"),
                });
            }
            let offset = be(pos);
            let size = be(pos + 4);
            pos += 8;
            let end = bytes[pos..]
                .iter()
                .position(|&b| b == 0)
                .map(|n| pos + n)
                .ok_or_else(|| VfsError::BadBigf {
                    path: Default::default(),
                    reason: format!("unterminated name at entry {i}"),
                })?;
            let name = String::from_utf8_lossy(&bytes[pos..end])
                .replace('\\', "/")
                .to_string();
            pos = end + 1;
            if offset as usize > bytes.len() || (offset as usize + size as usize) > bytes.len() {
                return Err(VfsError::BadBigf {
                    path: Default::default(),
                    reason: format!("entry {name} out of range ({offset}+{size})"),
                });
            }
            entries.push(VivEntry { name, offset, size });
        }
        if pos > data_offset as usize {
            // Directory overlaps the payload start: tolerate, some tools pad.
            log::warn!("VIV directory ends at {pos:#x}, payload starts at {data_offset:#x}");
        }
        Ok(Self { bytes, entries })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn entries(&self) -> &[VivEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn find(&self, name: &str) -> Option<&VivEntry> {
        let key = member_key(name);
        self.entries.iter().find(|e| member_key(&e.name) == key)
    }

    /// Raw member bytes (QFS still compressed).
    pub fn entry_bytes(&self, entry: &VivEntry) -> &[u8] {
        let start = entry.offset as usize;
        &self.bytes[start..start + entry.size as usize]
    }

    pub fn read_raw(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|e| self.entry_bytes(e))
    }

    /// Member bytes, decompressing QFS if needed.
    pub fn read_member(&self, name: &str) -> Result<Vec<u8>, VfsError> {
        let e = self
            .find(name)
            .ok_or_else(|| VfsError::MemberNotFound(name.to_string()))?;
        let raw = self.entry_bytes(e);
        if is_qfs(raw) {
            decompress_qfs(raw)
        } else {
            Ok(raw.to_vec())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut dir = Vec::new();
        let mut payload = Vec::new();
        let header_len = 0x10 + entries.iter().map(|(n, _)| 8 + n.len() + 1).sum::<usize>();
        for (name, data) in entries {
            let off = header_len + payload.len();
            dir.extend_from_slice(&(off as u32).to_be_bytes());
            dir.extend_from_slice(&(data.len() as u32).to_be_bytes());
            dir.extend_from_slice(name.as_bytes());
            dir.push(0);
            payload.extend_from_slice(data);
        }
        let total = header_len + payload.len();
        let mut out = Vec::new();
        out.extend_from_slice(b"BIGF");
        out.extend_from_slice(&(total as u32).to_be_bytes());
        out.extend_from_slice(&(entries.len() as u32).to_be_bytes());
        out.extend_from_slice(&(header_len as u32).to_be_bytes());
        out.extend_from_slice(&dir);
        out.extend_from_slice(&payload);
        out
    }

    #[test]
    fn round_trip() {
        let data = build(&[("car.fce", b"hello"), ("dash\\fsh", b"world")]);
        let viv = VivArchive::parse(data).unwrap();
        assert_eq!(viv.len(), 2);
        assert_eq!(viv.read_member("CAR.FCE").unwrap(), b"hello");
        assert_eq!(viv.read_raw("dash/fsh").unwrap(), b"world");
    }
}
