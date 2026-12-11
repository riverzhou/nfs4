//! NFS4 bitmap fonts (`FNTF`) — used for menus and HUD text.
//!
//! Layout (verified on `GAMEART/640.FFN` and `TEXT/ARIAL10B.FFN`):
//!
//! ```text
//! 0x00  "FNTF"
//! 0x04  u32 file size
//! 0x1c  u32 offset of the atlas header
//! 0x20  Glyph records, 11 bytes each, 224 entries (0x20..0xFF):
//!         u16 char; u8 width; u8 height; u16 x; u16 y; u8 advance; u8 u; u8 v;
//! atlas header @0x1c: u32 0x7A, u16 atlasWidth, u16 atlasHeight, 8 zero bytes
//! atlas: 4bpp, high nibble = left pixel, alpha = nibble * 17
//! ```
//!
//! `GAMEART/320.FFN` uses a slightly different header (records are not at
//! 0x20); the 640/ARIAL fonts are decoded first because the HUD uses 640.

use std::collections::HashMap;

use crate::AssetError;

#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub ch: u16,
    pub width: u8,
    pub height: u8,
    pub x: u16,
    pub y: u16,
    pub advance: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Ffn {
    pub atlas_width: u32,
    pub atlas_height: u32,
    pub atlas: Vec<u8>,
    pub glyphs: HashMap<u16, Glyph>,
}

impl Ffn {
    pub fn glyph(&self, ch: char) -> Option<&Glyph> {
        self.glyphs.get(&(ch as u16))
    }

    /// Atlas as RGBA8 (white glyphs, alpha = nibble * 17) for GPU upload.
    pub fn atlas_rgba(&self) -> Vec<u8> {
        let mut out = vec![0u8; (self.atlas_width * self.atlas_height * 4) as usize];
        for i in 0..(self.atlas_width * self.atlas_height) as usize {
            let byte = self.atlas[i / 2];
            let nib = if i % 2 == 0 { byte >> 4 } else { byte & 0x0F };
            let o = i * 4;
            out[o..o + 4].copy_from_slice(&[255, 255, 255, nib * 17]);
        }
        out
    }

    /// Rasterise `text` into RGBA8, white glyphs with the font's alpha.
    pub fn render(&self, text: &str) -> (Vec<u8>, u32, u32) {
        let mut pen = 0u32;
        let height = text
            .chars()
            .filter_map(|c| self.glyph(c))
            .map(|g| g.height as u32)
            .max()
            .unwrap_or(1);
        let mut placed: Vec<(u32, &Glyph)> = Vec::new();
        for ch in text.chars() {
            let Some(g) = self.glyph(ch) else { continue };
            placed.push((pen, g));
            pen += g.advance.max(1) as u32;
        }
        let width = pen.max(1);
        let mut out = vec![0u8; (width * height * 4) as usize];
        for (px, g) in placed {
            for gy in 0..g.height as u32 {
                for gx in 0..g.width as u32 {
                    let sx = g.x as u32 + gx;
                    let sy = g.y as u32 + gy;
                    if sx >= self.atlas_width || sy >= self.atlas_height {
                        continue;
                    }
                    let idx = (sy * self.atlas_width + sx) as usize;
                    let byte = self.atlas[idx / 2];
                    let nib = if idx.is_multiple_of(2) {
                        byte >> 4
                    } else {
                        byte & 0x0F
                    };
                    if nib == 0 {
                        continue;
                    }
                    let dx = px + gx;
                    let dy = gy;
                    if dx >= width || dy >= height {
                        continue;
                    }
                    let o = ((dy * width + dx) * 4) as usize;
                    out[o..o + 4].copy_from_slice(&[255, 255, 255, nib * 17]);
                }
            }
        }
        (out, width, height)
    }
}

pub fn parse(bytes: &[u8]) -> Result<Ffn, AssetError> {
    if bytes.len() < 0x20 || &bytes[0..4] != b"FNTF" {
        return Err(AssetError::BadMagic("FNTF"));
    }
    let atlas_off = u32::from_le_bytes(bytes[0x1c..0x20].try_into().unwrap()) as usize;
    if atlas_off + 16 > bytes.len() || bytes[atlas_off] != 0x7A {
        return Err(AssetError::BadValue("FNTF atlas header"));
    }
    let atlas_width = u16::from_le_bytes([bytes[atlas_off + 4], bytes[atlas_off + 5]]) as u32;
    let atlas_height = u16::from_le_bytes([bytes[atlas_off + 6], bytes[atlas_off + 7]]) as u32;
    if atlas_width == 0 || atlas_height == 0 || atlas_width > 4096 || atlas_height > 4096 {
        return Err(AssetError::BadValue("FNTF atlas size"));
    }
    let atlas_start = atlas_off + 16;
    let atlas_len = (atlas_width as usize * atlas_height as usize).div_ceil(2);
    let atlas = bytes
        .get(atlas_start..atlas_start + atlas_len)
        .ok_or(AssetError::Truncated)?
        .to_vec();

    // Glyph records start at a small header offset and end at the atlas
    // header. Fonts differ in how many glyphs they carry (640/ARIAL: 224,
    // GALEXT18: 45, 320: shifted by 16 bytes), so locate the record table by
    // finding the space (0x20) record with plausible metrics.
    let mut record_start = None;
    for start in 0x20..=0x40usize {
        if start + 11 * 3 > atlas_off {
            break;
        }
        let mut ok = true;
        for k in 0..3usize {
            let o = start + k * 11;
            let ch = u16::from_le_bytes([bytes[o], bytes[o + 1]]);
            let w = bytes[o + 2];
            let h = bytes[o + 3];
            let x = u16::from_le_bytes([bytes[o + 4], bytes[o + 5]]) as u32;
            let y = u16::from_le_bytes([bytes[o + 6], bytes[o + 7]]) as u32;
            if !(0x20..=0xFF).contains(&ch)
                || x + w as u32 > atlas_width
                || y + h as u32 > atlas_height
            {
                ok = false;
                break;
            }
        }
        if ok && u16::from_le_bytes([bytes[start], bytes[start + 1]]) == 0x20 {
            record_start = Some(start);
            break;
        }
    }
    let record_start = record_start.ok_or(AssetError::BadValue("FNTF record area"))?;
    let count = (atlas_off - record_start) / 11;
    let mut glyphs = HashMap::new();
    for i in 0..count {
        let o = record_start + i * 11;
        let ch = u16::from_le_bytes([bytes[o], bytes[o + 1]]);
        let width = bytes[o + 2];
        let height = bytes[o + 3];
        let x = u16::from_le_bytes([bytes[o + 4], bytes[o + 5]]);
        let y = u16::from_le_bytes([bytes[o + 6], bytes[o + 7]]);
        let advance = bytes[o + 8];
        if x as u32 + width as u32 > atlas_width || y as u32 + height as u32 > atlas_height {
            continue;
        }
        glyphs.insert(
            ch,
            Glyph {
                ch,
                width,
                height,
                x,
                y,
                advance,
            },
        );
    }
    if glyphs.is_empty() {
        return Err(AssetError::BadValue("FNTF has no glyphs"));
    }
    Ok(Ffn {
        atlas_width,
        atlas_height,
        atlas,
        glyphs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0u8; 64]).is_err());
    }
}
