//! Minimal INI reader for NFS4 track/environment files (`TR.INI`, `TRN.INI`).
//!
//! The shipped files are plain CRLF ASCII with `[section]` and `key=value`
//! lines, `//`-style comments, and `[r,g,b]` colour literals.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Ini {
    /// Lower-cased `section.key` -> raw value.
    values: HashMap<String, String>,
}

impl Ini {
    pub fn parse(text: &str) -> Self {
        let mut values = HashMap::new();
        let mut section = String::new();
        for raw in text.lines() {
            let line = raw.split("//").next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_ascii_lowercase();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = format!("{}.{}", section, k.trim().to_ascii_lowercase());
                values.insert(key, v.trim().to_string());
            }
        }
        Self { values }
    }

    pub fn raw(&self, section: &str, key: &str) -> Option<&str> {
        self.values
            .get(&format!(
                "{}.{}",
                section.to_ascii_lowercase(),
                key.to_ascii_lowercase()
            ))
            .map(String::as_str)
    }

    pub fn f32(&self, section: &str, key: &str, default: f32) -> f32 {
        self.raw(section, key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    pub fn i32(&self, section: &str, key: &str, default: i32) -> i32 {
        self.raw(section, key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Parse `[r,g,b]` (or `r,g,b`).
    pub fn rgb(&self, section: &str, key: &str, default: [u8; 3]) -> [u8; 3] {
        let Some(v) = self.raw(section, key) else {
            return default;
        };
        let v = v.trim().trim_start_matches('[').trim_end_matches(']');
        let mut it = v.split(',').filter_map(|p| p.trim().parse::<i32>().ok());
        match (it.next(), it.next(), it.next()) {
            (Some(r), Some(g), Some(b)) => [
                r.clamp(0, 255) as u8,
                g.clamp(0, 255) as u8,
                b.clamp(0, 255) as u8,
            ],
            _ => default,
        }
    }

    /// Parse `[a,b,c,d]` (or comma separated); returns `None` when short.
    pub fn rgba(&self, section: &str, key: &str) -> Option<[u8; 4]> {
        let v = self.raw(section, key)?;
        let v = v.trim().trim_start_matches('[').trim_end_matches(']');
        let mut it = v.split(',').filter_map(|p| p.trim().parse::<i32>().ok());
        let a = it.next()?;
        let b = it.next()?;
        let c = it.next()?;
        let d = it.next()?;
        Some([
            a.clamp(0, 255) as u8,
            b.clamp(0, 255) as u8,
            c.clamp(0, 255) as u8,
            d.clamp(0, 255) as u8,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_colours() {
        let ini = Ini::parse("[strip]\r\nhrzSkyTopColor=[160,140,210]\r\n[fog]\nfogDensity=60\n");
        assert_eq!(ini.rgb("strip", "hrzSkyTopColor", [0; 3]), [160, 140, 210]);
        assert_eq!(ini.f32("fog", "fogdensity", 0.0), 60.0);
    }
}
