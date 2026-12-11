//! NFS4 engine core.
//!
//! The engine keeps the original game's rendering model (CPU vertex transform
//! feeding the THRASH driver) while re-implementing everything in Rust. The
//! first milestone is a viewer that proves the platform, driver and asset
//! layers work end to end.

pub mod camera;
pub mod config;
pub mod scene;

use std::collections::HashMap;
use std::time::Instant;

use anyhow::Result;
use glam::Mat4;
use nfs4_gfx::thrash::{Rvx, Texture, ThrashDriver};
use nfs4_vfs::GameData;

use crate::camera::Camera;
use crate::scene::{Batch, Fog, Mesh, SceneVertex};

/// Per-frame input, already normalised by the platform layer.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    pub forward: f32,
    pub strafe: f32,
    pub up: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub boost: bool,
}

pub struct Engine {
    pub thrash: ThrashDriver,
    pub camera: Camera,
    pub scene: Mesh,
    textures: HashMap<String, Texture>,
    rvx: Vec<Rvx>,
    pub show_hud: bool,
    pub clear_color: u32,
    track_start: Option<(glam::Vec3, glam::Vec3)>,
    pending_rect: Option<(f32, f32, u32, u32, Vec<u8>)>,
    sky: Option<Texture>,
    env: Option<nfs4_assets::track::TrackEnv>,
    fog_enabled: bool,
    sky_enabled: bool,
    start: Instant,
    last_log: Instant,
    frames: u64,
    pub frames_presented: u64,
    pub fps: f32,
}

impl Engine {
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        let mut thrash = ThrashDriver::new(window, width, height)?;
        let checker = make_checker_texture(64, 64);
        let checker = thrash.alloc_texture(64, 64, &checker)?;
        let mut textures = HashMap::new();
        textures.insert("checker".to_string(), checker);

        let scene = scene::demo_scene();
        log::info!(
            "engine ready: {} vertices, {} triangles, {} batches",
            scene.vertices.len(),
            scene.triangle_count(),
            scene.batches.len()
        );

        Ok(Self {
            thrash,
            camera: Camera::default(),
            scene,
            textures,
            rvx: Vec::new(),
            show_hud: true,
            clear_color: 0xFF_10_14_20,
            track_start: None,
            pending_rect: None,
            sky: None,
            env: None,
            fog_enabled: true,
            sky_enabled: true,
            start: Instant::now(),
            last_log: Instant::now(),
            frames: 0,
            frames_presented: 0,
            fps: 0.0,
        })
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        let speed = if input.boost { 120.0 } else { 25.0 };
        self.camera
            .move_local(input.forward, input.strafe, input.up, dt * speed);
        self.camera.look(input.yaw, input.pitch);
    }

    pub fn render(&mut self) -> Result<bool> {
        log::debug!("frame begin");
        if !self.thrash.begin_frame()? {
            return Ok(false);
        }
        log::debug!("frame acquired");
        self.thrash.set_clear_color(self.clear_color);
        self.thrash.clear_window();
        self.thrash.flush_pending()?;
        if let Some((x, y, w, h, pixels)) = self.pending_rect.take() {
            self.thrash.write_rect(x, y, w as u32, h as u32, &pixels)?;
        }

        let (w, h) = self.thrash.extent();
        let aspect = w as f32 / h.max(1) as f32;
        let vp: Mat4 = self.camera.view_projection(aspect);
        if self.sky_enabled {
            if let Some(sky) = self.sky {
                self.thrash.set_texture(Some(sky));
                self.thrash.state.depth_test = false;
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    w as f32,
                    h as f32,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                self.thrash.state.depth_test = true;
            }
        }

        let fog = if self.fog_enabled {
            self.env.map(|env| Fog {
                camera: self.camera.position,
                color: [
                    env.fog_color[0] as f32 / 255.0,
                    env.fog_color[1] as f32 / 255.0,
                    env.fog_color[2] as f32 / 255.0,
                ],
                start: 300.0,
                end: (2600.0 - env.fog_density * 20.0).clamp(500.0, 4000.0),
            })
        } else {
            None
        };
        self.rvx.clear();
        self.scene
            .transform_into(&vp, w as f32, h as f32, fog, &mut self.rvx);
        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        log::debug!("vertices uploaded at {first_vertex}");

        for batch in &self.scene.batches {
            let tex = self.textures.get(&batch.texture).copied();
            self.thrash.set_texture(tex);
            self.thrash
                .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
            log::debug!(
                "batch {} drawn ({} indices)",
                batch.texture,
                batch.indices.len()
            );
        }

        if self.show_hud {
            self.thrash.set_texture(None);
            let cx = w as f32 * 0.5;
            let cy = h as f32 * 0.5;
            self.thrash.draw_quad(
                cx - 8.0,
                cy - 1.0,
                16.0,
                2.0,
                [0.0; 4],
                0xFFFF_FFFF,
                [1.0; 4],
            )?;
            self.thrash.draw_quad(
                cx - 1.0,
                cy - 8.0,
                2.0,
                16.0,
                [0.0; 4],
                0xFFFF_FFFF,
                [1.0; 4],
            )?;
        }

        log::debug!("frame end");
        self.thrash.end_frame()?;
        log::debug!("frame presented");
        self.frames += 1;
        self.frames_presented += 1;
        let elapsed = self.last_log.elapsed().as_secs_f32();
        if elapsed >= 2.0 {
            self.fps = self.frames as f32 / elapsed;
            let (calls, tris) = self.thrash.stats();
            log::info!(
                "fps {:.1} | draws {} tris {} | pos {:.1},{:.1},{:.1}",
                self.fps,
                calls,
                tris,
                self.camera.position.x,
                self.camera.position.y,
                self.camera.position.z
            );
            self.frames = 0;
            self.last_log = Instant::now();
        }
        Ok(true)
    }

    /// Replace the demo scene with a real track loaded from the retail data.
    pub fn load_track(&mut self, data: &GameData, name: &str) -> Result<()> {
        let assets = nfs4_assets::track::load(data, name)?;
        let mut textures = HashMap::new();
        for (i, image) in assets.fsh.images.iter().enumerate() {
            if let Some(img) = image {
                match self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                    Ok(tex) => {
                        textures.insert(format!("tr:{i}"), tex);
                    }
                    Err(e) => log::warn!("texture {i} upload failed: {e}"),
                }
            }
        }
        log::info!(
            "uploaded {} of {} track textures",
            textures.len(),
            assets.fsh.len()
        );

        let mut mesh = Mesh::default();
        mesh.vertices = assets
            .mesh
            .vertices
            .iter()
            .map(|v| SceneVertex {
                position: glam::Vec3::from_array(v.position),
                normal: glam::Vec3::from_array(v.normal),
                uv: v.uv,
                color: v.color,
            })
            .collect();
        mesh.batches = assets
            .mesh
            .batches
            .iter()
            .map(|b| Batch {
                texture: format!("tr:{}", b.texture),
                indices: b.indices.clone(),
            })
            .collect();

        if let Some(start) = assets.vroad.first() {
            self.track_start = Some((
                glam::Vec3::from_array(start.ref_pt),
                glam::Vec3::from_array(start.forward),
            ));
            let f = glam::Vec3::from_array(start.forward);
            let pos =
                glam::Vec3::from_array(start.ref_pt) + glam::Vec3::from_array(start.normal) * 1.2;
            self.camera.position = pos;
            self.camera.yaw = f.x.atan2(-f.z);
            self.camera.pitch = f.y.clamp(-1.0, 1.0).asin();
        }
        self.scene = mesh;
        self.textures = textures;
        self.env = Some(assets.env);
        let sky = assets.env;
        self.clear_color = 0xFF00_0000
            | ((sky.sky_bottom[0] as u32) << 16)
            | ((sky.sky_bottom[1] as u32) << 8)
            | sky.sky_bottom[2] as u32;
        // Bake gradient + sun + SKY.QFS cloud sprites into one full-screen
        // texture. CPU compositing sidesteps the unknown additive blend mode
        // of the sky sprites.
        let sky_img = build_sky_image(1280, 720, &sky, assets.sky.as_ref());
        match self.thrash.alloc_texture(1280, 720, &sky_img) {
            Ok(tex) => self.sky = Some(tex),
            Err(e) => log::warn!("sky texture upload failed: {e}"),
        }
        log::info!(
            "track scene: {} vertices, {} triangles, {} batches",
            self.scene.vertices.len(),
            self.scene.triangle_count(),
            self.scene.batches.len()
        );
        Ok(())
    }

    /// Place a car mesh at `position`, facing `yaw` radians around +Y.
    pub fn spawn_car(
        &mut self,
        data: &GameData,
        name: &str,
        position: glam::Vec3,
        yaw: f32,
    ) -> Result<()> {
        let car = nfs4_assets::car::load(data, name)?;
        for (page, image) in &car.textures {
            match self
                .thrash
                .alloc_texture(image.width, image.height, &image.rgba)
            {
                Ok(tex) => {
                    self.textures.insert(format!("car:{page}"), tex);
                }
                Err(e) => log::warn!("car texture page {page} upload failed: {e}"),
            }
        }

        let model = glam::Mat4::from_rotation_y(yaw);
        // FCE vertices are centred on the model; lift the car so its lowest
        // vertex (the tyres) sits on the road surface.
        let lift = -car
            .fce
            .vertices
            .iter()
            .map(|v| v[1])
            .fold(f32::INFINITY, f32::min);
        let position = position + glam::Vec3::Y * lift;
        let mut added = 0usize;
        for tri in &car.fce.triangles {
            let key = format!("car:{}", tri.texture_page);
            if !self.textures.contains_key(&key) {
                continue;
            }
            let base = self.scene.vertices.len() as u32;
            for (i, &vi) in tri.v.iter().enumerate() {
                let p = model
                    .transform_point3(glam::Vec3::from_array(car.fce.vertices[vi as usize]))
                    + position;
                self.scene.vertices.push(SceneVertex {
                    position: p,
                    normal: glam::Vec3::Y,
                    // FCE UVs follow the D3D bottom-left convention; flip V to
                    // match our top-left TGA upload.
                    uv: [tri.uv[i][0], 1.0 - tri.uv[i][1]],
                    color: 0xFFFF_FFFF,
                });
            }
            if let Some(batch) = self.scene.batches.iter_mut().find(|b| b.texture == key) {
                batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
            } else {
                self.scene.batches.push(Batch {
                    texture: key,
                    indices: vec![base, base + 1, base + 2],
                });
            }
            added += 1;
        }
        log::info!("spawned car {name}: {added} triangles at {position:?}");
        Ok(())
    }

    /// Spawn `car` on the start line of the loaded track.
    pub fn spawn_car_at_start(&mut self, data: &GameData, car: &str) -> Result<()> {
        let (ref_pt, forward) = self
            .track_start
            .ok_or_else(|| anyhow::anyhow!("no track loaded"))?;
        let yaw = forward.x.atan2(forward.z);
        let position = ref_pt + forward * 4.0 + glam::Vec3::Y * 0.05;
        self.spawn_car(data, car, position, yaw)
    }

    /// Toggle the environment layers (YAML `render.sky` / `render.fog`).
    pub fn set_environment(&mut self, fog: bool, sky: bool) {
        self.fog_enabled = fog;
        self.sky_enabled = sky;
    }

    /// Queue a raw pixel blit for the next frame (tests `THRASH_writerect`).
    pub fn queue_write_rect(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect = Some((x, y, width, height, rgba));
    }

    pub fn request_capture(&mut self, path: impl Into<std::path::PathBuf>) {
        self.thrash.capture_frame(path);
    }

    pub fn run_seconds(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }
}

fn build_sky_image(
    w: usize,
    h: usize,
    env: &nfs4_assets::track::TrackEnv,
    sky: Option<&nfs4_assets::fsh::FshArchive>,
) -> Vec<u8> {
    let mut img = vec![255u8; w * h * 4];
    for y in 0..h {
        let t = y as f32 / (h - 1).max(1) as f32;
        for x in 0..w {
            let i = (y * w + x) * 4;
            for c in 0..3 {
                let a = env.sky_top[c] as f32;
                let b = env.sky_bottom[c] as f32;
                img[i + c] = (a + (b - a) * t) as u8;
            }
        }
    }
    let sx = w as f32 * (0.5 + env.sun_angle.sin() * 0.4);
    let sy = h as f32 * 0.12;
    let r = 70.0f32;
    for y in (sy - r) as i32..(sy + r) as i32 {
        for x in (sx - r) as i32..(sx + r) as i32 {
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                continue;
            }
            let d = (((x as f32 - sx).powi(2) + (y as f32 - sy).powi(2)).sqrt()) / r;
            if d >= 1.0 {
                continue;
            }
            let a = ((1.0 - d).powf(1.6) * 0.9).clamp(0.0, 1.0);
            blend_px(&mut img, w, x as usize, y as usize, env.sun_color, a);
        }
    }
    // NOTE: SKY.QFS CLD* entries are tileable cloud layers, not billboards;
    // naively stamping them looks wrong. They stay parsed (assets.sky) until
    // the original horizon/cloud composition is recovered from nfs4.exe.
    let _ = sky;
    // alpha channel stays 255: the sky is opaque.
    for px in img.chunks_exact_mut(4) {
        px[3] = 255;
    }
    img
}

fn blend_px(img: &mut [u8], w: usize, x: usize, y: usize, color: [u8; 3], alpha: f32) {
    let i = (y * w + x) * 4;
    for c in 0..3 {
        let dst = img[i + c] as f32;
        img[i + c] = (dst + (color[c] as f32 - dst) * alpha) as u8;
    }
}

fn make_checker_texture(w: u32, h: u32) -> Vec<u8> {
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let cell = ((x / 8) + (y / 8)) % 2 == 0;
            let line = x % 8 == 0 || y % 8 == 0;
            let (r, g, b) = if line {
                (40, 90, 160)
            } else if cell {
                (200, 200, 200)
            } else {
                (80, 80, 80)
            };
            let i = ((y * w + x) * 4) as usize;
            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = 255;
        }
    }
    data
}
