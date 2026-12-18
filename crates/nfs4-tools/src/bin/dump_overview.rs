//! Stage-1e forensic overview: parse a raw full-process dump's own structure
//! (ranges / modules) and locate embedded NFS4MEMJ / NFS4GST1 blocks.
//!
//! Output is numbers + module names only (no game bytes).

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use nfs4_memory::gstate::GameStateBlob;
use nfs4_memory::FullDump;

#[derive(Parser, Debug)]
#[command(name = "dump_overview", about = "dump structure overview: modules, ranges, embedded journals")]
struct Cli {
    dump: PathBuf,
    #[arg(short, long)]
    out: Option<PathBuf>,
}

fn find_all(data: &[u8], magic: &[u8; 8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 8 <= data.len() {
        match data[i..].windows(8).position(|w| w == magic) {
            Some(rel) => {
                out.push(i + rel);
                i += rel + 1;
            }
            None => break,
        }
    }
    out
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let dump = FullDump::open(&cli.dump)
        .with_context(|| format!("opening {}", cli.dump.display()))?;
    let data = dump.data();

    // NFS4MEMJ blocks: decode the valid ones with the public journal API.
    let memj_magic = *b"NFS4MEMJ";
    let mut memj = Vec::new();
    for off in find_all(data, &memj_magic) {
        if let Some((o, snap)) = nfs4_gfx::memjournal::find_snapshot_in_dump(&data[off..]) {
            if o == 0 {
                memj.push(serde_json::json!({
                    "offset": off, "frame": snap.frame_index,
                    "width": snap.width, "height": snap.height,
                    "events": snap.events.len(),
                    "baseline_textures": snap.baseline.textures.iter().filter(|t| t.is_some()).count(),
                }));
            }
        }
    }

    // NFS4GST1 blocks: validate via the nfs4-memory blob parser.
    let gst_magic = *b"NFS4GST1";
    let mut gst = Vec::new();
    for off in find_all(data, &gst_magic) {
        if let Ok(blob) = GameStateBlob::parse(&data[off..data.len().min(off + 64)]) {
            gst.push(serde_json::json!({
                "offset": off, "frame": blob.frame_index,
                "module_base": blob.module_base, "region_va": blob.region_va,
                "region_len": blob.region_len(),
            }));
        } else if off + 32 <= data.len() {
            // Full-blob parse needs the exact length; read it from the header.
            let len = u32::from_le_bytes([data[off + 16], data[off + 17], data[off + 18], data[off + 19]]) as usize;
            if let Some(blob) = data.get(off..off + 32 + len).and_then(|b| GameStateBlob::parse(b).ok()) {
                gst.push(serde_json::json!({
                    "offset": off, "frame": blob.frame_index,
                    "module_base": blob.module_base, "region_va": blob.region_va,
                    "region_len": blob.region_len(),
                }));
            }
        }
    }

    let mut modules: Vec<serde_json::Value> = dump
        .modules()
        .iter()
        .map(|m| serde_json::json!({"name": m.name, "base": m.base, "size": m.size}))
        .collect();
    modules.sort_by(|a, b| a["base"].as_u64().cmp(&b["base"].as_u64()));
    modules.dedup();

    let overview = serde_json::json!({
        "file": cli.dump.display().to_string(),
        "bytes": dump.file_bytes(),
        "ranges": dump.regions().len(),
        "modules": dump.modules().len(),
        "module_table": modules,
        "nfs4_base": dump.module_base("nfs4.exe"),
        "vulkana_base": dump.module_base("vulkana.dll"),
        "nfs4memj_blocks": memj,
        "nfs4gst1_blocks": gst,
    });
    let text = serde_json::to_string_pretty(&overview)? + "\n";
    if let Some(out) = &cli.out {
        std::fs::write(out, &text)?;
        eprintln!("dump_overview: {} -> {} ({} NFS4MEMJ, {} NFS4GST1 blocks)", cli.dump.display(), out.display(), memj.len(), gst.len());
    } else {
        print!("{text}");
    }
    Ok(())
}
