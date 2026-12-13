//! Asset inspection / extraction CLI.
//!
//! These commands are the acceptance harness for the parsers: if a file cannot
//! be walked to its exact end or a texture cannot be decoded, the tool fails.

#![allow(clippy::chunks_exact_to_as_chunks)]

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
    /// Convert a track to Wavefront OBJ + MTL + PNG textures.
    TrackObj {
        game: PathBuf,
        track: String,
        out: PathBuf,
    },
    /// Convert a car body to Wavefront OBJ + MTL + PNG texture pages.
    CarObj {
        game: PathBuf,
        car: String,
        out: PathBuf,
    },
    /// Print BNK sound-bank statistics.
    BnkInfo { file: PathBuf },
    /// Decode one BNK slot/variant to a WAV file.
    BnkWav {
        file: PathBuf,
        slot: usize,
        #[arg(long, default_value_t = 0)]
        variant: usize,
        out: PathBuf,
    },
    /// Decode an ASF (SCHl/SCDl) music stream to WAV.
    AsfWav { file: PathBuf, out: PathBuf },
    /// Print the header of a `replay.rp4` (track id, laps, racers, size).
    ReplayInfo { file: PathBuf },
    /// Walk the whole installation and verify every parser (exit 1 on failure).
    Verify { game: PathBuf },
    /// Inspect engine sound metadata (`.ltb` / `.ctb`).
    LtbInfo { file: PathBuf },
    /// Decode every BNK under a directory and report codec coverage.
    BnkStats { dir: PathBuf },
    /// Inspect a `SAVEDATA/DB/*.CDB` career database header.
    CdbInfo { file: PathBuf },
    /// Inspect `SAVEDATA/config.dat` (original player settings).
    ConfigDat { file: PathBuf },
    /// Inspect a `.MNU` menu definition.
    MnuInfo { file: PathBuf },
    /// Sample the engine curves of an LTB/CTB block.
    CurveDump {
        file: PathBuf,
        #[arg(default_value_t = 0)]
        block: usize,
    },
    /// Dump a HUD layout file (`*.POS`).
    PosDump { file: PathBuf },
    /// Disassemble a SPIR-V shader to WGSL (for driver shader comparison).
    SpvDump {
        file: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Render text with a FNTF font to PNG.
    FfnText {
        font: PathBuf,
        text: String,
        out: PathBuf,
    },
    /// Dump a localisation table (`TEXT.ENG`, ...) to text.
    TextDump {
        game: PathBuf,
        lang: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    env_logger::init();
    match Cli::parse().cmd {
        Cmd::VivList { viv, decompress } => viv_list(&viv, decompress),
        Cmd::VivExtract { viv, out } => viv_extract(&viv, &out),
        Cmd::FshPng { input, out } => fsh_png(&input, &out),
        Cmd::TrackInfo { game, track } => track_info(&game, &track),
        Cmd::CarInfo { game, car } => car_info(&game, &car),
        Cmd::TrackObj { game, track, out } => track_obj(&game, &track, &out),
        Cmd::CarObj { game, car, out } => car_obj(&game, &car, &out),
        Cmd::BnkInfo { file } => bnk_info(&file),
        Cmd::AsfWav { file, out } => asf_wav(&file, &out),
        Cmd::ReplayInfo { file } => replay_info(&file),
        Cmd::Verify { game } => verify(&game),
        Cmd::TextDump { game, lang, out } => text_dump(&game, &lang, out.as_deref()),
        Cmd::PosDump { file } => pos_dump(&file),
        Cmd::LtbInfo { file } => ltb_info(&file),
        Cmd::BnkStats { dir } => bnk_stats(&dir),
        Cmd::CdbInfo { file } => cdb_info(&file),
        Cmd::ConfigDat { file } => config_dat(&file),
        Cmd::MnuInfo { file } => mnu_info(&file),
        Cmd::CurveDump { file, block } => curve_dump(&file, block),
        Cmd::FfnText { font, text, out } => ffn_text(&font, &text, &out),
        Cmd::SpvDump { file, out } => spv_dump(&file, out.as_deref()),
        Cmd::BnkWav {
            file,
            slot,
            variant,
            out,
        } => bnk_wav(&file, slot, variant, &out),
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
    let mut chunks = [0usize; 11];
    for (i, count) in &assets.chunk_counts {
        chunks[*i as usize] = *count;
    }
    println!("  chunks:        {chunks:?}");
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

fn track_obj(game: &Path, name: &str, out: &Path) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let assets = track::load(&data, name)?;
    std::fs::create_dir_all(out.join("textures"))?;

    let mut mtl = String::new();
    let mut texture_file = std::collections::HashMap::new();
    for (i, image) in assets.fsh.images.iter().enumerate() {
        if let Some(img) = image {
            let file = format!("{:04}_{}.png", i, sanitize(&img.name));
            write_png(
                &out.join("textures").join(&file),
                img.width,
                img.height,
                &img.rgba,
            )?;
            texture_file.insert(i as u32, file.clone());
            mtl.push_str(&format!(
                "newmtl tex_{i}
Kd 1.0 1.0 1.0
map_Kd textures/{file}

"
            ));
        }
    }
    std::fs::write(out.join("track.mtl"), mtl)?;

    let mut obj = String::from(
        "# NFS4 track converted by nfs4-tools
mtllib track.mtl
",
    );
    for v in &assets.mesh.vertices {
        obj.push_str(&format!(
            "v {:.6} {:.6} {:.6}
",
            v.position[0], v.position[1], v.position[2]
        ));
    }
    for v in &assets.mesh.vertices {
        // OBJ has a bottom-left UV origin; FSH UVs are top-left.
        obj.push_str(&format!(
            "vt {:.6} {:.6}
",
            v.uv[0],
            1.0 - v.uv[1]
        ));
    }
    for v in &assets.mesh.vertices {
        obj.push_str(&format!(
            "vn {:.6} {:.6} {:.6}
",
            v.normal[0], v.normal[1], v.normal[2]
        ));
    }
    let mut written = 0usize;
    for batch in &assets.mesh.batches {
        let Some(file) = texture_file.get(&batch.texture) else {
            continue;
        };
        let _ = file;
        obj.push_str(&format!(
            "usemtl tex_{}
",
            batch.texture
        ));
        for tri in batch.indices.chunks_exact(3) {
            let (a, b, c) = (tri[0] + 1, tri[1] + 1, tri[2] + 1);
            obj.push_str(&format!(
                "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}
"
            ));
            written += 1;
        }
    }
    std::fs::write(out.join("track.obj"), obj)?;
    println!(
        "track {name}: {} verts, {written} faces, {} textures -> {}",
        assets.mesh.vertices.len(),
        texture_file.len(),
        out.display()
    );
    Ok(())
}

fn car_obj(game: &Path, name: &str, out: &Path) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let car = nfs4_assets::car::load(&data, name)?;
    std::fs::create_dir_all(out.join("textures"))?;

    let mut mtl = String::new();
    for (page, img) in &car.textures {
        let file = format!("page{page}.png");
        write_png(
            &out.join("textures").join(&file),
            img.width,
            img.height,
            &img.rgba,
        )?;
        mtl.push_str(&format!(
            "newmtl page_{page}
Kd 1.0 1.0 1.0
map_Kd textures/{file}

"
        ));
    }
    std::fs::write(out.join("car.mtl"), mtl)?;

    let mut obj = String::from(
        "# NFS4 car converted by nfs4-tools
mtllib car.mtl
",
    );
    for v in &car.fce.vertices {
        obj.push_str(&format!(
            "v {:.6} {:.6} {:.6}
",
            v[0], v[1], v[2]
        ));
    }
    let mut current_page = u32::MAX;
    for tri in &car.fce.triangles {
        if !car.textures.contains_key(&tri.texture_page) {
            continue;
        }
        if tri.texture_page != current_page {
            obj.push_str(&format!(
                "usemtl page_{}
",
                tri.texture_page
            ));
            current_page = tri.texture_page;
        }
        let mut corners = String::new();
        for (i, &vi) in tri.v.iter().enumerate() {
            // Emit per-face UVs via vertex+uv indices (v/vt pairs are unique
            // because we write one vt per face corner below).
            let uv = tri.uv[i];
            obj.push_str(&format!(
                "vt {:.6} {:.6}
",
                uv[0],
                1.0 - uv[1]
            ));
            let vt = obj
                .matches(
                    "
vt ",
                )
                .count();
            corners.push_str(&format!("{}/{} ", vi + 1, vt));
        }
        obj.push_str(&format!(
            "f {}
",
            corners.trim_end()
        ));
    }
    std::fs::write(out.join("car.obj"), obj)?;
    println!(
        "car {name}: {} verts, {} faces, {} pages -> {}",
        car.fce.vertices.len(),
        car.fce.triangles.len(),
        car.textures.len(),
        out.display()
    );
    Ok(())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn ffn_text(font: &Path, text: &str, out: &Path) -> Result<()> {
    let bytes = std::fs::read(font)?;
    let ffn = nfs4_assets::ffn::parse(&bytes)?;
    let (rgba, w, h) = ffn.render(text);
    // Composite onto a dark background so the alpha glyphs are visible in PNG.
    let mut canvas = vec![0u8; rgba.len()];
    for (dst, src) in canvas.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        let a = src[3] as u32;
        for c in 0..3 {
            dst[c] = ((src[c] as u32 * a + 24 * (255 - a)) / 255) as u8;
        }
        dst[3] = 255;
    }
    write_png(out, w, h, &canvas)?;
    println!(
        "{}: {} glyphs, atlas {}x{}, rendered {text:?} -> {} ({}x{})",
        font.display(),
        ffn.glyphs.len(),
        ffn.atlas_width,
        ffn.atlas_height,
        out.display(),
        w,
        h
    );
    Ok(())
}

fn spv_dump(path: &Path, out: Option<&Path>) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let module = naga::front::spv::parse_u8_slice(&bytes, &naga::front::spv::Options::default())?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)?;
    let text = naga::back::wgsl::write_string(
        &module,
        &info,
        naga::back::wgsl::WriterFlags::EXPLICIT_TYPES,
    )?;
    if let Some(out) = out {
        std::fs::write(out, &text)?;
        println!(
            "{} -> {} ({} bytes)",
            path.display(),
            out.display(),
            text.len()
        );
    } else {
        println!("{text}");
    }
    Ok(())
}

fn bnk_stats(dir: &Path) -> Result<()> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("bnk"))
                    .unwrap_or(false)
                {
                    out.push(p);
                }
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, &mut files);
    let mut codecs = std::collections::BTreeMap::new();
    let (mut ok, mut fail, mut samples) = (0usize, 0usize, 0u64);
    for file in &files {
        let bytes = std::fs::read(file)?;
        let bank = nfs4_assets::audio::parse_bank(&bytes)?;
        for (slot, variants) in bank.slots.iter().enumerate() {
            for variant in 0..variants.len() {
                match bank.decode(slot, variant) {
                    Ok(pcm) => {
                        ok += 1;
                        samples += pcm.len() as u64;
                        if let Some(h) = bank.slots.get(slot).and_then(|v| v.get(variant)) {
                            *codecs.entry(h.codec).or_insert(0usize) += 1;
                        }
                    }
                    Err(e) => {
                        fail += 1;
                        if fail <= 5 {
                            log::warn!("{} slot {slot} variant {variant}: {e}", file.display());
                        }
                    }
                }
            }
        }
    }
    println!("BNK files: {}", files.len());
    println!("decoded variants: {ok}, failed: {fail}");
    println!("decoded samples: {samples}");
    println!("codec coverage: {codecs:?}");
    Ok(())
}

fn cdb_info(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path)?;
    println!("{}: {} bytes", path.display(), bytes.len());
    let dwords: Vec<u32> = bytes
        .chunks_exact(4)
        .take(8)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    println!("  header dwords: {dwords:02X?}");
    Ok(())
}

fn config_dat(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let cfg = nfs4_assets::savedata::ConfigDat::parse(&bytes)?;
    println!("{}: {} bytes", path.display(), bytes.len());
    let fields = [
        ("fog", nfs4_assets::savedata::offset::FOG),
        (
            "triple_buffer",
            nfs4_assets::savedata::offset::TRIPLE_BUFFER,
        ),
        ("widescreen", nfs4_assets::savedata::offset::WIDESCREEN),
        ("lens_flare", nfs4_assets::savedata::offset::LENS_FLARE),
        ("sfx_level", nfs4_assets::savedata::offset::SFX_LEVEL),
        ("view_level", nfs4_assets::savedata::offset::VIEW_LEVEL),
        ("z_buffer", nfs4_assets::savedata::offset::Z_BUFFER),
        ("view_angle", nfs4_assets::savedata::offset::VIEW_ANGLE),
        ("proj_tex", nfs4_assets::savedata::offset::PROJ_TEX),
        ("car_detail", nfs4_assets::savedata::offset::CAR_DETAIL),
    ];
    for (name, off) in fields {
        println!("  {name:14} +0x{off:03X} = {}", cfg.get_u32(off));
    }
    Ok(())
}

fn mnu_info(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let mnu = nfs4_assets::mnu::parse(&bytes)?;
    println!("{} sections", mnu.sections.len());
    for section in &mnu.sections {
        let keys: Vec<&str> = section.fields.keys().map(String::as_str).collect();
        println!("  [{}] keys={:?}", section.name, keys);
    }
    Ok(())
}

fn curve_dump(path: &Path, block: usize) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let ltb = nfs4_assets::ltb::parse(&bytes)?;
    let (variant, gain) = ltb
        .curves(block)
        .ok_or_else(|| anyhow::anyhow!("block {block} out of range"))?;
    println!("{} block {block}", path.display());
    println!("  segment slots: {:?}", ltb.segment_slot_ids());
    for i in (0..512).step_by(32) {
        println!(
            "  [{i:3}] variant={:3} gain={:4}",
            variant[i], gain[i] as i8
        );
    }
    Ok(())
}

fn ltb_info(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path)?;
    let ltb = nfs4_assets::ltb::parse(&bytes)?;
    println!("{}", path.display());
    println!("  version: {}", ltb.version);
    println!("  flags:   0x{:04X}", ltb.flags);
    println!("  params:  {:08X?}", ltb.params);
    println!("  params16: {:?}", ltb.params_u16());
    println!("  slots:   {:?}", ltb.slot_prefix());
    println!(
        "  segments: {} -> {:?}",
        ltb.segment_count(),
        ltb.segment_slot_ids()
    );
    let (ctb, ltb_tables) = ltb.table_offsets();
    println!("  ctb tables: {:04X?}", ctb);
    println!("  ltb tables: {:04X?}", ltb_tables);
    if let Some(&off) = ctb.first() {
        let bytes = ltb.table(off, 16);
        println!("  ctb[0]:  {bytes:02X?}");
    }
    if let Some(&off) = ltb_tables.first() {
        let bytes = ltb.table(off, 16);
        println!("  ltb[0]:  {bytes:02X?}");
    }
    println!("  data:    {} bytes", ltb.data.len());
    Ok(())
}

fn pos_dump(path: &Path) -> Result<()> {
    let text = std::fs::read_to_string(path)?;
    let layout = nfs4_assets::pos::parse(&text)?;
    println!("{}: {} items", path.display(), layout.items.len());
    for item in layout.visible() {
        println!(
            "  {:<16} x={:.4} y={:.4} w={:.4} h={:.4}",
            item.name, item.x, item.y, item.width, item.height
        );
    }
    Ok(())
}

fn text_dump(game: &Path, lang: &str, out: Option<&Path>) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let path = format!("DATA/TEXT/TEXT.{}", lang.to_ascii_uppercase());
    let bytes = data.read(&path)?;
    let table = nfs4_assets::text::parse(&bytes)?;
    println!("{}: {} strings", path, table.strings.len());
    for (i, s) in table.strings.iter().take(10).enumerate() {
        println!("  [{i}] {s}");
    }
    if let Some(out) = out {
        let mut text = String::new();
        for (i, s) in table.strings.iter().enumerate() {
            text.push_str(&format!(
                "{i}	{s}
"
            ));
        }
        std::fs::write(out, text)?;
        println!("wrote {}", out.display());
    }
    Ok(())
}

fn read_parse<T>(
    path: &Path,
    f: impl Fn(&[u8]) -> std::result::Result<T, nfs4_assets::AssetError>,
) -> Result<T> {
    let bytes = std::fs::read(path)?;
    Ok(f(&bytes)?)
}

fn replay_info(file: &Path) -> Result<()> {
    let data = std::fs::read(file)?;
    if data.len() < 6320 {
        anyhow::bail!("replay too short: {} bytes", data.len());
    }
    let u32_at = |off: usize| -> u32 {
        u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    println!("file: {}", file.display());
    println!("size: {}", data.len());
    println!("config header: {} (expect 6308)", u32_at(0));
    println!("race type: {} (0..4)", u32_at(4080));
    println!("track id: {} (<=18)", u32_at(4320));
    println!("laps: {}", u32_at(4328));
    println!("player index: {}", u32_at(4384));
    let head = 6308usize;
    let a = u32_at(head);
    let b = u32_at(head + 4);
    println!("payload head: {} {} (frames={})", a, b, b);
    let frames = data.len().saturating_sub(head + 8);
    if b > 0 {
        println!(
            "bytes after header: {} ({:.3} per frame; 11 B/frame => {} bytes)",
            frames,
            frames as f64 / b as f64,
            b as usize * 11
        );
    }
    for i in 0..8 {
        let off = 4464 + 112 * i;
        if off + 8 > data.len() {
            break;
        }
        println!(
            "racer {}: id={} namePtr={} time={}",
            i,
            u32_at(off),
            u32_at(off + 4),
            u32_at(off + 8)
        );
    }
    Ok(())
}

fn verify(game: &Path) -> Result<()> {
    let data = GameData::auto_detect(game).context("not an NFS4 installation (no DATA/)")?;
    let mut files = Vec::new();
    walk(&data.root().join("DATA"), &mut files);
    files.sort();
    println!(
        "{} files under {}",
        files.len(),
        data.root().join("DATA").display()
    );

    let mut stats = std::collections::BTreeMap::<&str, usize>::new();
    let mut errors = Vec::new();

    let mut viv_count = 0;
    for path in &files {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        if ext == "pos" {
            match std::fs::read_to_string(path)
                .ok()
                .map(|t| nfs4_assets::pos::parse(&t))
            {
                Some(Ok(layout)) => *stats.entry("pos-items").or_default() += layout.items.len(),
                Some(Err(err)) => errors.push(format!("{name}: {err}")),
                None => errors.push(format!("{name}: unreadable")),
            }
            continue;
        }
        if name.to_ascii_uppercase().starts_with("TEXT.") {
            match read_parse(path, nfs4_assets::text::parse) {
                Ok(t) => *stats.entry("text-strings").or_default() += t.strings.len(),
                Err(err) => errors.push(format!("{name}: {err}")),
            }
            continue;
        }
        match ext.as_str() {
            "viv" => match std::fs::read(path).ok().map(VivArchive::parse) {
                Some(Ok(viv)) => {
                    viv_count += 1;
                    *stats.entry("viv").or_default() += viv.len();
                    for e in viv.entries() {
                        if is_qfs(viv.entry_bytes(e)) {
                            match decompress_qfs(viv.entry_bytes(e)) {
                                Ok(d) => {
                                    *stats.entry("qfs-member").or_default() += 1;
                                    if d.starts_with(b"SHPI") {
                                        match fsh::parse(&d) {
                                            Ok(f) => {
                                                *stats.entry("fsh").or_default() += f.len();
                                            }
                                            Err(err) => {
                                                errors.push(format!("{name}:{}: {err}", e.name))
                                            }
                                        }
                                    }
                                }
                                Err(err) => errors.push(format!("{name}:{}: {err}", e.name)),
                            }
                        }
                    }
                }
                Some(Err(err)) => errors.push(format!("{name}: {err}")),
                None => errors.push(format!("{name}: unreadable")),
            },
            "qfs" => {
                let bytes = std::fs::read(path)?;
                if is_qfs(&bytes) {
                    match decompress_qfs(&bytes) {
                        Ok(d) => {
                            *stats.entry("qfs").or_default() += 1;
                            if d.starts_with(b"SHPI") {
                                match fsh::parse(&d) {
                                    Ok(f) => *stats.entry("fsh").or_default() += f.len(),
                                    Err(err) => errors.push(format!("{name}: {err}")),
                                }
                            }
                        }
                        Err(err) => errors.push(format!("{name}: {err}")),
                    }
                }
            }
            "ffn" => match read_parse(path, nfs4_assets::ffn::parse) {
                Ok(f) => *stats.entry("ffn-glyphs").or_default() += f.glyphs.len(),
                Err(err) => errors.push(format!("{name}: {err}")),
            },
            "fsh" => match read_parse(path, fsh::parse) {
                Ok(f) => *stats.entry("fsh").or_default() += f.len(),
                Err(err) => errors.push(format!("{name}: {err}")),
            },
            "frd" => match read_parse(path, nfs4_assets::frd::parse) {
                Ok(t) => {
                    *stats.entry("frd").or_default() += t.blocks.len();
                    *stats.entry("frd-poly").or_default() +=
                        t.blocks.iter().map(|b| b.polygons.len()).sum::<usize>();
                }
                Err(err) => errors.push(format!("{name}: {err}")),
            },
            "bnk" => match read_parse(path, nfs4_assets::audio::parse_bank) {
                Ok(b) => *stats.entry("bnk-slots").or_default() += b.variants(),
                Err(err) => errors.push(format!("{name}: {err}")),
            },
            "asf" => match read_parse(path, nfs4_assets::audio::parse_asf) {
                Ok(a) => *stats.entry("asf-sections").or_default() += a.sections.len(),
                Err(err) => errors.push(format!("{name}: {err}")),
            },
            _ => {}
        }
    }

    // High-level loaders: every track and car.
    let mut tracks = 0;
    let mut cars = 0;
    if let Ok(entries) = std::fs::read_dir(data.root().join("DATA/TRACKS")) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !entry.path().join("TR.FRD").exists() {
                continue;
            }
            match track::load(&data, &name) {
                Ok(t) => {
                    tracks += 1;
                    let _ = t.mesh.triangle_count();
                }
                Err(err) => errors.push(format!("track {name}: {err}")),
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(data.root().join("DATA/CARS")) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !entry.path().join("CAR.VIV").exists() {
                continue;
            }
            match nfs4_assets::car::load(&data, &name) {
                Ok(c) => {
                    cars += 1;
                    let _ = c.triangle_count();
                }
                Err(err) => errors.push(format!("car {name}: {err}")),
            }
        }
    }

    println!("VIV archives: {viv_count}");
    println!("tracks:       {tracks}");
    println!("cars:         {cars}");
    for (k, v) in &stats {
        println!("  {k:<14} {v}");
    }
    if errors.is_empty() {
        println!("OK: all parsers accepted the shipment");
        Ok(())
    } else {
        for e in errors.iter().take(40) {
            eprintln!("FAIL {e}");
        }
        bail!(
            "{} checks failed ({} shown)",
            errors.len(),
            errors.len().min(40)
        );
    }
}

fn asf_wav(path: &Path, out: &Path) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let stream = nfs4_assets::audio::parse_asf(&bytes)?;
    let (samples, channels, rate) = stream.decode()?;
    let wav = nfs4_assets::audio::wav_bytes(&samples, channels, rate);
    std::fs::write(out, &wav)?;
    println!(
        "{}: {} sections, {} ch {} Hz, {} frames -> {}",
        path.display(),
        stream.sections.len(),
        channels,
        rate,
        samples.len() / channels.max(1) as usize,
        out.display()
    );
    Ok(())
}

fn bnk_info(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let bank = nfs4_assets::audio::parse_bank(&bytes)?;
    let mut codecs = std::collections::BTreeMap::new();
    for slot in &bank.slots {
        for h in slot {
            *codecs.entry(h.codec).or_insert(0usize) += 1;
        }
    }
    println!("{}", path.display());
    println!("  version:  {}", bank.version);
    println!(
        "  slots:    {} ({} filled)",
        bank.slots.len(),
        bank.filled_slots()
    );
    println!("  variants: {}", bank.variants());
    println!("  codecs:   {codecs:?}");
    for (i, slot) in bank.slots.iter().enumerate().take(6) {
        if let Some(h) = slot.first() {
            println!(
                "    slot {i}: codec {} {} Hz {} ch {} frames @0x{:X}",
                h.codec, h.sample_rate, h.channels, h.frames, h.data_offset
            );
        }
    }
    Ok(())
}

fn bnk_wav(path: &Path, slot: usize, variant: usize, out: &Path) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let bank = nfs4_assets::audio::parse_bank(&bytes)?;
    let h = bank
        .slots
        .get(slot)
        .and_then(|s| s.get(variant))
        .context("no such slot/variant")?
        .clone();
    let samples = bank.decode(slot, variant)?;
    let wav =
        nfs4_assets::audio::wav_bytes(&samples, h.channels.max(1) as u16, h.sample_rate.max(1));
    std::fs::write(out, &wav)?;
    println!(
        "slot {slot}/{variant}: codec {} {} Hz {} ch {} frames -> {} ({} bytes)",
        h.codec,
        h.sample_rate,
        h.channels,
        samples.len() / h.channels.max(1) as usize,
        out.display(),
        wav.len()
    );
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
