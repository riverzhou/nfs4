//! HUD layout files (`DATA/GAMEART/HUD*.POS`).
//!
//! Each line is `Name: (x, y) - (width, height)` in normalised screen
//! coordinates (0..1). Different files cover 4:3 / 16:9 / widescreen variants
//! and different HUD styles.

use crate::AssetError;

#[derive(Debug, Clone)]
pub struct PosItem {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Default)]
pub struct PosLayout {
    pub items: Vec<PosItem>,
}

impl PosLayout {
    pub fn get(&self, name: &str) -> Option<&PosItem> {
        self.items
            .iter()
            .find(|i| i.name.eq_ignore_ascii_case(name))
    }

    pub fn visible(&self) -> impl Iterator<Item = &PosItem> {
        self.items
            .iter()
            .filter(|i| i.width > 0.0 && i.height > 0.0)
    }
}

pub fn parse(text: &str) -> Result<PosLayout, AssetError> {
    let mut items = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim().to_string();
        // "(x,y) - (w,h)"
        let mut nums = Vec::with_capacity(4);
        let mut cur = String::new();
        for ch in rest.chars() {
            match ch {
                '0'..='9' | '.' | '-' | '+' => cur.push(ch),
                _ => {
                    if !cur.is_empty() {
                        if let Ok(v) = cur.parse::<f32>() {
                            nums.push(v);
                        }
                        cur.clear();
                    }
                }
            }
        }
        if !cur.is_empty() {
            if let Ok(v) = cur.parse::<f32>() {
                nums.push(v);
            }
        }
        if nums.len() < 4 {
            return Err(AssetError::BadValue("POS line"));
        }
        items.push(PosItem {
            name,
            x: nums[0],
            y: nums[1],
            width: nums[2],
            height: nums[3],
        });
    }
    Ok(PosLayout { items })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sample() {
        let layout = parse("Speedometer:    (0.132812,0.000000) - (0.128125,0.158333)\n").unwrap();
        let item = layout.get("speedometer").unwrap();
        assert!((item.x - 0.132812).abs() < 1e-6);
        assert!((item.height - 0.158333).abs() < 1e-6);
    }
}
