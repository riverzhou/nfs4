//! Minimal TGA decoder for the car body/dashboard textures shipped inside
//! `CAR.VIV` (uncompressed true-colour, 24/32 bpp, bottom-left origin).

use crate::AssetError;

#[derive(Debug, Clone)]
pub struct TgaImage {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA8, top-down.
    pub rgba: Vec<u8>,
}

pub fn parse(bytes: &[u8]) -> Result<TgaImage, AssetError> {
    if bytes.len() < 18 {
        return Err(AssetError::Truncated);
    }
    let id_len = bytes[0] as usize;
    let cmap_type = bytes[1];
    let image_type = bytes[2];
    if cmap_type != 0 || image_type != 2 {
        return Err(AssetError::Unsupported(
            "TGA image type (only uncompressed true-colour)",
        ));
    }
    let width = u16::from_le_bytes([bytes[12], bytes[13]]) as usize;
    let height = u16::from_le_bytes([bytes[14], bytes[15]]) as usize;
    let bpp = bytes[16] as usize;
    let desc = bytes[17];
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err(AssetError::BadValue("TGA dimensions"));
    }
    if bpp != 24 && bpp != 32 {
        return Err(AssetError::Unsupported("TGA bit depth"));
    }
    let start = 18 + id_len;
    let stride = bpp / 8;
    let size = width * height * stride;
    let pixels = bytes
        .get(start..start + size)
        .ok_or(AssetError::Truncated)?;

    // TGA row 0 is the bottom row unless bit 5 of the descriptor is set.
    let top_down = desc & 0x20 != 0;
    let mut rgba = vec![0u8; width * height * 4];
    for y in 0..height {
        let src_y = if top_down { y } else { height - 1 - y };
        for x in 0..width {
            let s = (src_y * width + x) * stride;
            let d = (y * width + x) * 4;
            rgba[d] = pixels[s + 2];
            rgba[d + 1] = pixels[s + 1];
            rgba[d + 2] = pixels[s];
            rgba[d + 3] = if stride == 4 { pixels[s + 3] } else { 255 };
        }
    }
    Ok(TgaImage {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0u8; 32]).is_err());
    }
}
