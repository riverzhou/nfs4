//! Scene representation used by the rebuilt engine.
//!
//! A scene is a set of textured triangle batches plus world-space vertices.
//! The renderer is a THRASH-compatible CPU-transform pipeline (exactly like the
//! original game): every frame the engine transforms world vertices into
//! screen-space `Rvx` vertices and submits them to the driver.

use glam::{Mat4, Vec3};
use nfs4_gfx::thrash::Rvx;

#[derive(Debug, Clone, Copy)]
pub struct SceneVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
    pub color: u32,
    /// Camera-facing foliage billboard (None for normal geometry).
    pub billboard: Option<Billboard>,
    /// Skip scene lighting (painted road markings etc.).
    pub unlit: bool,
}

/// Billboard quad description; `corner` is 0=BL, 1=BR, 2=TR, 3=TL.
#[derive(Debug, Clone, Copy)]
pub struct Billboard {
    pub center: Vec3,
    pub half_w: f32,
    pub half_h: f32,
    pub corner: u8,
}

impl Billboard {
    fn position(&self, camera: Vec3) -> Vec3 {
        let mut dir = self.center - camera;
        dir.y = 0.0;
        let dir = dir.normalize_or_zero();
        let right = Vec3::Y.cross(dir).normalize_or_zero();
        let sx = if self.corner == 0 || self.corner == 3 {
            -1.0
        } else {
            1.0
        };
        let sy = if self.corner < 2 { -1.0 } else { 1.0 };
        // Foliage cards are authored per texture sheet; the reference's trees read
        // taller and wider than the sheet's nominal size, so a global multiplier is
        // exposed for A/B (NFS4_TREE_SCALE).
        let k: f32 = std::env::var("NFS4_TREE_SCALE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        self.center + right * (self.half_w * sx * k) + Vec3::Y * (self.half_h * sy * k)
    }
}

#[derive(Debug, Clone)]
pub struct Batch {
    /// Texture key resolved by the engine's texture cache (asset name).
    pub texture: String,
    /// Indices into the scene's global vertex array.
    pub indices: Vec<u32>,
    /// Road-marking decal: draw with the THRASH depth bias (state 24).
    pub decal: bool,
    /// Foliage/prop batch: enable alpha-test cutout.
    pub alpha_test: bool,
    /// World-space centre of the batch (distance culling).
    pub center: Vec3,
    /// Never distance-cull this batch (road markings span the whole track, so a
    /// single centre would be far from any camera).
    pub no_cull: bool,
    /// 0 = always, 1 = low-detail (chunk 2), 2 = high-detail (chunk 4).
    pub lod: u8,
    /// Chunk-6 ground-detail overlay (alpha-blended colour patch).
    pub overlay: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<SceneVertex>,
    pub batches: Vec<Batch>,
}

impl Mesh {
    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        for b in &other.batches {
            self.batches.push(Batch {
                texture: b.texture.clone(),
                indices: b.indices.iter().map(|i| i + base).collect(),
                decal: b.decal,
                alpha_test: b.alpha_test,
                center: b.center,
                lod: b.lod,
                overlay: b.overlay,
                no_cull: b.no_cull,
            });
        }
    }

    /// Transform all vertices with `view_projection` into THRASH vertices,
    /// optionally blending the vertex colour towards a fog colour by distance.
    #[allow(clippy::too_many_arguments)]
    pub fn transform_into(
        &self,
        vp: &Mat4,
        width: f32,
        height: f32,
        fog: Option<Fog>,
        lighting: Option<Lighting>,
        camera: Vec3,
        billboards: bool,
        out: &mut Vec<Rvx>,
    ) {
        out.reserve(self.vertices.len());
        for v in &self.vertices {
            let bb = billboards && std::env::var("NFS4_NO_BILLBOARD").is_err();
            let world = match (bb, v.billboard) {
                (true, Some(b)) => b.position(camera),
                _ => v.position,
            };
            let clip = *vp * world.extend(1.0);
            let mut color = v.color;
            if let Some(l) = lighting.filter(|_| !v.unlit) {
                // Backdrop geometry (the HZ horizon sheets) is a flat colour sheet
                // that retail draws without the baked shading, so its vertex colour
                // would otherwise darken it into the hillside.
                let base = if v.unlit || std::env::var("NFS4_IGNORE_SHADING").is_ok() || l.flat {
                    0xFFFF_FFFF
                } else {
                    color
                };
                let mut shade = l.shade(v.normal);
                let spec = l.specular(v.normal, camera - world);
                for (i, s) in spec.iter().enumerate() {
                    shade[i] += s;
                }
                if l.tunnel {
                    // Position-based fill: road under the camera gets some light
                    // back, the soffit above goes dark, walls sit in between.
                    let dy = v.position.y - camera.y;
                    let f = if dy > 1.6 {
                        0.55
                    } else if dy < -0.6 {
                        3.6
                    } else {
                        4.6
                    };
                    for c in shade.iter_mut() {
                        *c = (*c * f).min(3.0);
                    }
                }
                color = modulate_shade(base, shade);
            }
            if let Some(f) = fog {
                let d = (world - f.camera).length();
                let t = f.factor(d);
                if t > 0.0 {
                    color = lerp_color(color, f.color, t);
                }
            }
            out.push(Rvx::from_clip(clip, width, height, color, v.uv[0], v.uv[1]));
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}

/// Fog falloff, mirroring vulkana's fragment fog modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FogMode {
    /// D3D FOG_LINEAR: (d - start) / (end - start).
    #[default]
    Linear,
    /// D3D FOG_EXP: 1 - exp(-density * d).
    Exp,
    /// D3D FOG_EXP2: 1 - exp(-(density * d)^2).
    Exp2,
}

/// Simple directional + ambient lighting from TrackEnv's sun settings.
#[derive(Debug, Clone, Copy)]
pub struct Lighting {
    /// Unit vector towards the sun.
    pub sun: Vec3,
    /// Linear RGB sun colour.
    pub sun_color: [f32; 3],
    /// Ambient floor in `[0, 1]`.
    pub ambient: f32,
    /// Ambient tint (sky bounce); white = neutral.
    pub ambient_color: [f32; 3],
    /// Ignore baked vertex shading (used inside tunnels so rock faces read
    /// uniformly instead of following the outdoor lightmap).
    pub flat: bool,
    /// Inside a tunnel: brighten walls/road and darken the soffit so the
    /// interior reads like the reference's rock cut-and-cover.
    pub tunnel: bool,
}

impl Lighting {
    /// Blinn-Phong specular for view-dependent highlights. The capture's asphalt
    /// carries a broad blue reflection of the sky which a Lambert term cannot
    /// produce; this is added on top of `shade` for surfaces that face up.
    pub fn specular(&self, normal: Vec3, to_view: Vec3) -> [f32; 3] {
        let strength: f32 = std::env::var("NFS4_SPEC_K")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        if strength <= 0.0 {
            return [0.0; 3];
        }
        let n = normal.normalize_or_zero();
        if n.y < 0.6 {
            return [0.0; 3];
        }
        let v = to_view.normalize_or_zero();
        let h = (self.sun + v).normalize_or_zero();
        let d = n.dot(h).max(0.0);
        let power: f32 = std::env::var("NFS4_SPEC_POW")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(8.0);
        let k = d.powf(power) * strength;
        // Sky-tinted, like the reflection the reference shows.
        [k * 0.55, k * 0.60, k * 0.95]
    }

    pub fn shade(&self, normal: Vec3) -> [f32; 3] {
        let lambert = normal.normalize_or_zero().dot(self.sun).max(0.0);
        let factor = (self.ambient + (1.0 - self.ambient) * lambert).clamp(0.0, 1.0);
        let mut out = [0.0f32; 3];
        for (i, o) in out.iter_mut().enumerate() {
            let c = self.sun_color[i];
            *o = factor * (1.0 + (c - 1.0) * 0.35) * self.ambient_color[i];
        }
        // Wet-road sheen: retail's asphalt carries a broad blue reflection of the
        // sky that a pure Lambert term cannot produce. Up-facing surfaces get a
        // flat additive lift tinted towards the sky (NFS4_ROAD_SHEEN).
        let sheen: f32 = std::env::var("NFS4_ROAD_SHEEN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        if sheen > 0.0 {
            let n = normal.normalize_or_zero();
            if n.y > 0.75 {
                let k = sheen * n.y;
                out[0] += k * 0.42;
                out[1] += k * 0.46;
                out[2] += k * 0.72;
            }
        }
        if self.tunnel {
            let n = normal.normalize_or_zero();
            // Measured against uk_tunnel: the reference's roof reads (120,120,122)
            // where ours reached (62,73,85), and its walls (35,36,66) against our
            // (52,60,81), so the soffit needs lifting and the walls lowering.
            let env = |k: &str, d: f32| -> f32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d)
            };
            let prof = if n.y < -0.3 {
                env("NFS4_TUN_SOFFIT", 0.75)
            } else if n.y.abs() < 0.4 {
                env("NFS4_TUN_WALL", 2.2)
            } else {
                env("NFS4_TUN_FLOOR", 2.4)
            };
            for o in out.iter_mut() {
                *o = (*o * prof).min(3.0);
            }
        }
        out
    }
}

/// Multiply an ARGB colour by per-channel lighting factors.
pub fn modulate_shade(color: u32, shade: [f32; 3]) -> u32 {
    let ch = |shift: u32, idx: usize| -> u32 {
        let c = ((color >> shift) & 0xFF) as f32 / 255.0;
        (c * shade[idx]).clamp(0.0, 1.0).mul_add(255.0, 0.5) as u32
    };
    (color & 0xFF00_0000) | (ch(16, 0) << 16) | (ch(8, 1) << 8) | ch(0, 2)
}

#[derive(Debug, Clone, Copy)]
pub struct Fog {
    /// Camera position in world space.
    pub camera: Vec3,
    pub color: [f32; 3],
    pub start: f32,
    pub end: f32,
    pub mode: FogMode,
    /// Exponential fog density (ignored by `Linear`).
    pub density: f32,
}

impl Fog {
    /// Blend factor in `[0, 1]`: 0 = clear, 1 = fully fogged.
    pub fn factor(&self, distance: f32) -> f32 {
        let d = distance.max(0.0);
        match self.mode {
            FogMode::Linear => {
                ((d - self.start) / (self.end - self.start).max(1.0)).clamp(0.0, 1.0)
            }
            FogMode::Exp => (1.0 - (-self.density * d).exp()).clamp(0.0, 1.0),
            FogMode::Exp2 => {
                let x = self.density * d;
                (1.0 - (-x * x).exp()).clamp(0.0, 1.0)
            }
        }
    }
}

fn lerp_color(c: u32, target: [f32; 3], t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let a = ((c >> shift) & 0xFF) as f32 / 255.0;
        let b = target[match shift {
            16 => 0,
            8 => 1,
            _ => 2,
        }];
        (((a + (b - a) * t).clamp(0.0, 1.0)) * 255.0) as u32
    };
    (c & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

pub fn modulate(a: u32, b: u32) -> u32 {
    let f =
        |shift: u32| -> u32 { ((((a >> shift) & 0xFF) * ((b >> shift) & 0xFF)) / 255) << shift };
    f(24) | f(16) | f(8) | f(0)
}

/// A debug scene: checkerboard ground and coloured pillars. It validates the
/// THRASH/Vulkan path before real track data is loaded.
pub fn demo_scene() -> Mesh {
    let mut mesh = Mesh::default();
    let size = 200.0f32;
    let quads = 40u32;
    let step = size / quads as f32;
    let ground_base = mesh.vertices.len() as u32;

    for z in 0..quads {
        for x in 0..quads {
            let x0 = -size * 0.5 + x as f32 * step;
            let z0 = -size * 0.5 + z as f32 * step;
            let shade = if (x + z) % 2 == 0 {
                0xFFC0_C0C0
            } else {
                0xFF60_6060
            };
            for (dx, dz) in [(0.0, 0.0), (step, 0.0), (step, step), (0.0, step)] {
                mesh.vertices.push(SceneVertex {
                    position: Vec3::new(x0 + dx, 0.0, z0 + dz),
                    normal: Vec3::Y,
                    uv: [(x0 + dx) / 8.0, (z0 + dz) / 8.0],
                    color: shade,
                    billboard: None,
                    unlit: false,
                });
            }
        }
    }

    // Build a single ground batch.
    let mut ground_indices = Vec::with_capacity(quads as usize * quads as usize * 6);
    for q in 0..(quads * quads) {
        let base = ground_base + q * 4;
        ground_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh.batches.push(Batch {
        texture: "checker".into(),
        indices: ground_indices,
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: false,
    });

    // Pillars to make depth and perspective visible.
    let mut pillar_indices = Vec::new();
    for (i, (px, pz)) in [
        (-20.0f32, -10.0f32),
        (15.0, 8.0),
        (0.0, -30.0),
        (30.0, -25.0),
    ]
    .iter()
    .enumerate()
    {
        let h = 6.0 + i as f32 * 2.0;
        let w = 2.0;
        let base = mesh.vertices.len() as u32;
        let colour = 0xFF80_4020u32.wrapping_add(i as u32 * 0x0030_1000);
        let corners = [
            Vec3::new(px - w, 0.0, pz - w),
            Vec3::new(px + w, 0.0, pz - w),
            Vec3::new(px + w, 0.0, pz + w),
            Vec3::new(px - w, 0.0, pz + w),
        ];
        for c in corners {
            mesh.vertices.push(SceneVertex {
                position: c,
                normal: Vec3::Y,
                uv: [0.0, 1.0],
                color: colour,
                billboard: None,
                unlit: false,
            });
        }
        for c in corners {
            mesh.vertices.push(SceneVertex {
                position: c + Vec3::Y * h,
                normal: Vec3::Y,
                uv: [0.0, 0.0],
                color: colour,
                billboard: None,
                unlit: false,
            });
        }
        for i in 0..4u32 {
            let j = (i + 1) % 4;
            let (b, t) = (base + i, base + j);
            let (bt, tt) = (base + 4 + i, base + 4 + j);
            pillar_indices.extend_from_slice(&[b, bt, tt, b, tt, t]);
        }
    }
    mesh.batches.push(Batch {
        texture: "checker".into(),
        indices: pillar_indices,
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: false,
    });
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fog(mode: FogMode) -> Fog {
        Fog {
            camera: Vec3::ZERO,
            color: [0.0; 3],
            start: 100.0,
            end: 300.0,
            mode,
            density: 0.01,
        }
    }

    #[test]
    fn linear_fog_clamps() {
        let f = fog(FogMode::Linear);
        assert_eq!(f.factor(0.0), 0.0);
        assert!((f.factor(200.0) - 0.5).abs() < 1e-6);
        assert_eq!(f.factor(1000.0), 1.0);
    }

    #[test]
    fn exp_fog_is_monotonic() {
        let f = fog(FogMode::Exp);
        let a = f.factor(50.0);
        let b = f.factor(150.0);
        assert!(a > 0.0 && b > a && b < 1.0);
    }

    #[test]
    fn exp2_starts_slower_than_exp() {
        let e = fog(FogMode::Exp).factor(50.0);
        let e2 = fog(FogMode::Exp2).factor(50.0);
        assert!(e2 < e, "exp2={e2} exp={e}");
    }
}

#[cfg(test)]
mod modulate_tests {
    use super::*;

    #[test]
    fn modulate_scales_rgb_and_keeps_alpha() {
        let c = modulate_shade(0xFFFF_FFFF, [0.5, 0.25, 0.0]);
        assert_eq!(c >> 24, 0xFF);
        assert_eq!((c >> 16) & 0xFF, 128);
        assert_eq!((c >> 8) & 0xFF, 64);
        assert_eq!(c & 0xFF, 0);
    }
}

#[cfg(test)]
mod billboard_tests {
    use super::*;

    #[test]
    fn corners_form_a_camera_facing_quad() {
        let b = Billboard {
            center: Vec3::new(0.0, 1.0, 0.0),
            half_w: 1.0,
            half_h: 1.0,
            corner: 1,
        };
        let br = b.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((br.x - 1.0).abs() < 1e-5, "br {br:?}");
        assert!((br.y - 0.0).abs() < 1e-5);
        let mut tl = b;
        tl.corner = 3;
        let p = tl.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((p.x + 1.0).abs() < 1e-5);
        assert!((p.y - 2.0).abs() < 1e-5);
    }
}

#[cfg(test)]
mod lighting_tests {
    use super::*;

    #[test]
    fn facing_the_sun_is_brighter_than_away() {
        let l = Lighting {
            sun: Vec3::Y,
            sun_color: [1.0; 3],
            ambient: 0.3,
            ambient_color: [1.0; 3],
            flat: false,
            tunnel: false,
        };
        let up = l.shade(Vec3::Y)[0];
        let down = l.shade(Vec3::NEG_Y)[0];
        assert!(up > down, "up {up} down {down}");
        assert!((down - 0.3).abs() < 1e-6);
        assert!((up - 1.0).abs() < 1e-6);
    }
}

/// Retail `sub_432230`: per-vertex-colour ARGB ambient scaling.
/// `r/g/b` are percentages (100 = identity); below 100 multiplies the channel,
/// above 100 lerps it toward 255: `c += (255-c)*(pct-100)/100` (integer math).
/// The pairfinal dump's `ambient.r/g/b` are all 100 -> identity.
pub fn ambient_scale_argb(color: u32, r: i32, g: i32, b: i32) -> u32 {
    let scale = |c: i32, pct: i32| -> i32 {
        if pct == 100 {
            c
        } else if pct <= 100 {
            pct * c / 100
        } else {
            c + (255 - c) * (pct - 100) / 100
        }
    };
    let a = color & 0xFF00_0000;
    let rr = (color >> 16) & 0xFF;
    let gg = (color >> 8) & 0xFF;
    let bb = color & 0xFF;
    (scale(rr as i32, r) as u32) << 16
        | (scale(gg as i32, g) as u32) << 8
        | (scale(bb as i32, b) as u32)
        | a
}

#[cfg(test)]
mod ambient_scale_dump_tests {
    use super::*;

    #[test]
    fn dump_ambient_100_is_identity() {
        // docs/data/pairfinal_state.json: ambient.r/g/b = 100,100,100
        for c in [0xFF00_0000u32, 0xFFFF_FFFF, 0xFF12_3456, 0x80102030] {
            assert_eq!(ambient_scale_argb(c, 100, 100, 100), c);
        }
    }

    #[test]
    fn sub_432230_lerp_rules() {
        assert_eq!(ambient_scale_argb(0xFF80_4020, 50, 50, 50), 0xFF40_2010);
        // pct > 100: c + (255-c)*extra/100
        assert_eq!(ambient_scale_argb(0xFF80_4020, 200, 200, 200), 0xFFFF_FFFF);
        assert_eq!(ambient_scale_argb(0x0010_2030, 100, 100, 100), 0x0010_2030);
    }
}

/// `sub_4C70A0` fog-field clamps: density 0..100 (`dword_7C85F0`), number of
/// regions 0..31 (`dword_7C85F4`). pairfinal dump: density=30, regions=4
/// (both in range -> identity).
pub fn retail_clamp_fog_fields(density: i32, regions: i32) -> (i32, i32) {
    (density.clamp(0, 100), regions.clamp(0, 31))
}

/// `sub_4C70A0` light.rho clamp: x87 min/max between 0 and flt_5994C3, which
/// the pairfinal dump holds as 0.5. Dump light.rho=0.15 -> identity.
pub fn retail_clamp_light_rho(v: f32) -> f32 {
    v.clamp(0.0, 0.5)
}

/// `sub_4C70A0` ambient channel clamp: each of `[light] AmbientRed/Green/Blue`
/// is clamped to 0..200 (`dword_5BA2F0/F4/F8`). pairfinal dump: 100,100,100.
pub fn retail_clamp_ambient(v: i32) -> i32 {
    v.clamp(0, 200)
}

/// `sub_4C70A0` fog.horizon clamp (x87 min/max between 0 and 1).
pub fn retail_clamp_fog_horizon(h: f32) -> f32 {
    h.clamp(0.0, 1.0)
}

/// `sub_4C70A0`: `FogColor=[r,g,b]` -> 0x00RRGGBB (the dump's fog.color).
pub fn retail_fog_color(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// `sub_4C9C30`: rebuild the 17-entry sky palette (`dword_7C84C8`) at runtime.
///
/// Inputs are the TR.INI colours held in `byte_7C84C0..C6` after `sub_4C70A0`:
/// `hrzSunColor` (dumped 0x00DCDC64), `hrzOppositeSunColor` (0x006464B4) and
/// `hrzSkyTopColor` (0x00A0A0C8). For i in 0..8 the retail loop computes
/// `dword_7C84CC[i] = dword_7C84C8[16-i] = lerp_floor(sun, opposite, i/8)`
/// per byte with signed arithmetic shift (so negative deltas floor); index 0
/// is the sky-top colour. The returned table matches the pairfinal dump
/// element for element (see `sky_palette_dump_tests`).
pub fn retail_sky_palette(sky_top: u32, sun: u32, opposite_sun: u32) -> [u32; 17] {
    let channel = |c: u32, shift: u32| ((c >> shift) & 0xFF) as i32;
    let step = |shift: u32, i: i32| -> u32 {
        let base = channel(sun, shift);
        let delta = channel(opposite_sun, shift) - base;
        (base + ((i * delta) >> 3)) as u32
    };
    let mut out = [sky_top; 17];
    for i in 0..8i32 {
        let c = (step(16, i) << 16) | (step(8, i) << 8) | step(0, i);
        out[1 + i as usize] = c;
        out[16 - i as usize] = c;
    }
    out
}

#[cfg(test)]
mod sky_palette_dump_tests {
    use super::*;

    #[test]
    fn retail_sky_palette_matches_pairfinal_dump() {
        // docs/data/pairfinal_state.json arrays["sky.palette"] (hex32 -> u32).
        let dump: [u32; 17] = [
            0x00A0_A0C8, 0x00DC_DC64, 0x00CD_CD6E, 0x00BE_BE78, 0x00AF_AF82, 0x00A0_A08C,
            0x0091_9196, 0x0082_82A0, 0x0073_73AA, 0x0073_73AA, 0x0082_82A0, 0x0091_9196,
            0x00A0_A08C, 0x00AF_AF82, 0x00BE_BE78, 0x00CD_CD6E, 0x00DC_DC64,
        ];
        assert_eq!(
            retail_sky_palette(0x00A0_A0C8, 0x00DC_DC64, 0x0064_64B4),
            dump
        );
        // The draw-side ring table (0x7C84D0, 16 entries) equals palette[2..]
        // followed by one extra copy of the sun colour; see sky.ring in YAML.
        let mut ring = [0u32; 16];
        ring[..15].copy_from_slice(&dump[2..]);
        ring[15] = dump[16];
        assert_eq!(ring[0], 0x00CD_CD6E);
        assert_eq!(ring[15], 0x00DC_DC64);
    }
}

#[cfg(test)]
mod fog_clamp_dump_tests {
    use super::*;

    #[test]
    fn pairfinal_fog_fields_survive_clamp() {
        assert_eq!(retail_clamp_fog_fields(30, 4), (30, 4));
        assert_eq!(retail_clamp_fog_fields(-1, -1), (0, 0));
        assert_eq!(retail_clamp_fog_fields(100, 31), (100, 31));
        assert_eq!(retail_clamp_fog_fields(101, 32), (100, 31));
        // pairfinal fog.horizon=0.75 (in 0..1), fog.color=0x009696C8 = (150,150,200)
        assert_eq!(retail_clamp_fog_horizon(0.75), 0.75);
        assert_eq!(retail_clamp_fog_horizon(-0.2), 0.0);
        assert_eq!(retail_clamp_fog_horizon(1.5), 1.0);
        assert_eq!(retail_fog_color(150, 150, 200), 0x0096_96C8);
        // pairfinal ambient.r/g/b = 100 (in 0..200)
        assert_eq!(retail_clamp_ambient(100), 100);
        assert_eq!(retail_clamp_ambient(-1), 0);
        assert_eq!(retail_clamp_ambient(201), 200);
        // flt_5994C3 read from the dump = 0.5; pairfinal light.rho = 0.15
        assert_eq!(retail_clamp_light_rho(0.15), 0.15);
        assert_eq!(retail_clamp_light_rho(-0.1), 0.0);
        assert_eq!(retail_clamp_light_rho(0.9), 0.5);
    }
}
