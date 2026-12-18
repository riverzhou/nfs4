//! High-level track loading: `TR0.QFS` (textures) + `TR.FRD` (geometry).
//!
//! Produces a render-ready mesh grouped by track texture index. NFS4 stores no
//! texture coordinates; the original engine projects them procedurally, so we
//! do the same (dominant-axis planar projection, `UV_WORLD_SCALE` world units
//! per texture repeat).

use std::collections::BTreeMap;

use nfs4_vfs::{decompress_qfs, is_qfs, GameData};

use crate::frd::{self, Polygon, VRoad};
use crate::fsh::{self, FshArchive};
use crate::ini::Ini;
use crate::AssetError;

/// World units per texture repeat for the procedural UVs.
pub const UV_WORLD_SCALE: f32 = 2.5;

/// One VRoad sample: ref point, right, forward, left wall, right wall.
pub type RoadSample = ([f32; 3], [f32; 3], [f32; 3], f32, f32);

/// Camera-facing billboard quad info (foliage/props).
#[derive(Debug, Clone, Copy)]
pub struct BillboardVertex {
    pub center: [f32; 3],
    pub half_w: f32,
    pub half_h: f32,
    pub corner: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct TrackVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
    pub decal: bool,
    /// Distant backdrop geometry (the HZ horizon sheets): drawn without scene
    /// lighting so it blends into the sky the way the references show.
    pub unlit: bool,
    pub billboard: Option<BillboardVertex>,
}

#[derive(Debug, Clone, Default)]
pub struct TrackBatch {
    pub texture: u32,
    pub indices: Vec<u32>,
    /// Foliage/prop batch: alpha-test cutout.
    pub alpha_test: bool,
    /// World-space centre of the geometry in this batch (for distance culling).
    pub center: [f32; 3],
    /// 0 = always, 1 = low-detail LOD (chunk 2), 2 = high-detail (chunk 4).
    pub lod: u8,
    /// Road-marking decal (ZR02..ZR40): render with a depth bias so it wins
    /// against the asphalt polygon it shares.
    pub decal: bool,
    /// Chunk-6 ground-detail overlay (alpha-blended HZ colour patch).
    pub overlay: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TrackMesh {
    pub vertices: Vec<TrackVertex>,
    pub batches: Vec<TrackBatch>,
}

impl TrackMesh {
    pub fn triangle_count(&self) -> usize {
        self.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}

/// Environment description imported from `TR.INI`/`TRN.INI` and cached as YAML.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TrackEnv {
    pub sky_top: [u8; 3],
    pub sky_bottom: [u8; 3],
    pub fog_color: [u8; 3],
    /// 0..100 as stored in the file.
    pub fog_density: f32,
    /// `[fog] fogHorizon` (0..1) and `[STRIP12] hrzfRadius`: the retail fog
    /// distance is `(1 - fog_horizon) * hrzf_radius * 0.01` and the density
    /// divisor is `that * 5 * (100 - fog_density)`, i.e. a coefficient of
    /// `1 / divisor` (see sub_4CD4A0 / sub_4BFBB0 in re/decompiled).
    pub fog_horizon: f32,
    pub hrzf_radius: f32,

    pub horizon_offset: f32,
    pub sun_color: [u8; 3],
    /// `[light] AmbientRed/Green/Blue` (0..255 each).
    pub ambient: [u8; 3],
    /// `[light] lightTheta` / `lightRho`: spherical sun direction.
    /// `[sun] angleTheta/angleRho`: where the sun glow sprite is placed. The
    /// directional light is separate (`light_theta/light_rho`).
    pub sun_theta: f32,
    pub sun_rho: f32,
    pub light_theta: f32,
    pub light_rho: f32,
    /// `[light] carshadow`: RGBA bytes used for the contact shadow.
    pub car_shadow: [u8; 4],
    /// `[strip] hrzAngle`, radians.
    pub sun_angle: f32,
    /// `[clouds] cloudBright`, 0..255.
    pub cloud_bright: u8,
    pub wind_speed: f32,
    /// `[fog region N]` sections: slice-ranged haze with its own start/centre/end
    /// colour and density (TR.INI, loaded by `sub_4C70A0`).
    pub fog_regions: Vec<FogRegion>,
}

/// One `[fog region N]` block from TR.INI.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FogRegion {
    pub start_slice: f32,
    pub start_color: [u8; 3],
    pub start_density: f32,
    pub center_slice: f32,
    pub center_color: [u8; 3],
    pub center_density: f32,
    pub end_slice: f32,
    pub end_color: [u8; 3],
    pub end_density: f32,
}

impl Default for TrackEnv {
    fn default() -> Self {
        Self {
            sky_top: [64, 30, 130],
            sky_bottom: [30, 30, 60],
            fog_color: [30, 30, 60],
            fog_density: 50.0,
            fog_horizon: 0.75,
            hrzf_radius: 1200.0,
            horizon_offset: 0.0,
            sun_color: [238, 182, 81],
            ambient: [100, 100, 100],
            sun_theta: 0.50,
            sun_rho: 0.22,
            light_theta: 0.77,
            light_rho: 0.15,
            car_shadow: [111, 255, 255, 255],
            sun_angle: 0.0,
            cloud_bright: 200,
            wind_speed: 10.0,
            fog_regions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrackAssets {
    pub fsh: FshArchive,
    pub mesh: TrackMesh,
    pub vroad: Vec<VRoad>,
    pub blocks: usize,
    pub objects: usize,
    pub env: TrackEnv,
    /// `SKY.QFS` cloud/haze sprites (ARGB8888), when the track ships one.
    pub sky: Option<FshArchive>,
    /// Polygon count per chunk index (11 groups).
    pub chunk_counts: [(u8, usize); 11],
    /// FSH texture names, indexed like `Polygon::texture_index`.
    pub texture_names: Vec<String>,
}

/// Load track `name` (e.g. `UK`) from `DATA/TRACKS/<name>/`.
pub fn load(game: &GameData, name: &str) -> Result<TrackAssets, AssetError> {
    let dir = format!("DATA/TRACKS/{name}");
    let qfs_raw = game.read(&format!("{dir}/TR0.QFS"))?;
    let fsh_bytes = if is_qfs(&qfs_raw) {
        decompress_qfs(&qfs_raw)?
    } else {
        qfs_raw
    };
    let fsh = fsh::parse(&fsh_bytes)?;
    log::info!(
        "track {name}: {} textures ({} decoded)",
        fsh.len(),
        fsh.decoded_count()
    );
    if std::env::var("NFS4_DUMP_TEX_NAMES").is_ok() {
        let mut names: Vec<&str> = fsh.names.iter().map(String::as_str).collect();
        names.sort_unstable();
        log::info!("track {name} texture names: {}", names.join(" "));
    }

    let env = load_env(game, &dir, name);
    log::info!(
        "track {name}: sky {:?}..{:?}, fog {:?} density {}",
        env.sky_top,
        env.sky_bottom,
        env.fog_color,
        env.fog_density
    );

    let sky = game.read(&format!("{dir}/SKY.QFS")).ok().and_then(|raw| {
        let bytes = if is_qfs(&raw) {
            decompress_qfs(&raw).ok()?
        } else {
            raw
        };
        match fsh::parse(&bytes) {
            Ok(f) => {
                log::info!("track {name}: sky archive has {} textures", f.len());
                Some(f)
            }
            Err(e) => {
                log::warn!("track {name}: SKY.QFS parse failed: {e}");
                None
            }
        }
    });

    // Retail ships TR.FRD (day) and TRN.FRD (night); allow an override for
    // comparing the two geometry sets.
    let frd_name = std::env::var("NFS4_TRACK_FRD").unwrap_or_else(|_| "TR.FRD".into());
    let frd_bytes = game.read(&format!("{dir}/{frd_name}"))?;
    let track = frd::parse(&frd_bytes)?;
    log::info!(
        "track {name}: {} blocks, {} vroad samples, {} global objects",
        track.blocks.len(),
        track.vroad.len(),
        track.global_objects.len()
    );

    let texture_names: Vec<String> = fsh
        .images
        .iter()
        .map(|i| i.as_ref().map(|im| im.name.clone()).unwrap_or_default())
        .collect();
    let mut arc = Vec::with_capacity(track.vroad.len());
    let mut total = 0.0f32;
    for (i, v) in track.vroad.iter().enumerate() {
        if i > 0 {
            let p = track.vroad[i - 1].ref_pt;
            total += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        arc.push(total);
    }
    let mut arc = Vec::with_capacity(track.vroad.len());
    let mut total = 0.0f32;
    for (i, v) in track.vroad.iter().enumerate() {
        if i > 0 {
            let p = track.vroad[i - 1].ref_pt;
            total += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        arc.push(total);
    }
    let road: Vec<RoadSample> = track
        .vroad
        .iter()
        .map(|v| {
            (
                v.ref_pt,
                v.right,
                v.forward,
                v.left_wall.max(1.0),
                v.right_wall.max(1.0),
            )
        })
        .collect();
    let mut mesh = TrackMesh::default();
    let mut batches: Vec<TrackBatch> = Vec::new();
    let mut objects = 0usize;
    let mut chunk_counts = [0usize; 11];

    // Default: skip chunk 2 (overlapping low-detail surface layer that
    // z-fights with chunk 4, producing brown/grey road patches) and chunk 6
    // (horizon strip, handled by the sky). NFS4_TRACK_CHUNKS overrides this.
    let chunk_filter: Option<Vec<u8>> = std::env::var("NFS4_TRACK_CHUNKS")
        .ok()
        .map(|v| v.split(',').filter_map(|p| p.trim().parse().ok()).collect())
        // Restore the documented default (00a792d): skip chunk 2 (overlapping
        // low-detail surface) and chunk 6 (horizon strip, handled by the sky).
        .or_else(|| Some((0u8..11).filter(|c| *c != 2 && *c != 6).collect()));
    for block in &track.blocks {
        let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for poly in &block.polygons {
            chunk_counts[poly.chunk as usize] += 1;
            if let Some(filter) = &chunk_filter {
                if !filter.contains(&poly.chunk) {
                    continue;
                }
            }
            emit_polygon(
                &mut mesh,
                &mut buckets,
                poly,
                poly.chunk,
                &block.vertices,
                &block.shading,
                [0.0; 3],
                &texture_names,
                &road,
                &arc,
            );
        }
        for obj in &block.objects {
            if std::env::var("NFS4_OBJ_KINDS").is_ok() && obj.kind == 1 {
                let tex: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get((p.texture / 8) as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                log::info!(
                    "KIND1 pos {:?} polys {} tex {:?}",
                    obj.position,
                    obj.polygons.len(),
                    &tex[..tex.len().min(6)]
                );
            }
            // Static props only for now; animated/special carry extra prefixes
            // and are still parsed so the block walk stays in sync.
            if obj.kind == 2 || obj.kind == 3 || obj.kind == 4 || obj.kind == 6 {
                objects += 1;
                if std::env::var("NFS4_OBJ_TEX").is_ok() {
                    let mut set: Vec<&str> = obj
                        .polygons
                        .iter()
                        .map(|p| {
                            texture_names
                                .get((p.texture / 8) as usize)
                                .map(String::as_str)
                                .unwrap_or("?")
                        })
                        .collect();
                    set.sort_unstable();
                    set.dedup();
                    log::info!(
                        "obj kind {} pos {:?} polys {} tex {:?}",
                        obj.kind,
                        obj.position,
                        obj.polygons.len(),
                        set
                    );
                }
                for poly in &obj.polygons {
                    emit_polygon(
                        &mut mesh,
                        &mut buckets,
                        poly,
                        8 + obj.kind as u8,
                        &obj.vertices,
                        &obj.shading,
                        obj.position,
                        &texture_names,
                        &road,
                        &arc,
                    );
                }
            }
        }
        let mut center = [0.0f32; 3];
        if !block.vertices.is_empty() {
            for v in &block.vertices {
                center[0] += v[0];
                center[1] += v[1];
                center[2] += v[2];
            }
            let n = block.vertices.len() as f32;
            center = [center[0] / n, center[1] / n, center[2] / n];
        }
        flush_batches(&mut batches, buckets, &texture_names, center);
    }
    {
        let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        // Global props: flush per object so each batch carries its own centre.
        // A single merged batch would average to the origin and then be culled
        // as "far away", which is why roadside trees/bushes never appeared.
        for obj in &track.global_objects {
            if std::env::var("NFS4_OBJ_KINDS").is_ok() && obj.kind == 1 {
                let tex: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get((p.texture / 8) as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                let real: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get(p.texture_index() as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                log::info!(
                    "KIND1 pos {:?} polys {} tex/8 {:?} real {:?} lane {}",
                    obj.position,
                    obj.polygons.len(),
                    &tex[..tex.len().min(4)],
                    &real[..real.len().min(4)],
                    obj.polygons.first().map(|p| p.is_lane()).unwrap_or(false)
                );
            }
            // Kind 1 carries the distant horizon sheets (HZ09): enabling it adds
            // the far mountain the references show, but its shading does not match
            // yet and it costs 0.30 on uk_road, so it stays off
            // (NFS4_HORIZON_OBJ=1 to experiment).
            if (obj.kind == 1 && std::env::var("NFS4_HORIZON_OBJ").is_ok())
                || obj.kind == 2
                || obj.kind == 3
                || obj.kind == 4
                || obj.kind == 6
            {
                objects += 1;
                let mut obj_buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
                for poly in &obj.polygons {
                    emit_polygon(
                        &mut mesh,
                        &mut obj_buckets,
                        poly,
                        8 + obj.kind as u8,
                        &obj.vertices,
                        &obj.shading,
                        obj.position,
                        &texture_names,
                        &road,
                        &arc,
                    );
                }
                flush_batches(&mut batches, obj_buckets, &texture_names, obj.position);
            }
        }
        let _ = &mut buckets;
    }

    // Merge per-block batches into ~250 m cells so the draw count stays well
    // below the THRASH uniform ring (4096 draws/frame) while still allowing
    // distance culling per cell.
    {
        use std::collections::HashMap;
        let mut merged: HashMap<(u32, i32, i32, i32), TrackBatch> = HashMap::new();
        for b in batches {
            let keep_separate = texture_names
                .get(b.texture as usize)
                .map(|n| n.starts_with("TRB") || n.starts_with("TRF"))
                .unwrap_or(false);
            if keep_separate {
                merged.insert(
                    (
                        b.texture * 8 + b.lod as u32 * 2 + b.overlay as u32,
                        i32::MIN,
                        b.center[0] as i32,
                        b.center[2] as i32,
                    ),
                    b,
                );
                continue;
            }
            let cell = |v: f32| (v / 250.0).floor() as i32;
            let key = (
                b.texture,
                cell(b.center[0]),
                cell(b.center[1]),
                cell(b.center[2]),
            );
            merged
                .entry(key)
                .and_modify(|m| m.indices.extend_from_slice(&b.indices))
                .or_insert(b);
        }
        batches = merged.into_values().collect();
        batches.sort_by_key(|b| (b.texture, b.center[0] as i32, b.center[2] as i32));
    }
    mesh.batches = batches;
    smooth_terrain_normals(&mut mesh);
    log::info!(
        "track {name}: {} vertices, {} triangles, {} texture batches, {objects} props",
        mesh.vertices.len(),
        mesh.triangle_count(),
        mesh.batches.len()
    );

    Ok(TrackAssets {
        fsh,
        mesh,
        vroad: track.vroad,
        blocks: track.blocks.len(),
        objects,
        env,
        sky,
        chunk_counts: std::array::from_fn(|i| (i as u8, chunk_counts[i])),
        texture_names: texture_names.clone(),
    })
}

/// Cache directory for imported (game-data -> YAML) files.
pub fn cache_dir() -> std::path::PathBuf {
    std::env::var("NFS4_CACHE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("cache"))
}

/// Read the track environment from the YAML cache; on first use import the
/// original `TR.INI` once and write `cache/env/<TRACK>.yaml`. After that the
/// runtime no longer parses INI for environment data.
fn load_env(game: &GameData, dir: &str, name: &str) -> TrackEnv {
    // The retail build ships day / night / night-wet variants of TR.INI
    // (Tr.ini, TrN.ini, TrNW.ini); `NFS4_ENV_VARIANT=TRN|TRNW` selects one.
    let variant = std::env::var("NFS4_ENV_VARIANT")
        .ok()
        .map(|v| v.to_ascii_uppercase())
        .filter(|v| !v.is_empty());
    let ini_name = variant.clone().unwrap_or_else(|| "TR".to_string());
    let cache_name = match &variant {
        Some(v) => format!("{}_{}", name.to_ascii_uppercase(), v),
        None => name.to_ascii_uppercase(),
    };
    let path = cache_dir().join("env").join(format!("{cache_name}.yaml"));
    if let Ok(text) = std::fs::read_to_string(&path) {
        match serde_yaml::from_str::<TrackEnv>(&text) {
            Ok(mut env) => {
                // Older caches predate the slice fog regions; refresh them once
                // from TR.INI so the renderer sees the full environment.
                if env.fog_regions.is_empty() {
                    if let Ok(b) = game.read(&format!("{dir}/{ini_name}.INI")) {
                        let fresh = parse_env(&String::from_utf8_lossy(&b));
                        if !fresh.fog_regions.is_empty() {
                            env.fog_regions = fresh.fog_regions;
                            if let Ok(text) = serde_yaml::to_string(&env) {
                                let _ = std::fs::write(&path, text);
                            }
                            log::info!(
                                "track {name}: cached env refreshed with {} fog regions",
                                env.fog_regions.len()
                            );
                        }
                    }
                }
                log::info!("track {name}: environment from {}", path.display());
                return env;
            }
            Err(e) => log::warn!("track {name}: bad {}: {e}", path.display()),
        }
    }
    let env = game
        .read(&format!("{dir}/{ini_name}.INI"))
        .ok()
        .map(|b| parse_env(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_yaml::to_string(&env) {
        Ok(text) => match std::fs::write(&path, text) {
            Ok(()) => log::info!(
                "track {name}: imported {ini_name}.INI -> {} (INI is now import-only)",
                path.display()
            ),
            Err(e) => log::warn!("track {name}: cannot write {}: {e}", path.display()),
        },
        Err(e) => log::warn!("track {name}: cannot serialise env: {e}"),
    }
    env
}

impl TrackEnv {
    /// Exponential fog coefficient the retail renderer ends up with.
    ///
    /// `sub_4CD4A0` computes `end = (int)((1 - fogHorizon) * hrzfRadius * 0.01)`
    /// and `sub_4BFBB0` sets `FOG_DENSITY` to `end * 5 * clamp(100 - fogDensity,
    /// 1, 100)`; THRASH reads an integer there as a divisor, so the coefficient is
    /// one over that product. HILLS (30%, 0.75, 1200) gives 1/1050.
    pub fn fog_coefficient(&self) -> f32 {
        let end = ((1.0 - self.fog_horizon) * self.hrzf_radius * 0.01).max(1.0);
        let inv = (100.0 - self.fog_density).clamp(1.0, 100.0);
        let divisor = (end * 5.0 * inv).max(1.0);
        1.0 / divisor
    }
}

/// Parse a track `TR.INI` environment block (exposed for tests/tools).
pub fn parse_env(text: &str) -> TrackEnv {
    let ini = Ini::parse(text);
    let mut env = TrackEnv::default();
    env.sky_top = ini.rgb("strip", "hrzSkyTopColor", env.sky_top);
    env.sky_bottom = ini.rgb("strip", "hrzEarthBotColor", env.sky_bottom);
    env.fog_color = ini.rgb("fog", "fogColor", env.fog_color);
    env.fog_density = ini.f32("fog", "fogDensity", env.fog_density);
    env.fog_horizon = ini.f32("fog", "fogHorizon", env.fog_horizon);
    env.hrzf_radius = ini.f32("strip12", "hrzfRadius", env.hrzf_radius);
    env.horizon_offset = ini.f32("strip", "hrzBottomYOff", 0.0);
    env.sun_color = ini.rgb("strip", "hrzSunColor", env.sun_color);
    env.sun_angle = ini.f32("strip", "hrzAngle", env.sun_angle);
    env.cloud_bright = ini
        .i32("clouds", "cloudBright", env.cloud_bright as i32)
        .clamp(0, 255) as u8;
    env.wind_speed = ini.f32("clouds", "windSpeed", env.wind_speed);
    env.ambient = [
        ini.i32("light", "AmbientRed", env.ambient[0] as i32)
            .clamp(0, 255) as u8,
        ini.i32("light", "AmbientGreen", env.ambient[1] as i32)
            .clamp(0, 255) as u8,
        ini.i32("light", "AmbientBlue", env.ambient[2] as i32)
            .clamp(0, 255) as u8,
    ];
    env.sun_theta = ini.f32("sun", "angleTheta", env.sun_theta);
    env.sun_rho = ini.f32("sun", "angleRho", env.sun_rho);
    env.light_theta = ini.f32("light", "lightTheta", env.light_theta);
    env.light_rho = ini.f32("light", "lightRho", env.light_rho);
    if let Some(rgba) = ini.rgba("light", "carshadow") {
        env.car_shadow = rgba;
    }
    // Slice-ranged fog regions (`fogNumRegions` blocks).
    let n = ini.i32("fog", "fogNumRegions", 0).clamp(0, 32) as usize;
    for i in 0..n {
        let sec = format!("fog region {i}");
        let mut r = FogRegion {
            start_slice: ini.f32(&sec, "startSlice", 0.0),
            start_color: ini.rgb(&sec, "s_color", env.fog_color),
            start_density: ini.f32(&sec, "s_density", env.fog_density),
            center_slice: ini.f32(&sec, "centerSlice", 0.0),
            center_color: ini.rgb(&sec, "c_color", env.fog_color),
            center_density: ini.f32(&sec, "c_density", env.fog_density),
            end_slice: ini.f32(&sec, "endSlice", 0.0),
            end_color: ini.rgb(&sec, "e_color", env.fog_color),
            end_density: ini.f32(&sec, "e_density", env.fog_density),
        };
        if r.end_slice > r.start_slice {
            r.center_slice = r.center_slice.clamp(r.start_slice, r.end_slice);
            env.fog_regions.push(r);
        }
    }
    env
}

fn flush_batches(
    out: &mut Vec<TrackBatch>,
    buckets: BTreeMap<u32, Vec<u32>>,
    texture_names: &[String],
    center: [f32; 3],
) {
    for (key, indices) in buckets {
        let texture = key / 8;
        let lod = ((key % 8) / 2) as u8;
        let overlay = key % 2 == 1;
        let name = texture_names
            .get(texture as usize)
            .map(String::as_str)
            .unwrap_or("");
        let decal = (name.starts_with("ZR") && !name.eq_ignore_ascii_case("ZR01"))
            || name.starts_with("HZ");
        // Cut-out props (lamp posts, fences, signs, flags) carry a binary alpha
        // channel; without the test they render as opaque black slabs.
        let alpha_test = is_foliage(name)
            || ["STR", "LMP", "FNC", "SGN", "FLG", "PLT", "BAN"]
                .iter()
                .any(|p| name.starts_with(p));
        if indices.is_empty() {
            continue;
        }
        // SHD* are baked shadow polygons; drawing them opaque produced black
        // holes. Skip them until a proper multiply/soft-shadow path exists.
        // TRB*/TRF* are long forest-backdrop planes; with our tiling they read
        // as flat green walls, so skip them unless explicitly requested.
        if (name.starts_with("TRB") || name.starts_with("TRF"))
            && std::env::var("NFS4_BACKDROP").is_err()
        {
            continue;
        }
        if let Ok(skip) = std::env::var("NFS4_SKIP_TEX") {
            if name.starts_with(&skip) {
                continue;
            }
        }
        if let Ok(only) = std::env::var("NFS4_ONLY_TEX") {
            if !name.starts_with(&only) {
                continue;
            }
        }
        out.push(TrackBatch {
            texture,
            indices,
            alpha_test,
            decal,
            center,
            lod,
            overlay,
        });
    }
}

fn is_foliage(name: &str) -> bool {
    [
        "FTS", "FTR", "FTY", "TRE", "TRB", "TRF", "BRD", "HAY", "GRS", "LFT", "TUA", "CAC",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// Per-tree UVs for long vegetation strips: repeat the tree card every ~5 m
/// horizontally and map the quad height to 0..1 so the trunk sits on the ground.
fn foliage_strip_uv(corners: &[[f32; 3]; 4], pos: [f32; 3], min_y: f32, max_y: f32) -> [f32; 2] {
    let dx = corners[1][0] - corners[0][0];
    let dz = corners[1][2] - corners[0][2];
    let len = (dx * dx + dz * dz).sqrt().max(0.001);
    let (ux, uz) = (dx / len, dz / len);
    let along = (pos[0] - corners[0][0]) * ux + (pos[2] - corners[0][2]) * uz;
    let h = (max_y - min_y).max(0.001);
    [along / 12.0, (pos[1] - min_y) / h]
}

#[allow(clippy::too_many_arguments)]
fn emit_polygon(
    mesh: &mut TrackMesh,
    buckets: &mut BTreeMap<u32, Vec<u32>>,
    poly: &Polygon,
    src_tag: u8,
    vertices: &[[f32; 3]],
    shading: &[u32],
    offset: [f32; 3],
    texture_names: &[String],
    road: &[RoadSample],
    arc: &[f32],
) {
    // Lane polygons (bit 11) do not index the FSH directory: on UK their low
    // bits point at HZ01..HZ09 horizon swatches (green/blue 1x1 texels), which
    // renders as huge coloured triangles. The real mapping is still unknown,
    // so skip them until the D3D road path is recovered (see docs/ASSET_FORMATS.md).
    if let Ok(skip) = std::env::var("NFS4_SKIP_SRC") {
        if skip.parse::<u8>().ok() == Some(src_tag) {
            return;
        }
    }
    let overlay = poly.is_lane();
    // Chunk-6 HZ colour patches are ground tints; blending them naively paints
    // green/black rectangles over the road, so keep them off until the original
    // ground-decal pass is recovered.
    if overlay {
        if std::env::var("NFS4_LANE_STATS").is_ok() {
            // All HILLS lane polygons carry texture = 0x800 (the lane flag alone)
            // with texflags/anim zero, i.e. no texture index at all: the layer is
            // geometry-only, not the missing foliage.
            let name = texture_names
                .get((poly.texture / 8) as usize)
                .map(String::as_str)
                .unwrap_or("?");
            log::info!(
                "lane poly tex {} ({}) texflags {} anim {}",
                poly.texture / 8,
                name,
                poly.texflags,
                poly.animflags
            );
        }
        return;
    }
    let idx = poly.v;
    if idx.iter().any(|&i| i as usize >= vertices.len()) {
        return;
    }
    let p = |i: u16| -> [f32; 3] {
        let v = vertices[i as usize];
        [v[0] + offset[0], v[1] + offset[1], v[2] + offset[2]]
    };
    let (p0, p1, p2) = (p(idx[0]), p(idx[1]), p(idx[2]));
    let tex_name = texture_names
        .get(poly.texture_index() as usize)
        .map(String::as_str)
        .unwrap_or("");
    // Debug: force one ZR texture on every road surface (e.g. ZR21) to study
    // marking tiles; env-only so it cannot leak into shipped YAML config.
    let road_override: Option<u32> = std::env::var("NFS4_ROAD_TEXTURE").ok().and_then(|want| {
        if tex_name.starts_with("ZR") {
            texture_names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(&want))
                .map(|i| i as u32)
        } else {
            None
        }
    });
    let tex_index = road_override.unwrap_or(poly.texture_index());
    let normal = face_normal(p0, p1, p2);
    let quad = idx[3] != idx[2] && idx[3] != idx[0];

    let base = mesh.vertices.len() as u32;
    let mut corners = if quad {
        [p0, p1, p2, p(idx[3])]
    } else {
        [p0, p1, p2, p0]
    };
    if quad {
        // FRD quads are sometimes stored as a strip (0,1,3,2); the naive fan
        // would then produce a bow-tie and only half the quad shows up (this is
        // why the bit-11 lane surface rendered as a narrow strip).
        let tri_area = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
        };
        let fan = tri_area(corners[0], corners[1], corners[2])
            + tri_area(corners[0], corners[2], corners[3]);
        let strip = tri_area(corners[0], corners[1], corners[3])
            + tri_area(corners[1], corners[2], corners[3]);
        if strip > fan * 1.05 {
            corners = [corners[0], corners[1], corners[3], corners[2]];
        }
    }
    // Long TRE strips are rows of trees in the data; split them into one card
    // per ~5 m so each segment billboards as an individual tree (the reference
    // shows spaced trees, not a continuous green wall).
    if quad && tex_name.starts_with("TRE") {
        let dx = corners[1][0] - corners[0][0];
        let dz = corners[1][2] - corners[0][2];
        let len = (dx * dx + dz * dz).sqrt();
        if len > 7.0 {
            let n = ((len / 5.0).round() as usize).clamp(2, 16);
            let lod = match poly.chunk {
                0 => 0u8, // low detail
                2 => 1u8, // mid detail
                4 => 2u8, // high detail
                _ => 3u8, // detail layers (objects, decals) always drawn
            };
            let list = buckets.entry(tex_index * 8 + lod as u32 * 2).or_default();
            for k in 0..n {
                let t0 = k as f32 / n as f32;
                let t1 = (k + 1) as f32 / n as f32;
                let lerp = |a: [f32; 3], b: [f32; 3], t: f32| {
                    [
                        a[0] + (b[0] - a[0]) * t,
                        a[1] + (b[1] - a[1]) * t,
                        a[2] + (b[2] - a[2]) * t,
                    ]
                };
                let bottom0 = lerp(corners[0], corners[1], t0);
                let bottom1 = lerp(corners[0], corners[1], t1);
                let top0 = lerp(corners[3], corners[2], t0);
                let top1 = lerp(corners[3], corners[2], t1);
                let sub = [bottom0, bottom1, top1, top0];
                let center = [
                    (bottom0[0] + bottom1[0] + top0[0] + top1[0]) * 0.25,
                    (bottom0[1] + bottom1[1] + top0[1] + top1[1]) * 0.25,
                    (bottom0[2] + bottom1[2] + top0[2] + top1[2]) * 0.25,
                ];
                let half_w =
                    ((bottom1[0] - bottom0[0]).powi(2) + (bottom1[2] - bottom0[2]).powi(2)).sqrt()
                        * 0.5;
                let half_h = ((top0[1] - bottom0[1]).abs()).max(0.2) * 0.5;
                let color = shading.get(idx[0] as usize).copied().unwrap_or(0xFFFF_FFFF);
                let start = mesh.vertices.len() as u32;
                for (c, pos) in sub.iter().enumerate() {
                    mesh.vertices.push(TrackVertex {
                        position: *pos,
                        normal: [0.0, 1.0, 0.0],
                        uv: match c {
                            0 => [0.0, 1.0],
                            1 => [1.0, 1.0],
                            2 => [1.0, 0.0],
                            _ => [0.0, 0.0],
                        },
                        color,
                        decal: false,
                        unlit: true,
                        billboard: Some(BillboardVertex {
                            center,
                            half_w: half_w.max(0.2),
                            half_h,
                            corner: c as u8,
                        }),
                    });
                }
                list.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
            }
            return;
        }
    }
    // Only short tree cards are billboarded; long hedgerow/forest strips must
    // stay in world space (rotating them around their centre produced giant
    // swinging "green walls").
    let card_w =
        ((corners[0][0] - corners[2][0]).powi(2) + (corners[0][2] - corners[2][2]).powi(2)).sqrt();
    let card_h = (corners[2][1] - corners[0][1]).abs();
    if std::env::var("NFS4_FOLIAGE_STATS").is_ok() && is_foliage(tex_name) {
        log::info!(
            "foliage card {tex_name} quad {quad} w {card_w:.1} h {card_h:.1} billboard {}",
            quad && card_w <= 14.0 && card_h <= 18.0
        );
    }
    // Lifting these limits changes nothing measurable (2.9 percent foliage either
    // way), so the 66 cards they reject are not what the reference's treeline is.
    let billboard = if quad && is_foliage(tex_name) && card_w <= 14.0 && card_h <= 18.0 {
        let n = 4usize;
        let center = corners[..n].iter().fold([0.0f32; 3], |mut a, p| {
            a[0] += p[0] / n as f32;
            a[1] += p[1] / n as f32;
            a[2] += p[2] / n as f32;
            a
        });
        let min_y = corners[..n]
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        let max_y = corners[..n]
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let half_h = ((max_y - min_y) * 0.5).max(0.05);
        let mut half_w = 0.0f32;
        for i in 0..n {
            for j in i + 1..n {
                let d = ((corners[i][0] - corners[j][0]).powi(2)
                    + (corners[i][2] - corners[j][2]).powi(2))
                .sqrt();
                half_w = half_w.max(d * 0.5);
            }
        }
        Some((center, half_w.max(0.05), half_h))
    } else {
        None
    };
    for (n, pos) in corners.iter().take(if quad { 4 } else { 3 }).enumerate() {
        let mut color = if n == 0 {
            shading.get(idx[0] as usize).copied()
        } else {
            shading.get(idx[n] as usize).copied()
        };
        let cmin_y = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let cmax_y = corners
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        if std::env::var("NFS4_SRC_ID").is_ok() {
            let palette = [
                0xFFFF_4040u32,
                0xFF40_FF40,
                0xFF40_40FF,
                0xFFFF_FF40,
                0xFFFF_40FF,
                0xFF40_FFFF,
                0xFFFF_8040,
                0xFF80_80FF,
                0xFFFF_FFFF,
            ];
            color = Some(palette[(src_tag as usize) % palette.len()]);
        }
        let uv = if tex_name.starts_with("STR") {
            // Signs/banners: the texture is one picture per quad, not a tiled
            // material (tiling turned sign boards into patterned walls).
            match n {
                0 => [0.0, 1.0],
                1 => [1.0, 1.0],
                2 => [1.0, 0.0],
                _ => [0.0, 0.0],
            }
        } else if billboard.is_none() && is_foliage(tex_name) && corners[2][1] - corners[0][1] > 2.0
        {
            foliage_strip_uv(&corners, *pos, cmin_y, cmax_y)
        } else if billboard.is_some() {
            // Foliage/props: map the texture once across the quad instead of
            // tiling it every 2.5 m (tiling turned tree cards into "walls").
            match n {
                0 => [0.0, 1.0],
                1 => [1.0, 1.0],
                2 => [1.0, 0.0],
                _ => [0.0, 0.0],
            }
        } else if (tex_name.starts_with("ZR")
            || tex_name.starts_with("WEL")
            || tex_name.starts_with("INF"))
            && !road.is_empty()
        {
            let cx = corners.iter().take(3).map(|p| p[0]).sum::<f32>() / 3.0;
            let cz = corners.iter().take(3).map(|p| p[2]).sum::<f32>() / 3.0;
            let (mut best, mut bd) = (0usize, f32::MAX);
            for (i, r) in road.iter().enumerate() {
                let d = (r.0[0] - cx).powi(2) + (r.0[2] - cz).powi(2);
                if d < bd {
                    bd = d;
                    best = i;
                }
            }
            let (rp, right, fwd, _lw, _rw) = road[best];
            let dx = pos[0] - rp[0];
            let dz = pos[2] - rp[2];
            let lateral = dx * right[0] + dz * right[2];
            let along = dx * fwd[0] + dz * fwd[2];
            // Tile the 32 px asphalt instead of stretching it across the whole
            // road. Sweeping against uk_road puts the optimum at ~12 m laterally
            // and ~32 m along the arc (fewer visible seams than 5/8), and the
            // INF* family is the other asphalt set the track uses.
            let along_scale = std::env::var("NFS4_ROAD_V")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(32.0);
            let lat_scale = std::env::var("NFS4_ROAD_U")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(12.0);
            [lateral / lat_scale, (arc[best] + along) / along_scale]
        } else {
            planar_uv(*pos, normal)
        };
        mesh.vertices.push(TrackVertex {
            position: *pos,
            normal,
            uv,
            color: color.unwrap_or(0xFFFF_FFFF),
            decal: tex_name.starts_with("ZR") && !tex_name.eq_ignore_ascii_case("ZR01"),
            unlit: tex_name.starts_with("HZ"),
            billboard: billboard.map(|(center, half_w, half_h)| BillboardVertex {
                center,
                half_w,
                half_h,
                corner: n as u8,
            }),
        });
    }

    let lod = match poly.chunk {
        0 => 0u8, // low detail
        2 => 1u8, // mid detail
        4 => 2u8, // high detail
        _ => 3u8, // detail layers (objects, decals) always drawn
    };
    let list = buckets
        .entry(tex_index * 8 + lod as u32 * 2 + overlay as u32)
        .or_default();
    list.extend_from_slice(&[base, base + 1, base + 2]);
    if quad {
        list.extend_from_slice(&[base, base + 2, base + 3]);
    }
}

fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len < 1e-6 {
        [0.0, 1.0, 0.0]
    } else {
        [n[0] / len, n[1] / len, n[2] / len]
    }
}

/// Dominant-axis planar projection (the inverse of what the original engine
/// effectively does; exact mapping still needs the D3D draw path).
/// Average normals of up-facing terrain vertices that share a position so
/// grass banks shade smoothly instead of showing per-polygon facets.
fn smooth_terrain_normals(mesh: &mut TrackMesh) {
    use std::collections::HashMap;
    let mut sums: HashMap<(i32, i32, i32), [f32; 3]> = HashMap::new();

    let key_of = |p: [f32; 3]| {
        (
            (p[0] * 8.0).round() as i32,
            (p[1] * 8.0).round() as i32,
            (p[2] * 8.0).round() as i32,
        )
    };
    for v in &mesh.vertices {
        if v.normal[1] < 0.55 {
            continue;
        }
        let s = sums.entry(key_of(v.position)).or_insert([0.0; 3]);
        for (slot, n) in s.iter_mut().zip(v.normal.iter()) {
            *slot += *n;
        }
    }
    // Soften baked shading within a position cluster, but only between
    // vertices whose colours are already close (avoids mixing grass and dirt).
    {
        let mut groups: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (i, v) in mesh.vertices.iter().enumerate() {
            if v.normal[1] < 0.55 {
                continue;
            }
            groups.entry(key_of(v.position)).or_default().push(i);
        }
        let channel = |c: u32, sh: u32| ((c >> sh) & 0xFF) as i32;
        for idxs in groups.values() {
            if idxs.len() < 2 {
                continue;
            }
            let mut out = Vec::with_capacity(idxs.len());
            for &i in idxs {
                let c = mesh.vertices[i].color;
                let (r, g, b) = (channel(c, 16), channel(c, 8), channel(c, 0));
                let mut acc = [0i32; 3];
                let mut n = 0i32;
                for &j in idxs {
                    let d = mesh.vertices[j].color;
                    let (r2, g2, b2) = (channel(d, 16), channel(d, 8), channel(d, 0));
                    if (r - r2).abs() <= 36 && (g - g2).abs() <= 36 && (b - b2).abs() <= 36 {
                        acc[0] += r2;
                        acc[1] += g2;
                        acc[2] += b2;
                        n += 1;
                    }
                }
                let avg = if n > 0 {
                    [
                        (acc[0] / n) as u32,
                        (acc[1] / n) as u32,
                        (acc[2] / n) as u32,
                    ]
                } else {
                    [r as u32, g as u32, b as u32]
                };
                out.push((i, 0xFF00_0000 | (avg[0] << 16) | (avg[1] << 8) | avg[2]));
            }
            for (i, c) in out {
                mesh.vertices[i].color = c;
            }
        }
    }
    for v in &mut mesh.vertices {
        if v.normal[1] < 0.55 {
            continue;
        }
        let key = key_of(v.position);
        if let Some(s) = sums.get(&key) {
            let len = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
            if len > 0.001 {
                v.normal = [s[0] / len, s[1] / len, s[2] / len];
            }
        }
    }
}

fn planar_uv(p: [f32; 3], n: [f32; 3]) -> [f32; 2] {
    // Production scale is UV_WORLD_SCALE; NFS4_UV_SCALE overrides it for tuning.
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let world = *SCALE.get_or_init(|| {
        std::env::var("NFS4_UV_SCALE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| *v > 0.1)
            .unwrap_or(UV_WORLD_SCALE)
    });
    let s = 1.0 / world;
    let mut nn = [n[0], n[1], n[2]];
    let len = (nn[0] * nn[0] + nn[1] * nn[1] + nn[2] * nn[2]).sqrt();
    if len > 1e-6 {
        for v in &mut nn {
            *v /= len;
        }
    }
    if nn[1].abs() >= 0.85 {
        // Horizontal surfaces: project on XZ.
        return [p[0] * s, p[2] * s];
    }
    // Walls: tangent = Y x n (horizontal), bitangent = n x tangent, with the
    // bitangent forced upwards so window rows stay upright.
    let t = [-nn[2], 0.0, nn[0]];
    let tl = (t[0] * t[0] + t[2] * t[2]).sqrt().max(1e-6);
    let t = [t[0] / tl, 0.0, t[2] / tl];
    let mut b = [
        nn[1] * t[2] - nn[2] * t[1],
        nn[2] * t[0] - nn[0] * t[2],
        nn[0] * t[1] - nn[1] * t[0],
    ];
    let bl = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt().max(1e-6);
    for v in &mut b {
        *v /= bl;
    }
    let flip = if b[1] < 0.0 { -1.0 } else { 1.0 };
    let u = (p[0] * t[0] + p[1] * t[1] + p[2] * t[2]) * s;
    let v = (p[0] * b[0] + p[1] * b[1] + p[2] * b[2]) * s * flip;
    [u, v]
}

#[cfg(test)]
mod fog_region_tests {
    use super::parse_env;

    #[test]
    fn parses_tr_ini_fog_regions() {
        let text = "[fog]\nfogColor=[150,150,200]\nfogDensity=30\nfogNumRegions=2\n\
[fog region 0]\nstartSlice=850\ns_color=[150,150,200]\ns_density=30\n\
centerSlice=910\nc_color=[150,150,200]\nc_density=90\nendSlice=1000\n\
e_color=[150,150,200]\ne_density=30\n\
[fog region 1]\nstartSlice=1000\nendSlice=1086\n";
        let env = parse_env(text);
        assert_eq!(env.fog_regions.len(), 2);
        assert_eq!(env.fog_regions[0].start_slice, 850.0);
        assert_eq!(env.fog_regions[0].center_density, 90.0);
        assert_eq!(env.fog_regions[1].end_slice, 1086.0);
    }
}
