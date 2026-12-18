//! Deterministic extraction of a [`SymbolFile`] from a [`FullDump`].

use std::collections::BTreeMap;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::dump::FullDump;
use crate::symbols::{FieldType, InstanceDef, LayoutDef, ScalarSymbol, ScalarType, SymbolFile};

/// The schema version of the extracted JSON (independent of the YAML version).
pub const STATE_SCHEMA: u32 = 1;

/// Numbers-only result of extracting one dump. Deterministically ordered maps
/// make the pretty-printed JSON byte-stable across runs and machines.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExtractedState {
    pub schema: u32,
    /// Runtime base of `SymbolFile::module` in the dump (`*.modules.json`).
    pub module_base: u64,
    pub scalars: BTreeMap<String, Value>,
    /// Fixed pointer tables (raw virtual addresses; no dereferencing).
    pub pointer_arrays: BTreeMap<String, Vec<Option<u64>>>,
    /// Inline arrays of 4-byte values (e.g. the 17-entry sky palette).
    /// `#[serde(default)]` keeps older state JSON files readable.
    #[serde(default)]
    pub arrays: BTreeMap<String, Vec<Value>>,
    /// Struct instances decoded with the named layouts. Missing/zero pointer
    /// slots are JSON `null`; the name is also listed in `missing`.
    pub instances: BTreeMap<String, Vec<Value>>,
    /// Symbol names that could not be read from this dump (hole, missing
    /// module, count cap, null pointer, ...).
    pub missing: Vec<String>,
    /// Non-fatal oddities (e.g. a pointer-array count above `max_count`).
    pub warnings: Vec<String>,
}

impl ExtractedState {
    pub fn scalar_u64(&self, name: &str) -> Option<u64> {
        self.scalars.get(name).and_then(Value::as_u64)
    }

    pub fn scalar_f32(&self, name: &str) -> Option<f32> {
        self.scalars
            .get(name)
            .and_then(Value::as_f64)
            .map(|v| v as f32)
    }

    pub fn scalar_i64(&self, name: &str) -> Option<i64> {
        self.scalars.get(name).and_then(Value::as_i64)
    }

    pub fn scalar_str(&self, name: &str) -> Option<&str> {
        self.scalars.get(name).and_then(Value::as_str)
    }

    /// Instance objects with the null slots filtered out.
    pub fn instance_objects(&self, name: &str) -> Vec<&serde_json::Map<String, Value>> {
        self.instances
            .get(name)
            .map(|v| v.iter().filter_map(Value::as_object).collect())
            .unwrap_or_default()
    }
}

fn relocate(base: u64, image_base: u64, va: u64) -> Option<u64> {
    if va < image_base {
        return None;
    }
    base.checked_add(va - image_base)
}

fn decode_scalar(bytes: &[u8], ty: ScalarType) -> Value {
    let b: [u8; 4] = [bytes[0], bytes[1], bytes[2], bytes[3]];
    match ty {
        ScalarType::U32 => json!(u32::from_le_bytes(b)),
        ScalarType::I32 => json!(i32::from_le_bytes(b)),
        ScalarType::F32 => json!(f32::from_le_bytes(b)),
        ScalarType::Hex32 => json!(format!("0x{:08X}", u32::from_le_bytes(b))),
        ScalarType::Ptr32 => json!(u32::from_le_bytes(b)),
    }
}

fn read_scalar(dump: &FullDump, s: &ScalarSymbol, base: u64, image_base: u64) -> Option<Value> {
    let va = relocate(base, image_base, s.va)?;
    let raw = dump.read(va, s.ty.size())?;
    Some(decode_scalar(raw, s.ty))
}

fn decode_field(bytes: &[u8], offset: usize, ty: FieldType) -> Value {
    match ty {
        FieldType::U32 => {
            let b: [u8; 4] = bytes[offset..offset + 4].try_into().unwrap();
            json!(u32::from_le_bytes(b))
        }
        FieldType::I32 => {
            let b: [u8; 4] = bytes[offset..offset + 4].try_into().unwrap();
            json!(i32::from_le_bytes(b))
        }
        FieldType::F32 => {
            let b: [u8; 4] = bytes[offset..offset + 4].try_into().unwrap();
            json!(f32::from_le_bytes(b))
        }
        FieldType::Ptr32 => {
            let b: [u8; 4] = bytes[offset..offset + 4].try_into().unwrap();
            json!(u32::from_le_bytes(b))
        }
        FieldType::F32x3 => {
            let mut out = Vec::with_capacity(3);
            for k in 0..3 {
                let b: [u8; 4] = bytes[offset + 4 * k..offset + 4 * k + 4]
                    .try_into()
                    .unwrap();
                out.push(f32::from_le_bytes(b));
            }
            json!(out)
        }
    }
}

fn decode_layout(bytes: &[u8], layout: &LayoutDef) -> Value {
    let mut map = serde_json::Map::new();
    for f in &layout.fields {
        let v = decode_field(bytes, f.offset as usize, f.ty);
        map.insert(f.name.clone(), v);
    }
    Value::Object(map)
}

/// Extracts every scalar, pointer array and instance in `syms` from `dump`.
///
/// Unreadable symbols are recorded as `null` + `missing`; the function only
/// returns an error for structural problems (module absent, bad symbol file).
pub fn extract_state(dump: &FullDump, syms: &SymbolFile) -> Result<ExtractedState> {
    let base = dump
        .module_base(&syms.module)
        .with_context(|| format!("module {} is not present in the dump", syms.module))?;
    if base < syms.ida_image_base {
        bail!(
            "module {} base {base:#x} is below ida_image_base {:#x}",
            syms.module,
            syms.ida_image_base
        );
    }

    let mut state = ExtractedState {
        schema: STATE_SCHEMA,
        module_base: base,
        scalars: BTreeMap::new(),
        pointer_arrays: BTreeMap::new(),
        arrays: BTreeMap::new(),
        instances: BTreeMap::new(),
        missing: Vec::new(),
        warnings: Vec::new(),
    };

    for s in &syms.scalars {
        match read_scalar(dump, s, base, syms.ida_image_base) {
            Some(v) => {
                state.scalars.insert(s.name.clone(), v);
            }
            None => {
                state.scalars.insert(s.name.clone(), Value::Null);
                state.missing.push(s.name.clone());
            }
        }
    }

    for p in &syms.pointer_arrays {
        let Some(table_va) = relocate(base, syms.ida_image_base, p.va) else {
            state.missing.push(p.name.clone());
            state.pointer_arrays.insert(p.name.clone(), Vec::new());
            continue;
        };
        let mut out = Vec::with_capacity(p.count as usize);
        for i in 0..p.count {
            let Some(at) = table_va.checked_add(u64::from(i) * 4) else {
                out.push(None);
                continue;
            };
            match dump.read(at, 4) {
                Some(raw) => {
                    let ptr = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as u64;
                    out.push(if ptr == 0 { None } else { Some(ptr) });
                }
                None => {
                    out.push(None);
                }
            }
        }
        if out.iter().all(Option::is_none) && p.count > 0 {
            state.missing.push(p.name.clone());
        }
        state.pointer_arrays.insert(p.name.clone(), out);
    }

    for a in &syms.arrays {
        let count = a.count as usize;
        let Some(va) = relocate(base, syms.ida_image_base, a.va) else {
            state.missing.push(a.name.clone());
            state.arrays.insert(a.name.clone(), Vec::new());
            continue;
        };
        let Some(raw) = dump.read(va, count * a.ty.size()) else {
            state.missing.push(a.name.clone());
            state.arrays.insert(a.name.clone(), Vec::new());
            continue;
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            out.push(decode_scalar(
                &raw[i * 4..i * 4 + 4],
                a.ty,
            ));
        }
        state.arrays.insert(a.name.clone(), out);
    }

    for inst in &syms.instances {
        let name = inst.name().to_string();
        let layout_name = inst.layout().to_string();
        let Some(layout) = syms.layouts.get(&layout_name) else {
            bail!("instance {name} references unknown layout {layout_name}");
        };
        match inst {
            InstanceDef::PointerArray {
                pointers_va,
                count_va,
                max_count,
                ..
            } => {
                let mut rows: Vec<Value> = Vec::new();
                let count = relocate(base, syms.ida_image_base, *count_va)
                    .and_then(|va| dump.read(va, 4))
                    .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                let Some(count) = count else {
                    state.missing.push(format!("{name}.count"));
                    state.instances.insert(name, rows);
                    continue;
                };
                let usable = count.min(*max_count);
                if count > *max_count {
                    state.warnings.push(format!(
                        "{name}: count {count} exceeds max_count {max_count}; clamped"
                    ));
                }
                for i in 0..usable {
                    let ptr_at = relocate(base, syms.ida_image_base, *pointers_va)
                        .and_then(|va| va.checked_add(u64::from(i) * 4));
                    let ptr = ptr_at
                        .and_then(|va| dump.read(va, 4))
                        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                        .unwrap_or(0);
                    if ptr == 0 {
                        rows.push(Value::Null);
                        state.missing.push(format!("{name}[{i}]"));
                        continue;
                    }
                    match dump.read(ptr as u64, layout.stride as usize) {
                        Some(bytes) => rows.push(decode_layout(bytes, layout)),
                        None => {
                            rows.push(Value::Null);
                            state.missing.push(format!("{name}[{i}]"));
                        }
                    }
                }
                state.instances.insert(name, rows);
            }
            InstanceDef::PointerSingleton { pointer_va, .. } => {
                let ptr = relocate(base, syms.ida_image_base, *pointer_va)
                    .and_then(|va| dump.read(va, 4))
                    .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                match ptr {
                    None => {
                        state.missing.push(format!("{name}.pointer"));
                        state.instances.insert(name, Vec::new());
                    }
                    Some(0) => {
                        state.missing.push(format!("{name}.pointer"));
                        state.instances.insert(name, vec![Value::Null]);
                    }
                    Some(p) => match dump.read(p as u64, layout.stride as usize) {
                        Some(bytes) => {
                            state
                                .instances
                                .insert(name, vec![decode_layout(bytes, layout)]);
                        }
                        None => {
                            state.missing.push(name.clone());
                            state.instances.insert(name, vec![Value::Null]);
                        }
                    },
                }
            }
        }
    }

    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dump::{ModuleInfo, Region};
    use crate::symbols::parse_symbols;

    const TEST_SYMBOLS: &str = r#"
version: 1
module: nfs4.exe
ida_image_base: 0x400000
scalars:
  - {name: u, va: 0x401100, type: u32, phase: frame, confidence: verified, evidence: test}
  - {name: i, va: 0x401104, type: i32, phase: frame, confidence: verified, evidence: test}
  - {name: f, va: 0x401108, type: f32, phase: frame, confidence: verified, evidence: test}
  - {name: h, va: 0x40110c, type: hex32, phase: frame, confidence: verified, evidence: test}
  - {name: p, va: 0x401110, type: ptr32, phase: frame, confidence: inferred, evidence: test}
  - {name: gone, va: 0x402ffc, type: u32, phase: frame, confidence: verified, evidence: test}
layouts:
  Thing:
    stride: 16
    fields:
      - {name: x, offset: 0, type: u32, phase: frame, confidence: verified, evidence: test}
      - {name: v, offset: 4, type: f32x3, phase: frame, confidence: inferred, evidence: test}
instances:
  - kind: pointer_array
    name: things
    pointers_va: 0x401000
    count_va: 0x401010
    max_count: 4
    layout: Thing
    phase: frame
    confidence: inferred
    evidence: test
  - kind: pointer_singleton
    name: one
    pointer_va: 0x401014
    layout: Thing
    phase: frame
    confidence: inferred
    evidence: test
pointer_arrays:
  - {name: table, va: 0x401000, count: 2, phase: frame, confidence: verified, evidence: test}
arrays:
  - {name: nums, va: 0x401118, type: u32, count: 3, phase: frame, confidence: verified, evidence: test}
  - {name: floats, va: 0x401124, type: f32, count: 2, phase: frame, confidence: verified, evidence: test}
  - {name: absent, va: 0x401fe0, type: u32, count: 16, phase: frame, confidence: verified, evidence: test}
"#;

    fn put_u32(data: &mut [u8], va: usize, v: u32) {
        data[va - 0x400000..va - 0x400000 + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put_f32(data: &mut [u8], va: usize, v: f32) {
        data[va - 0x400000..va - 0x400000 + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn synthetic_dump() -> FullDump {
        let mut data = vec![0u8; 0x2000];
        put_u32(&mut data, 0x401000, 0x400800);
        put_u32(&mut data, 0x401004, 0x400810);
        put_u32(&mut data, 0x401010, 2);
        put_u32(&mut data, 0x401014, 0x400800);
        put_u32(&mut data, 0x400800, 7);
        put_f32(&mut data, 0x400804, 1.5);
        put_f32(&mut data, 0x400808, 2.5);
        put_f32(&mut data, 0x40080c, 3.5);
        put_u32(&mut data, 0x400810, 9);
        put_u32(&mut data, 0x401100, 42);
        put_u32(&mut data, 0x401104, (-5i32) as u32);
        put_f32(&mut data, 0x401108, 0.75);
        put_u32(&mut data, 0x40110c, 0x0096_96C8);
        put_u32(&mut data, 0x401110, 0x1234_5678);
        put_u32(&mut data, 0x401118, 11);
        put_u32(&mut data, 0x40111c, 22);
        put_u32(&mut data, 0x401120, 33);
        put_f32(&mut data, 0x401124, 0.25);
        put_f32(&mut data, 0x401128, -2.0);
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
    fn decodes_scalars_instances_and_missing() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        let dump = synthetic_dump();
        let s = extract_state(&dump, &syms).unwrap();
        assert_eq!(s.scalar_u64("u"), Some(42));
        assert_eq!(s.scalar_i64("i"), Some(-5));
        assert_eq!(s.scalar_f32("f"), Some(0.75));
        assert_eq!(s.scalar_str("h"), Some("0x009696C8"));
        assert_eq!(s.scalar_u64("p"), Some(0x1234_5678));
        // symbol past the end of the only region
        assert_eq!(s.scalars.get("gone"), Some(&Value::Null));
        assert!(s.missing.contains(&"gone".to_string()));

        assert_eq!(
            s.pointer_arrays.get("table").unwrap(),
            &vec![Some(0x400800), Some(0x400810)]
        );
        let rows = s.instance_objects("things");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].get("x").and_then(Value::as_u64), Some(7));
        assert_eq!(rows[0].get("v").and_then(Value::as_array).unwrap().len(), 3);
        assert_eq!(rows[1].get("x").and_then(Value::as_u64), Some(9));
        assert_eq!(s.instance_objects("one").len(), 1);
        assert_eq!(
            s.arrays.get("nums").unwrap(),
            &vec![json!(11), json!(22), json!(33)]
        );
        assert_eq!(s.arrays.get("floats").unwrap()[1], json!(-2.0));
        // array crossing the end of the only region -> empty + missing
        assert!(s.arrays.get("absent").unwrap().is_empty());
        assert!(s.missing.contains(&"absent".to_string()));
        assert!(s.warnings.is_empty());
    }

    #[test]
    fn pointer_array_count_is_clamped_to_max_count() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        // count = 5 but max_count = 4; only the first two pointers are set.
        let mut data = vec![0u8; 0x2000];
        put_u32(&mut data, 0x401000, 0x400800);
        put_u32(&mut data, 0x401004, 0x400810);
        put_u32(&mut data, 0x401010, 5);
        put_u32(&mut data, 0x401014, 0x400800);
        put_u32(&mut data, 0x400800, 7);
        put_u32(&mut data, 0x400810, 9);
        let dump = FullDump::from_parts(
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
        .unwrap();
        let s = extract_state(&dump, &syms).unwrap();
        assert_eq!(s.instances.get("things").unwrap().len(), 4);
        assert!(s
            .warnings
            .iter()
            .any(|w| w.contains("count 5 exceeds max_count 4")));
        assert!(s.missing.iter().any(|m| m == "things[2]"));
    }

    #[test]
    fn aslr_relocation_uses_module_base() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        let mut data = vec![0u8; 0x2000];
        put_u32(&mut data, 0x401100, 99);
        // same data but module loaded at a different runtime base
        let dump = FullDump::from_parts(
            data,
            vec![Region {
                start: 0x7100_0000,
                end: 0x7100_2000,
                offset: 0,
            }],
            vec![ModuleInfo {
                name: "nfs4.exe".into(),
                base: 0x7100_0000,
                size: 0x2000,
            }],
        )
        .unwrap();
        let s = extract_state(&dump, &syms).unwrap();
        assert_eq!(s.module_base, 0x7100_0000);
        assert_eq!(s.scalar_u64("u"), Some(99));
    }

    #[test]
    fn missing_module_is_an_error() {
        let syms = parse_symbols(TEST_SYMBOLS).unwrap();
        let dump = FullDump::from_parts(
            vec![0u8; 16],
            vec![Region {
                start: 0x1000,
                end: 0x1010,
                offset: 0,
            }],
            vec![ModuleInfo {
                name: "other.exe".into(),
                base: 0x1000,
                size: 0x10,
            }],
        )
        .unwrap();
        assert!(extract_state(&dump, &syms).is_err());
    }
}
