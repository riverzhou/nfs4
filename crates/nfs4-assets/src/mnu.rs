//! NFS4 `.MNU` menu definitions.
//!
//! The shipped menus are plain INI-style text (CRLF): a `[section]` header
//! followed by `key=value` lines. Section names describe the widget kind
//! (`slider`, `button`, `text`, `list`, …); values are layout/behaviour fields
//! such as `x`, `y`, `priority`, `codelink` or localisation ids.

use std::collections::BTreeMap;

use crate::AssetError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub fields: BTreeMap<String, String>,
}

impl Section {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .get(key)
            .or_else(|| self.fields.get(&key.to_ascii_lowercase()))
            .map(String::as_str)
    }

    pub fn get_f32(&self, key: &str) -> Option<f32> {
        self.get(key).and_then(|v| v.trim().parse().ok())
    }

    pub fn get_i32(&self, key: &str) -> Option<i32> {
        self.get(key).and_then(|v| v.trim().parse().ok())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mnu {
    pub sections: Vec<Section>,
}

impl Mnu {
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }

    pub fn kinds(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
    }
}

/// Parse a `.MNU` file. Lines before the first section are ignored; unknown
/// fields are preserved verbatim.
pub fn parse(bytes: &[u8]) -> Result<Mnu, AssetError> {
    let text = std::str::from_utf8(bytes).map_err(|_| AssetError::BadValue("MNU not UTF-8"))?;
    if text.len() > 1 << 20 {
        return Err(AssetError::BadValue("MNU too large"));
    }
    let mut mnu = Mnu::default();
    let mut current: Option<Section> = None;
    for raw in text.lines() {
        let line = raw.trim().trim_end_matches('\r');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if let Some(section) = current.take() {
                mnu.sections.push(section);
            }
            current = Some(Section {
                name: name.trim().to_string(),
                fields: BTreeMap::new(),
            });
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if let Some(section) = current.as_mut() {
            section
                .fields
                .insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }
    if let Some(section) = current {
        mnu.sections.push(section);
    }
    if mnu.sections.is_empty() {
        return Err(AssetError::BadValue("MNU has no sections"));
    }
    Ok(mnu)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[slider]\r\nx=151\r\ny=173\r\npriority=8\r\ncodelink=GAMMA_INTENSITY\r\n\r\n[button]\r\nx=10\r\ny=20\r\nlabel=MSG_APPLY\r\n";

    #[test]
    fn parses_sections_and_fields() {
        let mnu = parse(SAMPLE.as_bytes()).unwrap();
        assert_eq!(mnu.sections.len(), 2);
        let slider = mnu.section("slider").unwrap();
        assert_eq!(slider.get("x"), Some("151"));
        assert_eq!(slider.get_f32("y"), Some(173.0));
        assert_eq!(slider.get("codelink"), Some("GAMMA_INTENSITY"));
        assert_eq!(
            mnu.section("button").unwrap().get("label"),
            Some("MSG_APPLY")
        );
    }

    #[test]
    fn rejects_empty() {
        assert!(parse(b"").is_err());
        assert!(parse(b"x=1\r\n").is_err());
    }
}
