//! Indexed / true-colour FSH texture archives (`SHPI`).
//!
//! Layout verified against all 321 archives shipped with NFS4 (see
//! `docs/ASSET_FORMATS.md` §4):
//!
//! ```text
//! +0x00  "SHPI", i32 fileSize, i32 numEntries, "GIMX"
//! +0x10  { char name[4]; i32 offset; } * numEntries
//! entry: { i32 code; i16 width; i16 height; i16 misc[4]; }
//!        payload (width*height*bpp/8)
//!        optional attachments chained by (code >> 8)
//! ```
//!
//! Only formats `0x78` (RGB565), `0x7B` (indexed 8-bit + ARGB1555 palette),
//! `0x7D` (BGRA8888), `0x7E` (ARGB1555) and `0x7F` (BGR888) occur in NFS4.
//! There are no mipmaps and no DXT data in this title.

use crate::AssetError;

#[derive(Debug, Clone)]
pub struct FshImage {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub format: u8,
    /// Tightly packed RGBA8, row major, top-down.
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct FshArchive {
    /// One slot per directory entry; `None` when the entry is not a bitmap we
    /// can decode (text attachment, unknown format, ...). Indices must be kept
    /// stable because track polygons reference them.
    pub images: Vec<Option<FshImage>>,
    pub names: Vec<String>,
}

impl FshArchive {
    pub fn len(&self) -> usize {
        self.images.len()
    }

    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }

    pub fn image(&self, index: usize) -> Option<&FshImage> {
        self.images.get(index).and_then(|i| i.as_ref())
    }

    pub fn decoded_count(&self) -> usize {
        self.images.iter().filter(|i| i.is_some()).count()
    }
}

fn u32_at(b: &[u8], off: usize) -> Result<u32, AssetError> {
    b.get(off..off + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn i16_at(b: &[u8], off: usize) -> Result<i16, AssetError> {
    b.get(off..off + 2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .ok_or(AssetError::Truncated)
}

pub fn parse(bytes: &[u8]) -> Result<FshArchive, AssetError> {
    if bytes.len() < 16 || &bytes[0..4] != b"SHPI" {
        return Err(AssetError::BadMagic("SHPI"));
    }
    let count = u32_at(bytes, 8)? as usize;
    if count > 16_384 {
        return Err(AssetError::BadValue("FSH entry count"));
    }
    let mut images = Vec::with_capacity(count);
    let mut names = Vec::with_capacity(count);
    for i in 0..count {
        let dir = 16 + i * 8;
        let name_raw = bytes.get(dir..dir + 4).ok_or(AssetError::Truncated)?;
        let name = String::from_utf8_lossy(name_raw).to_string();
        let offset = u32_at(bytes, dir + 4)? as usize;
        names.push(name.clone());
        images.push(decode_entry(bytes, i, name, offset).ok());
    }
    Ok(FshArchive { images, names })
}

fn decode_entry(
    bytes: &[u8],
    index: usize,
    name: String,
    offset: usize,
) -> Result<FshImage, AssetError> {
    let code = u32_at(bytes, offset)?;
    let format = (code & 0xFF) as u8;
    if format & 0x80 != 0 {
        return Err(AssetError::Unsupported("compressed FSH entry"));
    }
    let width = i16_at(bytes, offset + 4)? as i32;
    let height = i16_at(bytes, offset + 6)? as i32;
    if width <= 0 || height <= 0 || width > 4096 || height > 4096 {
        return Err(AssetError::BadValue("FSH dimensions"));
    }
    let (w, h) = (width as usize, height as usize);
    let bpp = match format {
        0x78 => 16,
        0x7B => 8,
        0x7D => 32,
        0x7E => 16,
        0x7F => 24,
        _ => return Err(AssetError::Unsupported("FSH pixel format")),
    };
    let pixel_bytes = w * h * bpp / 8;
    let start = offset + 16;
    let pixels = bytes
        .get(start..start + pixel_bytes)
        .ok_or(AssetError::Truncated)?;

    let mut raw = Vec::with_capacity(pixel_bytes);
    let mut palette: Option<Vec<[u8; 4]>> = None;
    if format == 0x7B {
        let next = (code >> 8) as usize;
        if next == 0 {
            return Err(AssetError::BadValue("indexed FSH without palette"));
        }
        let pal = offset.checked_add(next).ok_or(AssetError::Truncated)?;
        let pal_code = u32_at(bytes, pal)?;
        let pal_format = (pal_code & 0xFF) as u8;
        let pal_count = i16_at(bytes, pal + 4)?.max(0) as usize;
        if pal_count == 0 || pal_count > 256 {
            return Err(AssetError::BadValue("FSH palette size"));
        }
        let pal_bytes = bytes
            .get(pal + 16..pal + 16 + pal_count * 2)
            .ok_or(AssetError::Truncated)?;
        let mut colours = Vec::with_capacity(256);
        for c in pal_bytes.as_chunks::<2>().0 {
            let v = u16::from_le_bytes([c[0], c[1]]);
            colours.push(match pal_format {
                0x2D | 0x23 => {
                    let a = if v & 0x8000 != 0 { 255 } else { 0 };
                    [
                        expand5((v >> 10) & 0x1F),
                        expand5((v >> 5) & 0x1F),
                        expand5(v & 0x1F),
                        a,
                    ]
                }
                0x29 => [
                    expand5((v >> 11) & 0x1F),
                    expand6((v >> 5) & 0x3F),
                    expand5(v & 0x1F),
                    255,
                ],
                _ => return Err(AssetError::Unsupported("FSH palette format")),
            });
        }
        palette = Some(colours);
        raw = pixels.to_vec();
    }

    let mut rgba = Vec::with_capacity(w * h * 4);
    match format {
        0x78 => {
            for px in pixels.as_chunks::<2>().0 {
                let v = u16::from_le_bytes([px[0], px[1]]);
                rgba.extend_from_slice(&[
                    expand5((v >> 11) & 0x1F),
                    expand6((v >> 5) & 0x3F),
                    expand5(v & 0x1F),
                    255,
                ]);
            }
        }
        0x7E => {
            for px in pixels.as_chunks::<2>().0 {
                let v = u16::from_le_bytes([px[0], px[1]]);
                let a = if v & 0x8000 != 0 { 255 } else { 0 };
                rgba.extend_from_slice(&[
                    expand5((v >> 10) & 0x1F),
                    expand5((v >> 5) & 0x1F),
                    expand5(v & 0x1F),
                    a,
                ]);
            }
        }
        0x7D => {
            for px in pixels.as_chunks::<4>().0 {
                // on-disk B,G,R,A
                rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
            }
        }
        0x7F => {
            for px in pixels.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
        }
        0x7B => {
            let pal = palette.as_ref().unwrap();
            for &idx in &raw {
                let c = pal.get(idx as usize).copied().unwrap_or([255, 0, 255, 255]);
                rgba.extend_from_slice(&c);
            }
        }
        _ => unreachable!(),
    }

    Ok(FshImage {
        index,
        name,
        width: w as u32,
        height: h as u32,
        format,
        rgba,
    })
}

#[inline]
fn expand5(v: u16) -> u8 {
    let v = v as u8 & 0x1F;
    (v << 3) | (v >> 2)
}

#[inline]
fn expand6(v: u16) -> u8 {
    let v = v as u8 & 0x3F;
    (v << 2) | (v >> 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_fsh() {
        assert!(parse(b"not a fsh file").is_err());
    }
}
