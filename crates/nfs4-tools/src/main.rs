//! Asset inspection / extraction CLI.
//!
//! These commands are the acceptance harness for the parsers: if a file cannot
//! be walked to its exact end or a texture cannot be decoded, the tool fails.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use nfs4_assets::{fsh, is_qfs, track};
use nfs4_vfs::{decompress_qfs, GameData, VivArchive};

#[derive(Parser)]
#[command(name = "nfs4-tools", about = "NFS4 asset inspection tools")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the members of a BIGF/VIV archive.
    VivList {
        viv: PathBuf,
        #[arg(long, default_value_t = false)]
        decompress: bool,
    },
    /// Extract every member of a VIV into a directory (QFS is decompressed).
    VivExtract { viv: PathBuf, out: PathBuf },
    /// Decode an FSH archive (or a QFS containing one) to PNG files.
    FshPng { input: PathBuf, out: PathBuf },
    /// Print track statistics (blocks, triangles, textures).
    TrackInfo { game: PathBuf, track: String },
    /// Print car mesh / texture statistics.
    CarInfo { game: PathBuf, car: String },
}

fn main() -> Result<()> {
    env_logger::init();
    match Cli::parse().cmd {
        Cmd::VivList { viv, decompress } => viv_list(&viv, decompress),
        Cmd::VivExtract { viv, out } => viv_extract(&viv, &out),
        Cmd::FshPng { input, out } => fsh_png(&input, &out),
        Cmd::TrackInfo { game, track } => track_info(&game, &track),
        Cmd::CarInfo { game, car } => car_info(&game, &car),
    }
}

fn viv_list(path: &Path, decompress: bool) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let viv = VivArchive::parse(bytes)?;
    println!("{}: {} members", path.display(), viv.len());
    for e in viv.entries() {
        let raw = viv.entry_bytes(e);
        let kind = if is_qfs(raw) { "qfs" } else { "raw" };
        println!("  {:>10} {:>9} {:<8} {}", e.offset, e.size, kind, e.name);
        if decompress && kind == "qfs" {
            match decompress_qfs(raw) {
                Ok(d) => println!("      -> {} bytes", d.len()),
                Err(err) => println!("      !! {err}"),
            }
        }
    }
    Ok(())
}

fn viv_extract(path: &Path, out: &Path) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let viv = VivArchive::parse(bytes)?;
    let mut n = 0usize;
    for e in viv.entries() {
        let rel = e.name.replace('\\', "/");
        let dest = out.join(&rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = viv.read_member(&e.name)?;
        std::fs::write(&dest, &data).with_context(|| format!("write {}", dest.display()))?;
        n += 1;
    }
    println!("extracted {n} members to {}", out.display());
    Ok(())
}

fn fsh_png(input: &Path, out: &Path) -> Result<()> {
    let raw = std::fs::read(input).with_context(|| format!("read {}", input.display()))?;
    let bytes = if is_qfs(&raw) {
        decompress_qfs(&raw)?
    } else {
        raw
    };
    let archive = fsh::parse(&bytes)?;
    std::fs::create_dir_all(out)?;
    let mut decoded = 0usize;
    for image in archive.images.iter().flatten() {
        let file = out.join(format!("{:04}_{}.png", image.index, sanitize(&image.name)));
        write_png(&file, image.width, image.height, &image.rgba)?;
        decoded += 1;
    }
    println!(
        "{}: {} entries, {} bitmaps written to {}",
        input.display(),
        archive.len(),
        decoded,
        out.display()
    );
    Ok(())
}

fn track_info(game: &Path, name: &str) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let assets = track::load(&data, name)?;
    let tris = assets.mesh.triangle_count();
    println!("track {name}");
    println!("  blocks:        {}", assets.blocks);
    println!("  props:         {}", assets.objects);
    println!("  vroad samples: {}", assets.vroad.len());
    println!(
        "  textures:      {} ({} decoded)",
        assets.fsh.len(),
        assets.fsh.decoded_count()
    );
    println!("  vertices:      {}", assets.mesh.vertices.len());
    println!("  triangles:     {tris}");
    println!("  batches:       {}", assets.mesh.batches.len());
    if let Some(v) = assets.vroad.first() {
        println!(
            "  start:         ref=({:.1},{:.1},{:.1}) walls={:.1}/{:.1}",
            v.ref_pt[0], v.ref_pt[1], v.ref_pt[2], v.left_wall, v.right_wall
        );
    }
    for b in assets.mesh.batches.iter().take(16) {
        println!("    tex {:>3}: {} tris", b.texture, b.indices.len() / 3);
    }
    if assets.mesh.batches.len() > 16 {
        println!("    ... {} more batches", assets.mesh.batches.len() - 16);
    }
    if tris == 0 {
        bail!("track parsed but produced no triangles");
    }
    Ok(())
}

fn car_info(game: &Path, name: &str) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let car = nfs4_assets::car::load(&data, name)?;
    println!("car {name}");
    println!("  triangles:     {}", car.fce.triangles.len());
    println!("  vertices:      {}", car.fce.vertices.len());
    println!("  parts:         {}", car.fce.parts.len());
    println!("  dummies:       {}", car.fce.dummies.len());
    println!(
        "  texture pages: {:?}",
        car.textures.keys().collect::<Vec<_>>()
    );
    for (page, tex) in &car.textures {
        println!("    page {page}: {}x{}", tex.width, tex.height);
    }
    for part in car.fce.parts.iter().take(8) {
        println!(
            "    part {:<12} verts {:>4} tris {:>4}",
            part.name, part.vertex_count, part.triangle_count
        );
    }
    if let Some(carp) = &car.carp {
        for id in [0u32, 2, 14] {
            if let Some(v) = nfs4_assets::car::carp_value(carp, id) {
                println!("  carp[{id}]:      {v}");
            }
        }
    }
    if car.fce.triangles.is_empty() {
        bail!("car parsed but has no triangles");
    }
    Ok(())
}

fn write_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Result<()> {
    let file = std::fs::File::create(path)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    Ok(())
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
