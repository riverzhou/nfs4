#![recursion_limit = "512"]

//! Stage-1 extractor: parse an NFS4MEMJ frame journal (standalone `.mfs` or an
//! embedded block in a raw full-process dump) into JSON + binary artifacts.
//!
//! Outputs (under `--out-dir`):
//!   manifest.json          frame/size, per-event-kind counts, draw totals,
//!                          texture table (slot, size, png path, checksum)
//!   textures/slot_NNNN_WxH.png   final RGBA8 texture shadow pixels (baseline +
//!                          Alloc/Update/Free/Reset events applied in order)
//!   stream.bin             NFS4JSTR v1: every DrawMesh (vertices 32 B + indices)
//!   events.json            per-event summary (kind, payload sizes only)
//!
//! The journal is our own driver's CPU shadow of the retail frame, so this is
//! the stage-1 "dump → JSON/BIN" step for the 4-phase rebuild plan.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Parser;
use nfs4_gfx::memjournal::{self, Event, Snapshot};

#[derive(Parser, Debug)]
#[command(name = "journal_extract", about = "NFS4MEMJ → JSON manifest + PNG textures + BIN draw stream")]
struct Cli {
    /// `.mfs` snapshot or a raw process memory dump containing NFS4MEMJ.
    snapshot: PathBuf,
    /// Output directory (created if missing).
    #[arg(short, long)]
    out_dir: PathBuf,
}

struct SlotTex {
    w: u32,
    h: u32,
    pixels: Vec<u8>,
}

fn load_any(path: &Path) -> Result<Snapshot> {
    match memjournal::load_snapshot(path) {
        Ok(s) => Ok(s),
        Err(direct_err) => {
            let blob = std::fs::read(path)
                .with_context(|| format!("reading memory dump {}", path.display()))?;
            match memjournal::find_snapshot_in_dump(&blob) {
                Some((offset, snap)) => {
                    eprintln!("embedded NFS4MEMJ at file offset {offset:#x}");
                    Ok(snap)
                }
                None => Err(direct_err).with_context(|| {
                    format!("{} is neither NFS4MEMJ nor a dump containing it", path.display())
                }),
            }
        }
    }
}

fn kind_of(ev: &Event) -> &'static str {
    match ev {
        Event::SetLogicalRect(..) => "SetLogicalRect",
        Event::ClearDepthRect(..) => "ClearDepthRect",
        Event::SetPointFilter(_) => "SetPointFilter",
        Event::SetState { .. } => "SetState",
        Event::SetOverlayActive(_) => "SetOverlayActive",
        Event::SetTexture(_) => "SetTexture",
        Event::AllocTexture { .. } => "AllocTexture",
        Event::UpdateTexture { .. } => "UpdateTexture",
        Event::ResetTextures => "ResetTextures",
        Event::FreeTexture(_) => "FreeTexture",
        Event::ClearLiveState706 => "ClearLiveState706",
        Event::SetClearColor(_) => "SetClearColor",
        Event::SetClearGamma(_) => "SetClearGamma",
        Event::ClearWindow => "ClearWindow",
        Event::BeginFrame => "BeginFrame",
        Event::EndFrame => "EndFrame",
        Event::BeginOverlayHud(_) => "BeginOverlayHud",
        Event::SwitchOverlayLayer(_) => "SwitchOverlayLayer",
        Event::CompositeOverlay(_) => "CompositeOverlay",
        Event::DrawMesh { .. } => "DrawMesh",
        Event::DrawLineVertices { .. } => "DrawLineVertices",
        Event::SetHudFitArea(_) => "SetHudFitArea",
        Event::SetGamma(_) => "SetGamma",
        Event::SetPerspectiveCorrection(_) => "SetPerspectiveCorrection",
    }
}

fn write_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Result<()> {
    let file = File::create(path)?;
    let mut enc = png::Encoder::new(BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header()?;
    writer.write_image_data(rgba)?;
    Ok(())
}

/// FNV-1a 64-bit, enough to identify texture payloads in the manifest.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let Snapshot {
        width,
        height,
        frame_index,
        baseline,
        events,
    } = load_any(&cli.snapshot)?;

    std::fs::create_dir_all(&cli.out_dir)?;
    let tex_dir = cli.out_dir.join("textures");
    std::fs::create_dir_all(&tex_dir)?;

    // Materialise final texture slots: baseline + alloc/update/free/reset.
    let mut slots: Vec<Option<SlotTex>> = baseline
        .textures
        .iter()
        .map(|o| {
            o.as_ref().map(|t| SlotTex {
                w: t.width,
                h: t.height,
                pixels: t.rgba.as_ref().clone(),
            })
        })
        .collect();
    let mut allocated = 0u32;
    let mut updated = 0u32;
    let mut freed = 0u32;
    let mut resets = 0u32;
    let mut bad_update_len = 0u32;
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut draw_count = 0u64;
    let mut draw_verts = 0u64;
    let mut draw_indices = 0u64;
    let mut line_count = 0u64;

    for ev in &events {
        *counts.entry(kind_of(ev).to_string()).or_default() += 1;
        match ev {
            Event::AllocTexture {
                slot,
                width: w,
                height: h,
            } => {
                let idx = *slot as usize;
                if slots.len() <= idx {
                    slots.resize_with(idx + 1, || None);
                }
                slots[idx] = Some(SlotTex {
                    w: *w,
                    h: *h,
                    pixels: vec![0u8; (*w as usize) * (*h as usize) * 4],
                });
                allocated += 1;
            }
            Event::UpdateTexture {
                slot,
                width: w,
                height: h,
                bytes,
            } => {
                let idx = *slot as usize;
                if slots.len() <= idx {
                    slots.resize_with(idx + 1, || None);
                }
                if bytes.len() == (*w as usize) * (*h as usize) * 4 {
                    slots[idx] = Some(SlotTex {
                        w: *w,
                        h: *h,
                        pixels: bytes.clone(),
                    });
                    updated += 1;
                } else {
                    bad_update_len += 1;
                }
            }
            Event::FreeTexture(slot) => {
                if let Some(s) = slots.get_mut(*slot as usize) {
                    *s = None;
                }
                freed += 1;
            }
            Event::ResetTextures => {
                for s in &mut slots {
                    *s = None;
                }
                resets += 1;
            }
            Event::DrawMesh {
                vertices, indices, ..
            } => {
                draw_count += 1;
                draw_verts += vertices.len() as u64;
                draw_indices += indices.len() as u64;
            }
            Event::DrawLineVertices { .. } => line_count += 1,
            _ => {}
        }
    }

    // PNG textures + manifest table.
    let mut tex_table = Vec::new();
    for (slot, t) in slots.iter().enumerate() {
        let Some(t) = t else { continue };
        if t.w == 0 || t.h == 0 || t.pixels.len() != (t.w as usize) * (t.h as usize) * 4 {
            continue;
        }
        let name = format!("slot_{slot:04}_{}x{}.png", t.w, t.h);
        write_png(&tex_dir.join(&name), t.w, t.h, &t.pixels)?;
        tex_table.push(serde_json::json!({
            "slot": slot,
            "width": t.w,
            "height": t.h,
            "png": format!("textures/{name}"),
            "rgba_bytes": t.pixels.len(),
            "fnv1a_64": format!("{:016x}", fnv1a(&t.pixels)),
        }));
    }

    // stream.bin: NFS4JSTR v1 draw stream (vertices are written field by field
    // in the documented Rvx layout: x,y,z,rhw,color,specular,u,v = 32 bytes).
    let mut stream = Vec::new();
    stream.extend_from_slice(b"NFS4JSTR");
    put_u32(&mut stream, 1);
    stream.extend_from_slice(&frame_index.to_le_bytes());
    put_u32(&mut stream, width);
    put_u32(&mut stream, height);
    put_u32(&mut stream, draw_count as u32);
    for ev in &events {
        if let Event::DrawMesh {
            vertices,
            indices,
            tint,
        } = ev
        {
            put_u32(&mut stream, vertices.len() as u32);
            put_u32(&mut stream, indices.len() as u32);
            for c in tint {
                put_f32(&mut stream, *c);
            }
            for v in vertices {
                put_f32(&mut stream, v.x);
                put_f32(&mut stream, v.y);
                put_f32(&mut stream, v.z);
                put_f32(&mut stream, v.rhw);
                put_u32(&mut stream, v.color);
                put_u32(&mut stream, v.specular);
                put_f32(&mut stream, v.u);
                put_f32(&mut stream, v.v);
            }
            for i in indices {
                put_u32(&mut stream, *i);
            }
        }
    }
    {
        let mut f = BufWriter::new(File::create(cli.out_dir.join("stream.bin"))?);
        f.write_all(&stream)?;
        f.flush()?;
    }

    // events.json: per-event kind + payload sizes (no large payload bytes).
    let mut ev_json: Vec<serde_json::Value> = Vec::with_capacity(events.len());
    for (i, ev) in events.iter().enumerate() {
        let mut obj = serde_json::Map::new();
        obj.insert("i".into(), serde_json::json!(i));
        obj.insert("kind".into(), serde_json::json!(kind_of(ev)));
        match ev {
            Event::DrawMesh {
                vertices, indices, ..
            } => {
                obj.insert("vertices".into(), serde_json::json!(vertices.len()));
                obj.insert("indices".into(), serde_json::json!(indices.len()));
            }
            Event::UpdateTexture {
                slot,
                width,
                height,
                bytes,
            } => {
                obj.insert("slot".into(), serde_json::json!(slot));
                obj.insert("width".into(), serde_json::json!(width));
                obj.insert("height".into(), serde_json::json!(height));
                obj.insert("bytes".into(), serde_json::json!(bytes.len()));
            }
            Event::AllocTexture {
                slot,
                width,
                height,
            } => {
                obj.insert("slot".into(), serde_json::json!(slot));
                obj.insert("width".into(), serde_json::json!(width));
                obj.insert("height".into(), serde_json::json!(height));
            }
            Event::SetState { key, kind, bits } => {
                obj.insert("key".into(), serde_json::json!(key));
                // NOTE: "kind" is already the event-kind string; the THRASH
                // state value type (0=U32/1=F32/2=Ptr) goes in "state_kind".
                obj.insert("state_kind".into(), serde_json::json!(kind));
                obj.insert("bits".into(), serde_json::json!(bits));
            }
            Event::SetTexture(t) => {
                obj.insert("texture".into(), serde_json::json!(t));
            }
            _ => {}
        }
        ev_json.push(serde_json::Value::Object(obj));
    }
    std::fs::write(
        cli.out_dir.join("events.json"),
        serde_json::to_string(&ev_json)?,
    )?;

    let manifest = serde_json::json!({
        "format": "NFS4MEMJ ext v1",
        "frame": frame_index,
        "width": width,
        "height": height,
        "events_total": events.len(),
        "event_kinds": counts,
        "draws": {
            "count": draw_count,
            "vertices": draw_verts,
            "indices": draw_indices,
            "triangles": draw_indices / 3,
            "line_events": line_count,
        },
        "textures": {
            "baseline_slots": baseline.textures.len(),
            "final_slots": slots.iter().filter(|s| s.is_some()).count(),
            "alloc_events": allocated,
            "update_events": updated,
            "bad_update_len_events": bad_update_len,
            "free_events": freed,
            "reset_events": resets,
            "files": tex_table,
        },
        "stream_bin": {
            "magic": "NFS4JSTR",
            "version": 1,
            "bytes": stream.len(),
            "vertex_stride": 32,
        },
    });
    std::fs::write(
        cli.out_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    // ---- baseline.json: full DriverBaseline + VisualBaseline (+ state map).
    let rect_json = |r: memjournal::RectI| {
        serde_json::json!({"x": r.x, "y": r.y, "w": r.w, "h": r.h})
    };
    let s = &baseline.state;
    let states_json: Vec<serde_json::Value> = baseline
        .states
        .iter()
        .map(|(k, kind, bits)| {
            serde_json::json!({"key": k, "kind": kind, "bits": format!("0x{bits:08x}")})
        })
        .collect();
    let v = &baseline.visual;
    let baseline_json = serde_json::json!({
        "format": "NFS4MEMJ baseline ext v1",
        "frame": frame_index,
        "msaa_config": baseline.msaa_config,
        "anisotropy_config": baseline.anisotropy_config,
        "states": states_json,
        "thrash_state": {
            "depth_test": s.depth_test, "depth_write": s.depth_write,
            "alpha_blend": s.alpha_blend, "cull": s.cull, "fog": s.fog,
            "texture_filter_linear": s.texture_filter_linear,
            "alpha_test": s.alpha_test, "blend_mode": s.blend_mode, "zfunc": s.zfunc
        },
        "clear_color": format!("0x{:08X}", baseline.clear_color),
        "clear_gamma": baseline.clear_gamma,
        "alpha_func": baseline.alpha_func,
        "alpha_ref": baseline.alpha_ref,
        "depth_bias": baseline.depth_bias,
        "fog_mode": baseline.fog_mode,
        "fog_enabled": baseline.fog_enabled,
        "fog_type": baseline.fog_type,
        "fog_density": baseline.fog_density,
        "fog_near": baseline.fog_near,
        "fog_far": baseline.fog_far,
        "fog_depth_near": baseline.fog_depth_near,
        "fog_depth_far": baseline.fog_depth_far,
        "fog_color": baseline.fog_color,
        "blend_preset_raw": baseline.blend_preset_raw,
        "state706_live": baseline.state706_live,
        "overlay_active": baseline.overlay_active,
        "current_texture": baseline.current_texture,
        "texture_slots_nonempty": baseline.textures.iter().filter(|t| t.is_some()).count(),
        "visual": {
            "view_key": {
                "depth": v.view_key.depth, "zwrite": v.view_key.zwrite,
                "cull": v.view_key.cull, "blend": v.view_key.blend, "zfunc": v.view_key.zfunc
            },
            "depth_bias": v.depth_bias,
            "gamma": v.gamma,
            "alpha_func": v.alpha_func,
            "alpha_reference": v.alpha_reference,
            "fog_mode": v.fog_mode,
            "fog_density": v.fog_density,
            "fog_near": v.fog_near,
            "fog_far": v.fog_far,
            "fog_depth_near": v.fog_depth_near,
            "fog_depth_far": v.fog_depth_far,
            "fog_color": v.fog_color,
            "flags": v.flags,
            "use_point": v.use_point,
            "use_repeat": v.use_repeat,
            "logical": rect_json(v.logical),
            "hud_fit": v.hud_fit.map(rect_json),
            "scissor": v.scissor.map(rect_json),
            "clear_color": v.clear_color,
            "freeze_auto": v.freeze_auto
        }
    });
    std::fs::write(
        cli.out_dir.join("baseline.json"),
        serde_json::to_string_pretty(&baseline_json)? + "
",
    )?;

    eprintln!(
        "journal_extract: frame {frame_index} {width}x{height}, {} events, {} draws ({} verts), {} texture files -> {}",
        events.len(),
        draw_count,
        draw_verts,
        tex_table.len(),
        cli.out_dir.display()
    );
    Ok(())
}
