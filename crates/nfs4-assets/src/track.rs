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
pub const UV_WORLD_SCALE: f32 = 8.0;

#[derive(Debug, Clone, Copy)]
pub struct TrackVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TrackBatch {
    pub texture: u32,
    pub indices: Vec<u32>,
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

/// Environment description parsed from `TR.INI` (day) or `TRN.INI` (night).
#[derive(Debug, Clone, Copy)]
pub struct TrackEnv {
    pub sky_top: [u8; 3],
    pub sky_bottom: [u8; 3],
    pub fog_color: [u8; 3],
    /// 0..100 as stored in the file.
    pub fog_density: f32,
    pub horizon_offset: f32,
}

impl Default for TrackEnv {
    fn default() -> Self {
        Self {
            sky_top: [64, 30, 130],
            sky_bottom: [30, 30, 60],
            fog_color: [30, 30, 60],
            fog_density: 50.0,
            horizon_offset: 0.0,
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

    let env = game
        .read(&format!("{dir}/TR.INI"))
        .ok()
        .map(|b| parse_env(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();
    log::info!(
        "track {name}: sky {:?}..{:?}, fog {:?} density {}",
        env.sky_top,
        env.sky_bottom,
        env.fog_color,
        env.fog_density
    );

    let frd_bytes = game.read(&format!("{dir}/TR.FRD"))?;
    let track = frd::parse(&frd_bytes)?;
    log::info!(
        "track {name}: {} blocks, {} vroad samples, {} global objects",
        track.blocks.len(),
        track.vroad.len(),
        track.global_objects.len()
    );

    let mut mesh = TrackMesh::default();
    let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut objects = 0usize;

    for block in &track.blocks {
        for poly in &block.polygons {
            emit_polygon(
                &mut mesh,
                &mut buckets,
                poly,
                &block.vertices,
                &block.shading,
                [0.0; 3],
            );
        }
        for obj in &block.objects {
            // Static props only for now; animated/special carry extra prefixes
            // and are still parsed so the block walk stays in sync.
            if obj.kind == 2 || obj.kind == 4 {
                objects += 1;
                for poly in &obj.polygons {
                    emit_polygon(
                        &mut mesh,
                        &mut buckets,
                        poly,
                        &obj.vertices,
                        &obj.shading,
                        obj.position,
                    );
                }
            }
        }
    }
    for obj in &track.global_objects {
        if obj.kind == 2 || obj.kind == 4 {
            objects += 1;
            for poly in &obj.polygons {
                emit_polygon(
                    &mut mesh,
                    &mut buckets,
                    poly,
                    &obj.vertices,
                    &obj.shading,
                    obj.position,
                );
            }
        }
    }

    mesh.batches = buckets
        .into_iter()
        .map(|(texture, indices)| TrackBatch { texture, indices })
        .collect();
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
    })
}

fn parse_env(text: &str) -> TrackEnv {
    let ini = Ini::parse(text);
    let mut env = TrackEnv::default();
    env.sky_top = ini.rgb("strip", "hrzSkyTopColor", env.sky_top);
    env.sky_bottom = ini.rgb("strip", "hrzEarthBotColor", env.sky_bottom);
    env.fog_color = ini.rgb("fog", "fogColor", env.fog_color);
    env.fog_density = ini.f32("fog", "fogDensity", env.fog_density);
    env.horizon_offset = ini.f32("strip", "hrzBottomYOff", 0.0);
    env
}

fn emit_polygon(
    mesh: &mut TrackMesh,
    buckets: &mut BTreeMap<u32, Vec<u32>>,
    poly: &Polygon,
    vertices: &[[f32; 3]],
    shading: &[u32],
    offset: [f32; 3],
) {
    // Lane polygons (bit 11) do not index the FSH directory: on UK their low
    // bits point at HZ01..HZ09 horizon swatches (green/blue 1x1 texels), which
    // renders as huge coloured triangles. The real mapping is still unknown,
    // so skip them until the D3D road path is recovered (see docs/ASSET_FORMATS.md).
    if poly.is_lane() {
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
    let normal = face_normal(p0, p1, p2);
    let quad = idx[3] != idx[2] && idx[3] != idx[0];

    let base = mesh.vertices.len() as u32;
    let corners = if quad {
        [p0, p1, p2, p(idx[3])]
    } else {
        [p0, p1, p2, p0]
    };
    for (n, pos) in corners.iter().take(if quad { 4 } else { 3 }).enumerate() {
        let color = if n == 0 {
            shading.get(idx[0] as usize).copied()
        } else {
            shading.get(idx[n] as usize).copied()
        };
        mesh.vertices.push(TrackVertex {
            position: *pos,
            normal,
            uv: planar_uv(*pos, normal),
            color: color.unwrap_or(0xFFFF_FFFF),
        });
    }

    let list = buckets.entry(poly.texture_index()).or_default();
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
fn planar_uv(p: [f32; 3], n: [f32; 3]) -> [f32; 2] {
    let s = 1.0 / UV_WORLD_SCALE;
    if n[1].abs() >= n[0].abs() && n[1].abs() >= n[2].abs() {
        [p[0] * s, p[2] * s]
    } else if n[0].abs() >= n[2].abs() {
        [p[2] * s, -p[1] * s]
    } else {
        [p[0] * s, -p[1] * s]
    }
}
