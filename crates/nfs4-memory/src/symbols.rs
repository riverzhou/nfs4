//! `docs/memory_symbols.yaml` schema (version 1) and validation.

use std::collections::BTreeMap;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// Evidence confidence, same vocabulary as `docs/ASSET_FORMATS_STATUS.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Address, type and meaning are backed by a decompiled function and a
    /// runtime value consistent with it (or by a directly observed invariant).
    Verified,
    /// Address/type are backed by code, the human-readable name is a best
    /// reading of its use. Treat the number as true, the label as a hint.
    Inferred,
    /// Reserved for documentation placeholders; extractors must not read it.
    Unknown,
}

/// Scalar value types supported by the extractor (all little-endian, 4 B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScalarType {
    U32,
    I32,
    F32,
    /// u32 rendered as an uppercase `0x%08X` string (e.g. packed colour).
    Hex32,
    /// u32 virtual address (kept numeric so it can be compared against a VA).
    Ptr32,
}

impl ScalarType {
    pub const fn size(self) -> usize {
        4
    }
}

/// Field types inside struct layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    U32,
    I32,
    F32,
    Ptr32,
    /// Three little-endian f32 values, serialized as a JSON array.
    F32x3,
}

impl FieldType {
    pub const fn size(self) -> usize {
        match self {
            FieldType::F32x3 => 12,
            _ => 4,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScalarSymbol {
    pub name: String,
    /// Virtual address in the IDA database (image base [`SymbolFile::ida_image_base`]).
    pub va: u64,
    #[serde(rename = "type")]
    pub ty: ScalarType,
    pub phase: String,
    pub confidence: Confidence,
    pub evidence: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FieldDef {
    pub name: String,
    pub offset: u32,
    #[serde(rename = "type")]
    pub ty: FieldType,
    pub phase: String,
    pub confidence: Confidence,
    pub evidence: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LayoutDef {
    /// Size between consecutive objects (the array element stride), bytes.
    pub stride: u32,
    pub fields: Vec<FieldDef>,
}

/// A fixed pointer table whose length is known statically (e.g. 2 cameras).
#[derive(Debug, Clone, Deserialize)]
pub struct PointerArrayDef {
    pub name: String,
    pub va: u64,
    pub count: u32,
    pub phase: String,
    pub confidence: Confidence,
    pub evidence: String,
}

/// A fixed-length inline array of 4-byte values (`count * 4` bytes at `va`).
///
/// Used for globals computed at runtime (e.g. retail's 17-entry sky palette
/// written by `sub_4C9C30`); unlike `pointer_arrays` the entries are values,
/// not addresses.
#[derive(Debug, Clone, Deserialize)]
pub struct ArrayDef {
    pub name: String,
    pub va: u64,
    #[serde(rename = "type")]
    pub ty: ScalarType,
    pub count: u32,
    pub phase: String,
    pub confidence: Confidence,
    pub evidence: String,
}

/// Struct-valued instances extracted from the dump.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InstanceDef {
    /// `*(u32*)(pointers_va + 4*i)` for `i < min(count_va, max_count)`,
    /// each decoded with `layout`.
    PointerArray {
        name: String,
        pointers_va: u64,
        count_va: u64,
        max_count: u32,
        layout: String,
        phase: String,
        confidence: Confidence,
        evidence: String,
    },
    /// `*(u32*)pointer_va` is one pointer decoded with `layout`.
    PointerSingleton {
        name: String,
        pointer_va: u64,
        layout: String,
        phase: String,
        confidence: Confidence,
        evidence: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct SymbolFile {
    pub version: u32,
    /// Module name as it appears in `*.modules.json` (`nfs4.exe`).
    pub module: String,
    /// Image base the `va` values are relative to (IDA's `0x400000`).
    pub ida_image_base: u64,
    #[serde(default)]
    pub scalars: Vec<ScalarSymbol>,
    #[serde(default)]
    pub layouts: BTreeMap<String, LayoutDef>,
    #[serde(default)]
    pub pointer_arrays: Vec<PointerArrayDef>,
    /// Inline arrays of 4-byte values; extracted as a JSON array per name.
    #[serde(default)]
    pub arrays: Vec<ArrayDef>,
    #[serde(default)]
    pub instances: Vec<InstanceDef>,
}

impl InstanceDef {
    pub fn name(&self) -> &str {
        match self {
            InstanceDef::PointerArray { name, .. } | InstanceDef::PointerSingleton { name, .. } => {
                name
            }
        }
    }

    pub fn layout(&self) -> &str {
        match self {
            InstanceDef::PointerArray { layout, .. }
            | InstanceDef::PointerSingleton { layout, .. } => layout,
        }
    }
}

/// Parses and validates a symbol table.
pub fn parse_symbols(text: &str) -> Result<SymbolFile> {
    let file: SymbolFile =
        serde_yaml::from_str(text).context("memory_symbols.yaml is not valid")?;
    validate(&file)?;
    Ok(file)
}

fn validate(file: &SymbolFile) -> Result<()> {
    if file.version != 1 {
        bail!(
            "unsupported memory_symbols version {} (expected 1)",
            file.version
        );
    }
    if file.module.is_empty() {
        bail!("memory_symbols: empty module name");
    }
    if file.ida_image_base == 0 {
        bail!("memory_symbols: ida_image_base must be non-zero");
    }

    let mut names = std::collections::BTreeSet::new();
    let mut check_name = |name: &str, what: &str| -> Result<()> {
        if name.is_empty() {
            bail!("memory_symbols: empty {what} name");
        }
        if !names.insert((what.to_string(), name.to_string())) {
            bail!("memory_symbols: duplicate {what} name {name:?}");
        }
        Ok(())
    };

    for s in &file.scalars {
        check_name(&s.name, "scalar")?;
        if s.va < file.ida_image_base {
            bail!(
                "scalar {} at {:#x} is below ida_image_base {:#x}",
                s.name,
                s.va,
                file.ida_image_base
            );
        }
        if s.evidence.trim().is_empty() {
            bail!("scalar {} has no evidence", s.name);
        }
        if s.confidence == Confidence::Unknown {
            bail!(
                "scalar {} is marked unknown; extractors must not read it",
                s.name
            );
        }
    }
    for p in &file.pointer_arrays {
        check_name(&p.name, "pointer array")?;
        if p.count == 0 {
            bail!("pointer array {} has zero count", p.name);
        }
        if p.va < file.ida_image_base {
            bail!("pointer array {} is below ida_image_base", p.name);
        }
    }
    for a in &file.arrays {
        check_name(&a.name, "array")?;
        if a.count == 0 || a.count > 4096 {
            bail!("array {} has invalid count {}", a.name, a.count);
        }
        if a.va < file.ida_image_base {
            bail!("array {} is below ida_image_base", a.name);
        }
        if a.evidence.trim().is_empty() {
            bail!("array {} has no evidence", a.name);
        }
        if a.confidence == Confidence::Unknown {
            bail!(
                "array {} is marked unknown; extractors must not read it",
                a.name
            );
        }
    }
    for (layout_name, layout) in &file.layouts {
        if layout.stride == 0 {
            bail!("layout {layout_name}: zero stride");
        }
        let mut offsets = std::collections::BTreeSet::new();
        for f in &layout.fields {
            let end = f.offset as u64 + f.ty.size() as u64;
            if end > layout.stride as u64 {
                bail!(
                    "layout {layout_name}: field {} [{:#x},{:#x}) exceeds stride {:#x}",
                    f.name,
                    f.offset,
                    end,
                    layout.stride
                );
            }
            if !offsets.insert(f.offset) {
                bail!("layout {layout_name}: two fields at offset {:#x}", f.offset);
            }
            if f.evidence.trim().is_empty() {
                bail!("layout {layout_name}: field {} has no evidence", f.name);
            }
        }
    }
    for inst in &file.instances {
        check_name(inst.name(), "instance")?;
        let layout = inst.layout();
        if !file.layouts.contains_key(layout) {
            bail!(
                "instance {} references unknown layout {layout}",
                inst.name()
            );
        }
        if let InstanceDef::PointerArray {
            max_count,
            pointers_va,
            ..
        } = inst
        {
            if *max_count == 0 {
                bail!("instance {} has max_count 0", inst.name());
            }
            if *pointers_va < file.ida_image_base {
                bail!(
                    "instance {} pointer table is below ida_image_base",
                    inst.name()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_symbols_parse_and_cover_the_known_values() {
        let file = crate::default_symbols().expect("embedded symbol table must parse");
        assert_eq!(file.module, "nfs4.exe");
        assert_eq!(file.ida_image_base, 0x400000);
        let names: Vec<_> = file.scalars.iter().map(|s| s.name.as_str()).collect();
        for want in [
            "display.screen_width",
            "racers.count",
            "race.sim_tick",
            "race.start_tick",
            "fog.color",
            "render.gamma",
            "input.native_cursor_x",
        ] {
            assert!(names.contains(&want), "missing scalar {want}");
        }
        assert!(file.layouts.contains_key("Racer"));
        assert!(file.layouts.contains_key("CameraPose"));
    }

    #[test]
    fn rejects_unknown_version_and_out_of_bounds_field() {
        let base = "version: 1\nmodule: nfs4.exe\nida_image_base: 0x400000\n";
        let bad_version = base.replace("version: 1", "version: 2");
        assert!(parse_symbols(&bad_version).is_err());

        let bad_field = format!(
            "{base}layouts:\n  X:\n    stride: 4\n    fields:\n      - {{name: a, offset: 0, type: f32x3, phase: frame, confidence: verified, evidence: x}}\n"
        );
        assert!(parse_symbols(&bad_field).is_err());
    }

    #[test]
    fn rejects_unknown_layout_reference() {
        let text = "version: 1\nmodule: nfs4.exe\nida_image_base: 0x400000\ninstances:\n  - kind: pointer_singleton\n    name: x\n    pointer_va: 0x401000\n    layout: Nope\n    phase: frame\n    confidence: verified\n    evidence: x\n";
        assert!(parse_symbols(text).is_err());
    }
}
