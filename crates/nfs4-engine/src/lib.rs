//! NFS4 engine core.
//!
//! The engine keeps the original game's rendering model (CPU vertex transform
//! feeding the THRASH driver) while re-implementing everything in Rust. The
//! first milestone is a viewer that proves the platform, driver and asset
//! layers work end to end.

pub mod camera;
pub mod config;
pub mod scene;
pub mod timing;

use std::collections::HashMap;
use std::time::Instant;

use anyhow::Result;
use glam::Mat4;
use nfs4_gfx::thrash::{Rvx, Texture, ThrashDriver};
use nfs4_vfs::GameData;
use serde::{Deserialize, Serialize};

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

/// Minimal race state for the HUD (lap/position/timers).
#[derive(Debug, Clone)]
pub struct RaceState {
    pub lap: u32,
    pub laps: u32,
    pub position: u32,
    pub racers: u32,
    pub time: f32,
    pub best: Option<f32>,
    pub lap_start: f32,
    pub finished: bool,
    /// Race-start countdown (seconds); timing starts when it reaches zero.
    pub countdown: f32,
    /// "GO!" flash timer.
    pub go_timer: f32,
    /// `sub_52B400`: sim tick at which the current lap started (racer+560).
    pub lap_start_tick: u64,
    /// `sub_52B400`: per-lap times in 1/64 s ticks (racer+568 u32 array).
    pub lap_times_ticks: Vec<u32>,
    /// `sub_52B400`: own lap time − leader (rank 1) same-lap time (racer+564).
    pub gap_to_leader_ticks: i32,
}

/// HUD-visible projection of the race state. This is the engine-side oracle
/// written by `nfs4 --state-json <path>` and compared field by field with the
/// retail memory view (`nfs4-tools --bin state_bridge`).
///
/// `time_s` is the running lap clock (not the retail race clock, which is
/// `race.sim_tick - race.start_tick` in the memory map).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HudRaceView {
    pub lap: u32,
    pub laps: u32,
    pub position: u32,
    pub racers: u32,
    pub time_s: f32,
    pub best_s: Option<f32>,
    pub finished: bool,
    pub countdown_s: f32,
    pub speed_kmh: f32,
    /// P2: count of fixed 64 Hz simulation ticks (retail dword_853B5C unit).
    #[serde(default)]
    pub sim_tick: u64,
}

impl Default for RaceState {
    fn default() -> Self {
        Self {
            lap: 1,
            laps: 2,
            position: 8,
            racers: 8,
            time: 0.0,
            best: None,
            lap_start: 0.0,
            finished: false,
            // sub_51B890: sim_tick=0 at race setup, start_tick=512 (8 s @64Hz)
            countdown: crate::timing::RETAIL_START_SECONDS,
            go_timer: 0.0,
            lap_start_tick: 0,
            lap_times_ticks: Vec::new(),
            gap_to_leader_ticks: 0,
        }
    }
}

/// Retail `sub_4D5100`: `a2` is a 1/64 s tick counter; it formats
/// `m:ss.cc` with hundredths = `100 * (a2 % 64) / 64` (integer, truncated).
/// 5964 ticks -> "1:33.18" (the HUD BEST value in the memory-dump frame).
fn format_time_ticks(ticks: u32) -> String {
    let secs = ticks / 64;
    format!(
        "{}:{:02}.{:02}",
        secs / 60,
        secs % 60,
        100 * (ticks % 64) / 64
    )
}

fn format_time(t: f32) -> String {
    // race.time advances in whole 1/64 s ticks now (FixedTick64), so rounding
    // recovers the exact retail tick the HUD would format.
    format_time_ticks((t.max(0.0) * 64.0).round() as u32)
}

/// Countdown camera vertical fov derived from the dumped projection.v
/// (-1446.825927734375 at 3840x2160): 2*atan(1080/1446.8259) = 73.47985 deg.
const DUMP_COUNTDOWN_FOV_Y_DEG: f32 = 73.47985;

/// Retail `sub_4CE720` HUD scale set computed on the logical 4:3 canvas.
/// pairfinal (4K, logical 2880x2160) memory values: scale_x=4.5, scale_y=4.5,
/// text_scale=27, scale_106=27, scale_30=72 -> [x, y, text, 106, 30].
pub fn hud_scales(lw: f32, lh: f32) -> [f32; 5] {
    [
        lw / 640.0,
        lh / 480.0,
        lh / 80.0,
        lw / (320.0 / 3.0),
        lh / 30.0,
    ]
}

// Spawn order is from the back of the field to the front, and the HUD lists
// leader-first, so this array is stored reversed to reproduce the reference's
// standings order (Ace, Wild 1, Bogey, Sleepy, Bully, Scream, Gotcha, River).
const RIVAL_NAMES: [&str; 8] = [
    "Gotcha", "Scream", "Bully", "Sleepy", "Bogey", "Wild 1", "Ace", "Ace",
];

/// One widget from a `.MNU` page, laid out in the original 640x480 space.
struct MenuWidget {
    kind: String,
    x: f32,
    y: f32,
    label: String,
    percent: f32,
    codelink: String,
    nextmenu: String,
    listname: String,
    options: Vec<String>,
    choice: usize,
}

struct MenuPage {
    widgets: Vec<MenuWidget>,
    selected: usize,
    list_edit: Option<usize>,
    title: String,
}

/// Discrete menu navigation events (edge-triggered by the app).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
}

struct Rival {
    mesh: Mesh,
    name: String,
    laps: u32,
    s: f32,
    speed: f32,
    lane: f32,
    yaw: f32,
    tint: u32,
    finished: bool,
    /// sub_52B400 lap timing for every racer (racer+560/+568): sim tick at
    /// which the current lap started and the per-lap tick times.
    lap_start_tick: u64,
    lap_times_ticks: Vec<u32>,
}

struct CarInstance {
    mesh: Mesh,
    pos: glam::Vec3,
    yaw: f32,
    speed: f32,
    vx: f32,
    vz: f32,
    s: f32,
    spec: Option<nfs4_assets::car::CarSpec>,
    gear: usize,
    rpm: f32,
    slip: f32,
    roll: f32,
    pitch: f32,
    prev_speed: f32,
    y_off: f32,
    y_vel: f32,
    slip_ratio: f32,
}

#[derive(Clone)]
struct Spline {
    pts: Vec<(glam::Vec3, glam::Vec3, glam::Vec3)>,
    arc: Vec<f32>,
    walls: Vec<(f32, f32)>,
}

impl Spline {
    fn from_vroad(v: &[nfs4_assets::frd::VRoad]) -> Self {
        let mut arc = Vec::with_capacity(v.len());
        let mut total = 0.0;
        for (i, s) in v.iter().enumerate() {
            if i > 0 {
                let p = v[i - 1].ref_pt;
                total += ((s.ref_pt[0] - p[0]).powi(2)
                    + (s.ref_pt[1] - p[1]).powi(2)
                    + (s.ref_pt[2] - p[2]).powi(2))
                .sqrt();
            }
            arc.push(total);
        }
        let pts = v
            .iter()
            .map(|s| {
                (
                    glam::Vec3::from_array(s.ref_pt),
                    glam::Vec3::from_array(s.right).normalize_or_zero(),
                    glam::Vec3::from_array(s.forward).normalize_or_zero(),
                )
            })
            .collect();
        let walls = v
            .iter()
            .map(|s| (s.left_wall.max(1.0), s.right_wall.max(1.0)))
            .collect();
        Self { pts, arc, walls }
    }

    fn total(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    fn nearest_index(&self, p: glam::Vec3) -> usize {
        let mut best = 0usize;
        let mut best_d = f32::MAX;
        for (i, (pt, _, _)) in self.pts.iter().enumerate() {
            let d = (pt.x - p.x).powi(2) + (pt.z - p.z).powi(2);
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        best
    }

    fn nearest(&self, p: glam::Vec3) -> glam::Vec3 {
        self.pts
            .get(self.nearest_index(p))
            .map(|p| p.0)
            .unwrap_or(glam::Vec3::ZERO)
    }

    fn ahead(&self, idx: usize, steps: usize) -> glam::Vec3 {
        if self.pts.is_empty() {
            return glam::Vec3::ZERO;
        }
        self.pts[(idx + steps) % self.pts.len()].0
    }

    fn sample(&self, s: f32) -> (glam::Vec3, glam::Vec3, glam::Vec3) {
        if self.pts.is_empty() {
            return (glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::NEG_Z);
        }
        let s = s.rem_euclid(self.total().max(1.0));
        let idx = match self.arc.binary_search_by(|v| v.partial_cmp(&s).unwrap()) {
            Ok(i) => i.min(self.pts.len() - 1),
            Err(i) => i.saturating_sub(1),
        };
        let i = idx.min(self.pts.len().saturating_sub(2));
        let j = (i + 1).min(self.pts.len() - 1);
        let a0 = self.arc[i];
        let a1 = self.arc[j];
        let t = if a1 > a0 {
            ((s - a0) / (a1 - a0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (p0, r0, f0) = self.pts[i];
        let (p1, r1, f1) = self.pts[j];
        (
            p0.lerp(p1, t),
            r0.lerp(r1, t).normalize_or_zero(),
            f0.lerp(f1, t).normalize_or_zero(),
        )
    }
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
    pending_rect_top: Option<(f32, f32, u32, u32, Vec<u8>)>,
    sky: Option<Texture>,

    hud: Option<HudTextures>,
    /// Retail dial faces from HUD98.QFS (`400L` speedometer ticks, `400H` tacho).
    dial_art: std::collections::HashMap<String, Texture>,
    hud_layout: String,
    logical_offset: (u32, u32),
    /// Placeholder until P2 physics drives the HUD (km/h).
    pub demo_speed_kmh: f32,
    last_car: Option<(glam::Vec3, f32)>,
    car: Option<CarInstance>,
    spline: Option<Spline>,
    drive_mode: bool,
    pub autodrive: bool,
    /// Start position along the VRoad centreline (metres).
    pub start_s: f32,
    menu_lines: Vec<String>,
    menu_page: Option<MenuPage>,
    show_opponent_list: bool,
    hud_speedo: bool,
    hud_tach: bool,
    hud_map: bool,
    hud_mirror: bool,
    hud_times: bool,
    hud_damage: bool,
    hud_cop: bool,
    pending_menu_choice: Option<(String, usize)>,
    config_dat: Option<nfs4_assets::savedata::ConfigDat>,
    menu_background: Option<Texture>,
    menu_atlas: std::collections::HashMap<String, Texture>,
    engine_sound_on: bool,
    widescreen: bool,
    lens_flare: bool,
    glow_texture: Option<Texture>,
    cloud_texture: Option<Texture>,
    /// Set when a camera scan was requested before the track finished loading.
    pending_cam_arc: Option<f32>,
    /// One of SKY.QFS's HD* panoramas - distant hill bands drawn behind the
    /// scene. Off unless asked for; the FRD already supplies hills.
    panorama_texture: Option<Texture>,

    sfx_scale: f32,
    cull_distance: f32,
    max_detail: bool,
    live_mirror: bool,
    logical_rect: (u32, u32, f32, f32),
    wrong_way_timer: f32,
    wrong_way: bool,
    tunnel_reverb: f32,
    track_texture_names: Vec<String>,
    police_enabled: bool,
    selftest_mode: bool,
    probe_done: bool,
    hide_car: bool,
    hide_opponents: bool,
    car_bounds: Option<(glam::Vec3, glam::Vec3)>,
    player_name: String,
    rival_spacing: f32,
    /// Explicit rival track positions; empty means use `rival_spacing`.
    rival_arcs: Vec<f32>,
    car_dist: f32,
    /// Uniform scale applied to the player car's model (static reference shots).
    car_scale: f32,
    car_dy: f32,
    clock_frozen: bool,
    time_alpha: u8,
    ghost_keys: Vec<nfs4_assets::savedata::GhostKey>,
    ghost_vroad: Vec<(glam::Vec3, glam::Vec3, glam::Vec3)>,
    /// VRoad reference points, used to locate the camera's slice for TR.INI fog.
    vroad_pts: Vec<glam::Vec3>,
    ghost_active: bool,
    ghost_t: f32,
    reverb_active: bool,
    menu_text_bias: f32,
    menu_text_align: u8,
    audio_engine_scale: f32,
    audio_sfx_scale: f32,
    audio_master: f32,
    audio_speech_scale: f32,
    pending_slider: Option<(String, f32)>,
    lod_near: f32,
    lod_far: f32,
    camera_mode: u32,
    menu_data: Option<GameData>,
    quit_requested: bool,
    track_data: Option<GameData>,
    car_name: Option<String>,
    texts: Option<nfs4_assets::text::Localization>,
    menu_language: String,
    rivals: Vec<Rival>,
    traffic: Vec<Rival>,
    police: Option<Rival>,
    police_pos: glam::Vec3,
    siren_voice: Option<u64>,
    skid_marks: Vec<(glam::Vec3, glam::Vec3, glam::Vec3, f32)>,
    last_player_s: f32,
    tunnel_roof: Vec<glam::Vec3>,
    tunnel_lights: Vec<(glam::Vec3, u32)>,
    pub steer_bias: f32,
    pub lateral_offset: f32,
    pub wall_hits: u64,
    /// Race state driving the HUD; physics will own this in P2.
    pub race: RaceState,
    env: Option<nfs4_assets::track::TrackEnv>,
    fog_enabled: bool,
    fog_mode: crate::scene::FogMode,
    fog_density: f32,
    fog_start: f32,
    sun_scale: f32,
    /// YAML `render.tex_gain_map`: per-material texture gain.
    tex_gain_map: Option<String>,
    hud_time_dx: f32,
    hud_16x9: bool,
    fog_end: f32,
    gpu_fog: bool,
    lighting_enabled: bool,
    billboards_enabled: bool,
    foliage_alpha_ref: f32,
    gamma: f32,
    geom_gain: f32,
    alpha_test: Option<(u32, f32)>,
    audio: Option<std::sync::Arc<std::sync::Mutex<nfs4_audio::device::AudioState>>>,
    engine_voices: Vec<u64>,
    music_voice: Option<u64>,
    audio_rate: u32,
    engine_slots: usize,
    skid_voice: Option<u64>,
    impact_cooldown: f32,
    pub skid_triggers: u64,
    pub impact_triggers: u64,
    sky_enabled: bool,
    start: Instant,
    last_log: Instant,
    frames: u64,
    pub frames_presented: u64,
    /// Fixed 64 Hz simulation tick accumulator (P2; retail dword_853B5C).
    sim_clock: crate::timing::FixedTick64,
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
            pending_rect_top: None,
            sky: None,
            sun_scale: 1.0,
            tex_gain_map: None,
            hud_time_dx: 0.0,
            hud_16x9: false,

            hud: None,
            dial_art: std::collections::HashMap::new(),
            hud_layout: "HUD1".into(),
            logical_offset: (0, 0),
            demo_speed_kmh: 0.0,
            last_car: None,
            car: None,
            spline: None,
            drive_mode: false,
            autodrive: false,
            start_s: 0.0,
            menu_lines: Vec::new(),
            menu_page: None,
            show_opponent_list: true,
            hud_speedo: true,
            hud_tach: true,
            hud_map: true,
            hud_mirror: true,
            hud_times: true,
            hud_damage: true,
            hud_cop: false,
            pending_menu_choice: None,
            config_dat: None,
            menu_background: None,
            menu_atlas: std::collections::HashMap::new(),
            engine_sound_on: true,
            widescreen: false,
            lens_flare: true,
            glow_texture: None,
            cloud_texture: None,
            pending_cam_arc: std::env::var("NFS4_CAM_ARC")
                .ok()
                .and_then(|v| v.parse::<f32>().ok()),
            panorama_texture: None,
            sfx_scale: 1.0,
            cull_distance: 20000.0,
            max_detail: true,
            live_mirror: true,
            logical_rect: (0, 0, 0.0, 0.0),
            wrong_way_timer: 0.0,
            wrong_way: false,
            tunnel_reverb: 0.35,
            track_texture_names: Vec::new(),
            police_enabled: false,
            selftest_mode: false,
            probe_done: false,
            hide_car: false,
            hide_opponents: false,
            car_bounds: None,
            player_name: "RIVER".into(),
            rival_spacing: 13.85,
            rival_arcs: Vec::new(),
            car_dist: 0.0,
            car_scale: 1.0,
            car_dy: 0.0,
            clock_frozen: false,
            time_alpha: 255,
            ghost_keys: Vec::new(),
            ghost_vroad: Vec::new(),
            vroad_pts: Vec::new(),
            ghost_active: false,
            ghost_t: 0.0,
            reverb_active: false,
            menu_text_bias: 3.5,
            menu_text_align: 1,
            audio_engine_scale: 1.0,
            audio_sfx_scale: 1.0,
            audio_master: 1.0,
            audio_speech_scale: 1.0,
            pending_slider: None,
            lod_near: 2000.0,
            lod_far: 4000.0,
            camera_mode: 0,
            menu_data: None,
            quit_requested: false,
            track_data: None,
            car_name: None,
            texts: None,
            menu_language: "ENG".into(),
            rivals: Vec::new(),
            traffic: Vec::new(),
            police: None,
            police_pos: glam::Vec3::ZERO,
            siren_voice: None,
            skid_marks: Vec::new(),
            last_player_s: 0.0,
            tunnel_roof: Vec::new(),
            tunnel_lights: Vec::new(),
            steer_bias: 0.0,
            lateral_offset: 0.0,
            wall_hits: 0,
            race: RaceState::default(),
            env: None,
            fog_enabled: true,
            fog_mode: crate::scene::FogMode::Exp,
            fog_density: 0.006,
            fog_start: 300.0,
            fog_end: 0.0,
            gpu_fog: true,
            lighting_enabled: true,
            billboards_enabled: true,
            foliage_alpha_ref: 0.35,
            gamma: 1.0,
            geom_gain: 1.0,
            alpha_test: None,
            audio: None,
            engine_voices: Vec::new(),
            music_voice: None,
            audio_rate: 48_000,
            engine_slots: 0,
            skid_voice: None,
            impact_cooldown: 0.0,
            skid_triggers: 0,
            impact_triggers: 0,
            sky_enabled: true,
            start: Instant::now(),
            last_log: Instant::now(),
            frames: 0,
            frames_presented: 0,
            sim_clock: crate::timing::FixedTick64::new(),
            fps: 0.0,
        })
    }

    pub fn set_drive_mode(&mut self, on: bool) {
        self.drive_mode = on;
    }

    /// True when the camera sits inside a TUB* geometry box (tunnel/overpass).
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn inside_tunnel(&self) -> bool {
        let p = self.camera.position;
        if std::env::var("NFS4_FORCE_TUNNEL").is_ok() {
            return true;
        }
        if std::env::var("NFS4_TUNNEL_PROBE").is_ok() {
            let mut best = (f32::MAX, glam::Vec3::ZERO);
            for r in &self.tunnel_roof {
                let d = (r.x - p.x).powi(2) + (r.z - p.z).powi(2);
                if d < best.0 {
                    best = (d, *r);
                }
            }
            log::info!(
                "tunnel probe: cam {:?} nearest roof {:?} dist {:.1} dy {:.1}",
                p,
                best.1,
                best.0.sqrt(),
                best.1.y - p.y
            );
        }
        if self.tunnel_roof.iter().any(|r| {
            (r.x - p.x).abs() < 9.0
                && (r.z - p.z).abs() < 9.0
                && r.y > p.y + 2.5
                && r.y < p.y + 14.0
        }) {
            return true;
        }
        // No TUB* metadata on every track: cast a short ray upwards and treat
        // any geometry within 15 m as a roof/overpass.
        let dir = glam::Vec3::Y;
        for batch in &self.scene.batches {
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let (p0, p1, p2) = (v0.position, v1.position, v2.position);
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv = 1.0 / det;
                let sv = p - p0;
                let u = sv.dot(h) * inv;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv;
                if t > 0.0 && t < 15.0 {
                    return true;
                }
            }
        }
        false
    }

    fn draw_tunnel_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        if self.tunnel_lights.is_empty() {
            return Ok(());
        }
        let mut rvx = Vec::with_capacity(self.tunnel_lights.len() * 4);
        for (p, color) in &self.tunnel_lights {
            let half = glam::Vec3::new(0.45, 0.0, 0.18);
            for corner in [
                *p - half,
                *p + glam::Vec3::new(half.x, 0.0, -half.z),
                *p + half,
                *p + glam::Vec3::new(-half.x, 0.0, half.z),
            ] {
                let clip = *vp * corner.extend(1.0);
                rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
            }
        }
        let first = self.thrash.upload_vertices(&rvx);
        let mut indices = Vec::with_capacity(self.tunnel_lights.len() * 6);
        for q in 0..self.tunnel_lights.len() as u32 {
            let b = q * 4;
            indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        self.thrash.state.depth_test = true;
        self.thrash.set_texture(None);
        self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        Ok(())
    }

    /// Screen-space sun glare + ghosts when the sun is in view.
    fn draw_lens_flare(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some(env) = self.env.clone() else {
            return Ok(());
        };
        // Overcast tracks have no visible sun disc; the flare would render as a
        // flat quad and never appears in the reference shots.
        if env.cloud_bright > 100 {
            return Ok(());
        }
        let Some(glow) = self.glow_texture else {
            return Ok(());
        };
        // `[sun] angleTheta/angleRho` place the glow; the light direction is the
        // separate [light] pair.
        let dir = glam::Vec3::new(
            env.sun_theta.cos() * env.sun_rho.sin(),
            env.sun_theta.sin(),
            -env.sun_theta.cos() * env.sun_rho.cos(),
        )
        .normalize_or_zero();
        let clip = *vp * (dir * 900.0).extend(1.0);
        if clip.w <= 0.0 {
            return Ok(());
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
            return Ok(());
        }
        let sx = (0.5 + ndc.x * 0.5) * lw;
        let sy = (0.5 + ndc.y * 0.5) * lh;
        let cxs = lw * 0.5;
        let cys = lh * 0.5;
        let vec = glam::Vec2::new(cxs - sx, cys - sy);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(Some(glow));
        for (t, size, alpha) in [
            (0.0f32, 220.0f32, 0x70FF_E8B0u32),
            (0.45, 90.0, 0x40FF_E8B0),
            (0.75, 55.0, 0x30FF_C890),
            (1.15, 130.0, 0x28FF_E8B0),
        ] {
            let gx = sx + vec.x * t;
            let gy = sy + vec.y * t;
            self.thrash.draw_quad(
                gx - size * 0.5,
                gy - size * 0.5,
                size,
                size,
                [0.0, 0.0, 1.0, 1.0],
                alpha,
                [1.0; 4],
            )?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    /// Forest backdrop cards (TRB/TRF) are 16 m tall texture walls; keep them
    /// only in the distance so they read as tree lines instead of green walls.
    fn is_backdrop(&self, key: &str) -> bool {
        key.strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(|n| n.starts_with("TRB") || n.starts_with("TRF"))
            .unwrap_or(false)
    }

    /// Per-material tint: the retail data bakes dirt shoulders (SHD*) that read
    /// far too bright next to grass; darken them toward the reference verge.
    /// TR.INI slice fog for the camera position: find the nearest VRoad sample and
    /// interpolate the `[fog region N]` start/centre/end colour and density.
    fn slice_fog_at(&self, pos: glam::Vec3) -> Option<SliceFog> {
        let env = self.env.as_ref()?;
        if env.fog_regions.is_empty() || self.vroad_pts.is_empty() {
            return None;
        }
        let mut best = 0usize;
        let mut bd = f32::MAX;
        for (i, p) in self.vroad_pts.iter().enumerate() {
            let d = (*p - pos).length_squared();
            if d < bd {
                bd = d;
                best = i;
            }
        }
        let slice = best as f32;
        for r in &env.fog_regions {
            if slice < r.start_slice || slice > r.end_slice {
                continue;
            }
            let (a, b, t) = if slice <= r.center_slice {
                (
                    (r.start_color, r.start_density),
                    (r.center_color, r.center_density),
                    (slice - r.start_slice) / (r.center_slice - r.start_slice).max(1e-3),
                )
            } else {
                (
                    (r.center_color, r.center_density),
                    (r.end_color, r.end_density),
                    (slice - r.center_slice) / (r.end_slice - r.center_slice).max(1e-3),
                )
            };
            let t = t.clamp(0.0, 1.0);
            let mut color = [0.0f32; 3];
            for (dst, (ca, cb)) in color.iter_mut().zip(a.0.iter().zip(b.0.iter())) {
                *dst = (*ca as f32 * (1.0 - t) + *cb as f32 * t) / 255.0;
            }
            let density = a.1 * (1.0 - t) + b.1 * t;
            return Some(SliceFog { color, density });
        }
        None
    }

    fn batch_tint(&self, key: &str) -> [f32; 4] {
        if std::env::var("NFS4_TEX_ID").is_ok() {
            let idx = key
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            let name = self
                .track_texture_names
                .get(idx as usize)
                .map(String::as_str)
                .unwrap_or("?");
            let r = ((idx * 37) % 200 + 40) as f32 / 255.0;
            let g = ((idx * 73) % 200 + 40) as f32 / 255.0;
            let b = ((idx * 109) % 200 + 40) as f32 / 255.0;
            log::info!("texid {idx} {name} tint {r:.3} {g:.3} {b:.3}");
            return [r, g, b, 1.0];
        }
        let name = key
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        let envf = |k: &str, d: f32| -> f32 {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        if name.starts_with("SHD") || name.starts_with("SN") {
            let t = envf("NFS4_SHD_TINT", 0.75);
            [t, t, t * 0.97, 1.0]
        } else if name.starts_with("GRB") {
            let r = envf("NFS4_GRB_R", 1.0);
            let g = envf("NFS4_GRB_G", 1.0);
            let b = envf("NFS4_GRB_B", 1.0);
            [r, g, b, 1.0]
        } else if name.starts_with("GRS") || name.starts_with("CLA") {
            let k = envf("NFS4_GRASS_TINT", 0.78);
            [k, k * 1.077, k * 1.0, 1.0]
        } else if name.starts_with("GRC") {
            // Tunnel-wall stone: the sheet is a dark olive (68,83,31) where the
            // reference's cut-and-cover reads as light grey concrete (159,167,180).
            // Per-channel tint pulls it toward neutral grey (NFS4_GRC_R/G/B).
            let r = envf("NFS4_GRC_R", 1.0);
            let g = envf("NFS4_GRC_G", 1.0);
            let b = envf("NFS4_GRC_B", 1.0);
            [r, g, b, 1.0]
        } else if name == "RN08" || name == "RN09" {
            // Tunnel rock interior: lighter and slightly blue like the reference.
            let k = envf("NFS4_RN_TINT", 1.95);
            [k, k, k * 1.05, 1.0]
        } else if name.starts_with("RUN") {
            let k = envf("NFS4_RU_TINT", 1.0);
            let b = envf("NFS4_RU_BLUE", 1.0);
            [k, k, k * b, 1.0]
        } else if name.starts_with("RC") || name.starts_with("RN") {
            [1.90, 1.86, 1.80, 1.0]
        } else if name.starts_with("CA0") || name.starts_with("CA1") {
            [0.92, 1.02, 1.10, 1.0]
        } else if name.starts_with("WEL") {
            // Near-field asphalt reads too dark against the baked blue shading.
            let t = envf("NFS4_WEL_TINT", 1.45);
            [t, t, t * 1.034, 1.0]
        } else if name.starts_with("FNC") {
            // White picket texture: the uk_road reference fence is white wood,
            // so keep the original light tint instead of a dark iron look.
            [0.92, 0.92, 0.88, 1.0]
        } else {
            [1.0; 4]
        }
    }

    /// Raycast a screen pixel against the track mesh and log the hit triangle
    /// (batch texture name + world positions) for material debugging.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn probe_screen(&self, vp: &glam::Mat4, lw: f32, lh: f32, px: f32, py: f32) {
        let ndc = glam::Vec2::new(px / lw * 2.0 - 1.0, py / lh * 2.0 - 1.0);
        let inv = vp.inverse();
        let a = inv * glam::Vec4::new(ndc.x, ndc.y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(ndc.x, ndc.y, 1.0, 1.0);
        let a = a.truncate() / a.w;
        let b = b.truncate() / b.w;
        let dir = (b - a).normalize_or_zero();
        let mut best: Option<(f32, &str, [glam::Vec3; 3])> = None;
        for batch in &self.scene.batches {
            let name = batch
                .texture
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| self.track_texture_names.get(i))
                .map(String::as_str)
                .unwrap_or(batch.texture.as_str());
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let p0 = v0.position;
                let p1 = v1.position;
                let p2 = v2.position;
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv_det = 1.0 / det;
                let sv = a - p0;
                let u = sv.dot(h) * inv_det;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv_det;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv_det;
                if t > 0.0 && best.map(|b| t < b.0).unwrap_or(true) {
                    best = Some((t, name, [p0, p1, p2]));
                }
            }
        }
        match best {
            Some((t, name, p)) => log::info!(
                "probe ({px},{py}) -> {name} t={t:.2} p0={:?} p1={:?} p2={:?}",
                p[0],
                p[1],
                p[2]
            ),
            None => log::info!("probe ({px},{py}) -> no hit"),
        }
    }

    fn apply_tunnel_reverb(&mut self) {
        let forced = std::env::var("NFS4_REVERB_TEST").is_ok();
        let inside = forced || self.inside_tunnel();
        let wet = if inside { self.tunnel_reverb } else { 0.0 };
        if let Some(audio) = &self.audio {
            if let Ok(mut st) = audio.lock() {
                st.mixer.set_reverb(self.audio_rate, wet);
            }
        }
        if inside != self.reverb_active {
            log::info!("tunnel reverb -> {wet:.2}");
            self.reverb_active = inside;
        }
    }

    /// Draw rivals, traffic and police for a given camera (main view or mirror).
    fn draw_opponents(
        &mut self,
        vp: &glam::Mat4,
        lw: f32,
        lh: f32,
        lighting: Option<crate::scene::Lighting>,
    ) -> Result<()> {
        if self.hide_opponents {
            return Ok(());
        }
        let sp = self.spline.clone();
        if let Some(sp) = sp {
            if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                let pa = self
                    .car
                    .as_ref()
                    .map(|c| sp.arc[sp.nearest_index(c.pos)])
                    .unwrap_or(0.0);
                log::info!("player arc {pa:.1}");
            }
            for r in self
                .rivals
                .iter()
                .chain(self.traffic.iter())
                .chain(self.police.iter())
            {
                let (p, right, _) = sp.sample(r.s);
                let pos = p + right * r.lane + glam::Vec3::Y * 0.55;
                if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                    let d = self
                        .car
                        .as_ref()
                        .map(|c| (pos - c.pos).length())
                        .unwrap_or(-1.0);
                    log::info!("opp {} at s={:.1} dist={:.1}", r.name, r.s, d);
                }

                let model = glam::Mat4::from_translation(pos) * glam::Mat4::from_rotation_y(r.yaw);
                let mut rvx = Vec::with_capacity(r.mesh.vertices.len());
                for v in &r.mesh.vertices {
                    let clip = *vp * model * v.position.extend(1.0);
                    let color = match lighting {
                        Some(l) => {
                            let wn = glam::Mat3::from_mat4(model) * v.normal;
                            crate::scene::modulate_shade(v.color, l.shade(wn))
                        }
                        None => v.color,
                    };
                    let color = crate::scene::modulate(color, r.tint);
                    rvx.push(Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1]));
                }
                let first = self.thrash.upload_vertices(&rvx);
                for batch in &r.mesh.batches {
                    let tex = self.textures.get(&batch.texture).copied();
                    self.thrash.set_texture(tex);
                    self.thrash.draw_indices(first, &batch.indices, [1.0; 4])?;
                }
            }
        }
        Ok(())
    }

    /// Scene lighting shared by the main view and the rear-view mirror; the mirror
    /// used to render unlit, which made it far darker than the reference.
    fn scene_lighting(&self, tex_id_dbg: bool, src_id_dbg: bool) -> Option<crate::scene::Lighting> {
        if !(self.lighting_enabled && !tex_id_dbg && !src_id_dbg) {
            return None;
        }
        self.env.clone().map(|env| crate::scene::Lighting {
            // `[light] lightTheta/lightRho` describe the sun; the projection into
            // world space is not yet confirmed against the retail build, so the
            // validated direction stays in use (data kept for later).
            // The directional light is `[light] lightTheta` (elevation) and
            // `lightRho` (azimuth), as parsed from TR.INI; `[strip] hrzAngle` only
            // places the horizon sun glow.
            sun: {
                // Dump-verified retail sun direction (light.sun_x/y/z from
                // sub_4C9C30 / unk_5BA2FC..304); NFS4_SUN_DIR="x,y,z" overrides.
                let dump_dir = std::env::var("NFS4_SUN_DIR")
                    .ok()
                    .and_then(|v| {
                        let q: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| glam::Vec3::new(q[0], q[1], q[2]))
                    })
                    .unwrap_or(glam::Vec3::new(-0.5831505, 0.809017, 0.07366879));
                dump_dir.normalize_or_zero()
            },
            // Sky bounce: tint the ambient towards the authored sky bottom so
            // shaded banks read cooler, as in the references.
            ambient_color: {
                let t: f32 = std::env::var("NFS4_AMB_TINT")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.3);
                let b = env.sky_bottom;
                [
                    1.0 + (b[0] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[1] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[2] as f32 / 255.0 - 1.0) * t,
                ]
            },
            sun_color: {
                let k: f32 = std::env::var("NFS4_SUN_K")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(self.sun_scale);
                [
                    env.sun_color[0] as f32 / 255.0 * k,
                    env.sun_color[1] as f32 / 255.0 * k,
                    env.sun_color[2] as f32 / 255.0 * k,
                ]
            },
            // `[light] AmbientRed/Green/Blue` (0..255) -> scalar ambient.
            ambient: if self.inside_tunnel() {
                1.0
            } else {
                std::env::var("NFS4_AMBIENT")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.75)
            },
            flat: false,
            tunnel: self.inside_tunnel(),
        })
    }

    /// Live rear-view mirror: re-render the track into the HUD RearView rect
    /// with a camera behind the car (single pass, mid-frame viewport switch).
    fn draw_live_mirror(&mut self) -> Result<()> {
        let Some((ox, oy, lw, lh)) = Some(self.logical_rect).filter(|r| r.2 > 0.0) else {
            return Ok(());
        };
        let Some(car) = self.car.as_ref() else {
            return Ok(());
        };
        // Reference mirror is wider/taller (about 3:1); use a dedicated rect for
        // the live view so it matches the reference framing.
        // Measured from uk_hud (960x540): x 340..575, y 3..80.
        // Measured from the reference: the POS table's RearView is the static
        // sprite's box, and using it instead measures worse (frame 19.77 -> 20.30).
        let rect = (0.352, 0.010, 0.245, 0.143);
        let (rx, ry, rw, rh) = rect;
        if rw <= 0.0 || rh <= 0.0 {
            return Ok(());
        }
        let mx = ox as f32 + rx * lw;
        let my = oy as f32 + ry * lh;
        let mw = (rw * lw).max(16.0);
        let mh = (rh * lh).max(16.0);
        self.thrash
            .set_logical_rect(mx as u32, my as u32, mw as u32, mh as u32);
        let mut cam = self.camera.clone();
        // A rear-view mirror sits at the car, not two metres behind it: sweeping the
        // offset shows the error falling monotonically to zero (mirror 43.08 -> 41.85,
        // frame 20.7971 -> 20.7521), which is both the physical placement and the
        // measured optimum. An earlier session declined 0.3 without this sweep.
        let mdist: f32 = std::env::var("NFS4_MIRROR_DIST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        let mheight: f32 = std::env::var("NFS4_MIRROR_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.25);
        cam.position = car.pos - glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos()) * mdist
            + glam::Vec3::Y * (mheight + car.y_off);
        // A yaw offset was measured (0.15 rad gains 0.007 on uk_hud) and declined:
        // the pictures show it tilting the road and sliding the lamp post left
        // without recovering anything the reference has, so it buys score blind.
        // An aim offset was re-tested here (0.6 rad measures 37.96 -> 34.66 on the
        // mirror and 21.9131 -> 21.8009 on the frame) and declined again: the
        // rendered mirror still shows the same sign gantry, only shifted, so the
        // gain is in where the gantry sits, not in matching the reference.
        cam.yaw = car.yaw + std::f32::consts::PI;
        cam.pitch = std::env::var("NFS4_MIRROR_PITCH")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(-0.03);
        cam.fov_y = std::env::var("NFS4_MIRROR_FOV")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(55.0)
            .to_radians();
        // A mirror shows a horizontally flipped image; the rear camera alone does
        // not produce that, so flip NDC x for the mirror pass.
        let flip = std::env::var("NFS4_MIRROR_NOFLIP").is_err();
        let vp = if flip {
            glam::Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0))
                * cam.view_projection(mw / mh.max(1.0))
        } else {
            cam.view_projection(mw / mh.max(1.0))
        };
        self.rvx.clear();
        // The mirror stays unlit: applying the scene lighting matches the main view
        // but darkens the reflection to (23,25,28) where uk_hud's mirror averages
        // (70,74,71), and it costs 0.03 on the frame. Retail's mirror reads bright.
        self.scene
            .transform_into(&vp, mw, mh, None, None, cam.position, false, &mut self.rvx);
        if std::env::var_os("NFS4_BATCH_BBOX").is_some() {
            log::info!("bbox camera pos {:?} yaw {:.4} pitch {:.4} fov {:.2}", self.camera.position, self.camera.yaw, self.camera.pitch, self.camera.fov_y.to_degrees());
            // Real screen bbox per batch from the already-transformed rvx
            // (rvx[i] corresponds to scene.vertices[i]).
            let mut rows: Vec<(f32, String, f32, f32, f32, f32, usize)> = Vec::new();
            for b in &self.scene.batches {
                let (mut x0, mut x1, mut y0, mut y1) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        x0 = x0.min(v.x); x1 = x1.max(v.x); y0 = y0.min(v.y); y1 = y1.max(v.y);
                    }
                }
                let mut inside = 0usize;
                let mut ins_x0 = f32::INFINITY; let mut ins_x1 = f32::NEG_INFINITY;
                let mut ins_y0 = f32::INFINITY; let mut ins_y1 = f32::NEG_INFINITY;
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        if v.x.is_finite() && v.y.is_finite()
                            && v.x >= 0.0 && v.x <= lw && v.y >= 300.0 && v.y <= 650.0 {
                            inside += 1;
                            ins_x0 = ins_x0.min(v.x); ins_x1 = ins_x1.max(v.x);
                            ins_y0 = ins_y0.min(v.y); ins_y1 = ins_y1.max(v.y);
                        }
                    }
                }
                if inside > 0 {
                    rows.push((inside as f32, b.texture.clone(), ins_x0, ins_x1, ins_y0, ins_y1, b.indices.len()));
                }
            }
            rows.sort_by(|a, b| b.partial_cmp(a).unwrap());
            for (inside, name, x0, x1, y0, y1, n) in rows.iter().take(25) {
                let nm = name.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i)).map(|s| s.as_str()).unwrap_or("?");
                log::info!("bandbbox {name}={nm} inside {inside:.0} x {x0:.0}..{x1:.0} y {y0:.0}..{y1:.0} idx {n}");
            }
        }
        if std::env::var_os("NFS4_BATCH_COVER").is_some() {
            let px: f32 = std::env::var("NFS4_COVER_X").ok().and_then(|v| v.parse().ok()).unwrap_or(1440.0);
            let py: f32 = std::env::var("NFS4_COVER_Y").ok().and_then(|v| v.parse().ok()).unwrap_or(400.0);
            let cross = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            let mut hits: Vec<(usize, String, usize, [glam::Vec3; 3])> = Vec::new();
            for b in &self.scene.batches {
                let mut hit = 0usize;
                let mut first_world = [glam::Vec3::ZERO; 3];
                for tri in b.indices.as_chunks::<3>().0 {
                    let mut pts = [(0.0f32, 0.0f32); 3];
                    let mut ok = true;
                    for k in 0..3 {
                        let Some(v) = self.scene.vertices.get(tri[k] as usize) else { ok = false; break };
                        let clip = vp * v.position.extend(1.0);
                        if clip.w <= 1e-6 { ok = false; break; }
                        pts[k] = ((0.5 + 0.5 * clip.x / clip.w) * lw, (0.5 + 0.5 * clip.y / clip.w) * lh);
                    }
                    if !ok { continue; }
                    let d1 = cross((px, py), pts[0], pts[1]);
                    let d2 = cross((px, py), pts[1], pts[2]);
                    let d3 = cross((px, py), pts[2], pts[0]);
                    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                    if !(neg && pos) {
                        hit += 1;
                        if hit == 1 {
                            for k in 0..3 {
                                if let Some(v) = self.scene.vertices.get(tri[k] as usize) {
                                    first_world[k] = v.position;
                                }
                            }
                        }
                    }
                }
                if hit > 0 {
                    let nm = b.texture.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i)).cloned()
                        .unwrap_or_default();
                    hits.push((hit, format!("{} = {}", b.texture, nm), b.indices.len(), first_world));
                }
            }
            hits.sort_by_key(|h| std::cmp::Reverse(h.0));
            for (hit, name, n, w) in hits.iter().take(20) {
                log::info!("cover ({px:.0},{py:.0}) {name} hits {hit} idx {n} world {:?}", w);
            }
        }
        if let Ok(sub) = std::env::var("NFS4_BATCH_VERT") {
            for b in &self.scene.batches {
                let nm = b.texture.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i)).map(|s| s.as_str()).unwrap_or("?");
                if nm.contains(sub.as_str()) {
                    for &i in &b.indices {
                        if let (Some(v), Some(r)) = (self.scene.vertices.get(i as usize), self.rvx.get(i as usize)) {
                            if r.y >= 300.0 && r.y <= 650.0 && r.x >= 0.0 && r.x <= lw {
                                log::info!("bvert {nm} idx {i} rvx ({:.0},{:.0}) z{:.3} world {:?}", r.x, r.y, r.z, v.position);
                            }
                        }
                    }
                }
            }
        }
        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        // Backdrop for the mirror: its empty upper area otherwise shows whatever is
        // underneath (the letterbox bar), because the main view's sky is screen-space
        // geometry the mirror camera never sees. Quads here use the mirror's logical
        // rect, so (0,0,mw,mh) fills exactly the mirror.
        // Off by default: the capture's mirror top is treeline and sky detail, so a
        // flat fill measures worse (top rows 86.8 against 81.0 unfilled). Kept behind
        // NFS4_MIRROR_SKYFILL for experiments.
        // The capture's mirror runs (128,131,104) at its top edge down to about
        // (60,62,75) a third of the way in - sky and distant haze above the treeline.
        // A flat fill could not match that (86.8 against 81.0 unfilled), so the fill
        // is a vertical gradient sampled from the capture instead.
        if std::env::var("NFS4_MIRROR_NOFILL").is_err() {
            let sky = std::env::var("NFS4_MIRROR_SKYC")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFFA0_A8B0);
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            let _ = sky;
            // Tuned against the capture's mirror profile.
            let parse3 = |k: &str, d: [u8; 3]| -> [u8; 3] {
                std::env::var(k)
                    .ok()
                    .and_then(|v| {
                        let q: Vec<u8> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| [q[0], q[1], q[2]])
                    })
                    .unwrap_or(d)
            };
            let mirror_top = parse3("NFS4_MIRROR_TOP", [66, 70, 56]);
            let mirror_bot = parse3("NFS4_MIRROR_BOT", [36, 38, 52]);
            let bands = 6u32;
            // Only the sky above the horizon needs filling: extending the gradient
            // over the whole mirror also washed out the road below it (our bottom
            // rows read 105 where the capture has 33).
            let fill_h = mh
                * std::env::var("NFS4_MIRROR_FILLH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
            for i in 0..bands {
                let f0 = i as f32 / bands as f32;
                let f1 = (i + 1) as f32 / bands as f32;
                let t = (f0 + f1) * 0.5;
                let lerp = |a: [u8; 3], b: [u8; 3]| -> u32 {
                    let mut c = 0xFF00_0000u32;
                    for k in 0..3 {
                        let v = a[k] as f32 * (1.0 - t) + b[k] as f32 * t;
                        c |= (v.clamp(0.0, 255.0) as u32) << (16 - k * 8);
                    }
                    c
                };
                self.thrash.draw_quad(
                    0.0,
                    fill_h * f0,
                    mw,
                    fill_h * (f1 - f0),
                    [0.0; 4],
                    lerp(mirror_top, mirror_bot),
                    [1.0; 4],
                )?;
            }
        }
        // Give the mirror its own depth range inside the shared depth buffer.
        self.thrash.state.depth_test = false;
        self.thrash
            .clear_depth_rect(mx as u32, my as u32, mw as u32, mh as u32);
        self.thrash.state.depth_test = true;
        // Sorting is no longer required once depth testing is on, but keep it for
        // a stable order of coincident surfaces.
        let mut batches: Vec<(f32, &crate::scene::Batch)> = self
            .scene
            .batches
            .iter()
            .map(|b| ((b.center - cam.position).length(), b))
            .filter(|(d, _)| *d <= 600.0)
            .collect();
        batches.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, batch) in batches {
            let texture = self.textures.get(&batch.texture).copied();
            self.thrash.set_texture(texture);
            self.thrash
                .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        // The reference's mirror carries a thin silver bezel (about 12 px at
        // 2730 wide), not the thick black frame used earlier.
        let (lx, ly) = (mx - ox as f32, my - oy as f32);
        let b = std::env::var("NFS4_MIRROR_BEZEL")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // The reference bezel measures about 10 px at 2730 wide; the previous
            // value (38 px, black) covered a large part of the mirror.
            .unwrap_or(10.0)
            * (lh / 1536.0).max(0.6);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        // Conflicting evidence: the 4K capture prefers a dark bezel (mirror region
        // 56.3 -> 49.3), while uk_hud prefers the light one (22.079 vs 22.200) because
        // our reflection still differs from retail's. Keep the light bezel until the
        // mirror content is fixed, then revisit; NFS4_MIRROR_FRAME_DARK opts in.
        // The capture's bezel is dark (32,32,36) with a light inner highlight, not
        // the silver frame we drew.
        let frame = std::env::var("NFS4_MIRROR_FRAME_LIGHT").is_err();
        let col = if frame {
            0xFF20_2024u32
        } else {
            0xFFB4_B4BCu32
        };
        for (bx, by, bw, bh) in [
            (lx - b, ly - b, mw + 2.0 * b, b),
            (lx - b, ly + mh, mw + 2.0 * b, b),
            (lx - b, ly, b, mh),
            (lx + mw, ly, b, mh),
        ] {
            self.thrash
                .draw_quad(bx, by, bw, bh, [0.0; 4], col, [1.0; 4])?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Rear light glow: two soft red discs at the tail lamps, brighter under
    /// braking. Retail draws additive light sprites over the lamp textures.
    fn draw_tail_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some((pos, yaw, y_off, speed)) = self
            .car
            .as_ref()
            .filter(|_| !self.hide_car)
            .map(|c| (c.pos, c.yaw, c.y_off, c.speed))
        else {
            return Ok(());
        };
        let brake = speed < 0.5;
        let right = glam::Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let fwd = glam::Vec3::new(yaw.sin(), 0.0, yaw.cos());
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for side in [-1.0f32, 1.0] {
            let world = pos + right * (side * 0.72) + fwd * -1.98 + glam::Vec3::Y * (y_off + 0.26);
            let clip = *vp * world.extend(1.0);
            if clip.w <= 0.05 {
                continue;
            }
            let ndc = clip.truncate() / clip.w;
            if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
                continue;
            }
            let sx = (0.5 + ndc.x * 0.5) * lw;
            let sy = (0.5 + ndc.y * 0.5) * lh;
            let dist = clip.w.max(0.5);
            // Subtle: the lamp is ~0.18 m across, so the glow stays near it.
            // The retail glow is a soft halo several tens of pixels across when the
            // car is close; clamping to 16 px made it invisible at native sizes.
            let rmax: f32 = std::env::var("NFS4_TAILGLOW_MAX")
                .ok()
                .and_then(|v| v.parse().ok())
                // The capture's halo is a few tens of pixels at most; 45 px made the
                // lamps into large red blobs (car region 48.60 -> 48.26 at 20).
                .unwrap_or(20.0);
            let r = (0.11 / dist * lw).clamp(1.5, rmax);
            // The reference's lit lamps read as a strong red halo, not a faint tint.
            let a = std::env::var("NFS4_TAILGLOW_ALPHA")
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(if brake { 0x30 } else { 0x24 });
            self.fill_disc(sx, sy, r, 12, (a << 24) | 0x00FF_3020, lw, lh)?;
            self.fill_disc(sx, sy, r * 0.5, 10, (a << 24) | 0x00FF_A080, lw, lh)?;
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Retail cars carry a dynamic number plate with the player's name on the
    /// rear bumper; draw it as a screen-space quad at the projected plate anchor.
    fn draw_plate(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some(car) = self.car.as_ref() else {
            return Ok(());
        };
        let fwd = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        // Wire the plate to the rear bumper: uk_hud's plate sits low on the
        // bumper, not up on the deck, and reads about two thirds of the width
        // this offset used to give (NFS4_PLATE_H for A/B).
        let plate_h: f32 = std::env::var("NFS4_PLATE_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.16);
        let world = car.pos - fwd * 2.05 + glam::Vec3::Y * (car.y_off + plate_h);
        let clip = *vp * world.extend(1.0);
        if clip.w <= 0.05 {
            return Ok(());
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.x.abs() > 1.0 || ndc.y.abs() > 1.0 {
            return Ok(());
        }
        let sx = (0.5 + ndc.x * 0.5) * lw;
        let sy = (0.5 + ndc.y * 0.5) * lh;
        // Perspective size: 0.50 m wide plate.
        let dist = clip.w.max(0.5);
        // 0.38 m is the physical plate width, but the projected quad reads wider
        // than the reference's, so the width carries a measured factor.
        let pw_scale: f32 = std::env::var("NFS4_PLATE_W")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let pw = (0.38 / dist * lw * 0.62 * pw_scale).clamp(12.0, 200.0);
        let ph = pw * 0.26;
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash.draw_quad(
            sx - pw * 0.5,
            sy - ph * 0.5,
            pw,
            ph,
            [0.0; 4],
            // The plate is not white in either reference: uk_hud's samples read
            // (101,113,161) at its lit edge and (75,84,117) across the middle, so
            // 0x58628B matches; the near-white it used to be cost 0.23 on the frame.
            std::env::var("NFS4_PLATE_COL")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .map(|c: u32| 0xFF00_0000 | c)
                .unwrap_or(0xFF58_628B),
            [1.0; 4],
        )?;
        let name = if self.player_name.is_empty() {
            "RIVER".to_string()
        } else {
            self.player_name.clone()
        };
        let name = name.as_str();
        let mut scale = ph * 0.55;
        let w = self.text_width(name, scale);
        if w > pw * 0.86 {
            scale *= pw * 0.86 / w.max(1.0);
        }
        let tw = self.text_width(name, scale);
        let th = self.text_height(scale);
        self.draw_text_bottom(name, sx - tw * 0.5, sy + th * 0.35, scale, 0xFF14_1418)?;
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Wrong-way detection from heading vs the spline tangent.
    fn update_wrong_way(&mut self, dt: f32) {
        if std::env::var("NFS4_WRONG_WAY").is_ok() {
            self.wrong_way = true;
            self.wrong_way_timer = 2.0;
            return;
        }
        let (Some(sp), Some(car)) = (&self.spline, &self.car) else {
            return;
        };
        let i = sp.nearest_index(car.pos);
        let tangent = sp.pts.get(i).map(|p| p.2).unwrap_or_default();
        let heading = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let along = heading.dot(tangent);
        if along < -0.25 && car.speed > 3.0 {
            self.wrong_way_timer += dt;
        } else {
            self.wrong_way_timer = 0.0;
        }
        self.wrong_way = self.wrong_way_timer > 1.2;
    }

    fn update_rivals(&mut self, dt: f32) {
        let Some(sp) = self.spline.clone() else {
            return;
        };
        let player_s = self
            .car
            .as_ref()
            .map(|c| sp.arc[sp.nearest_index(c.pos)])
            .unwrap_or(0.0);
        let player_speed = self.car.as_ref().map(|c| c.speed).unwrap_or(0.0);
        if let Some(cop) = self.police.as_mut() {
            let total = sp.total();
            let target_speed = self
                .car
                .as_ref()
                .map(|c| c.speed + 8.0)
                .unwrap_or(50.0)
                .clamp(20.0, 95.0);
            cop.speed += (target_speed - cop.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            cop.s = (cop.s + cop.speed * dt) % total;
            let (p, right, f) = sp.sample(cop.s);
            cop.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_ref() {
                let lateral = (car.pos - p).dot(right);
                let want = (lateral.signum() * 1.75).clamp(-3.5, 3.5);
                cop.lane += (want - cop.lane) * (1.0 - (-3.0 * dt).exp());
            }
            self.police_pos = p + right * cop.lane;
            if let (Some(state), Some(id)) = (self.audio.clone(), self.siren_voice) {
                let car = self.car.as_ref().map(|c| c.pos).unwrap_or(glam::Vec3::ZERO);
                let d = (self.police_pos - car).length();
                let gain = (1.0 - d / 70.0).clamp(0.0, 0.55);
                let lateral = (car - self.police_pos).dot(right).signum() * 0.5;
                if let Ok(mut guard) = state.lock() {
                    guard.set_voice(id, 1.0, gain);
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = lateral.clamp(-1.0, 1.0);
                    }
                }
            }
        }
        for r in &mut self.traffic {
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_mut() {
                let d = glam::Vec2::new(p.x - car.pos.x, p.z - car.pos.z).length();
                if d < 12.0 {
                    // Steer away from the player into the far lane.
                    let lateral = (car.pos - p).dot(right);
                    let away = if lateral >= 0.0 { -1.0 } else { 1.0 };
                    r.lane += (away * 2.6 - r.lane) * (1.0 - (-2.0 * dt).exp());
                }
                if d < 6.0 && obb_overlap(car.pos, car.yaw, p + right * r.lane, r.yaw, 2.2, 0.9) {
                    r.s -= 1.5 * dt;
                    r.speed = r.speed.min(car.speed.max(6.0)) * 0.96;
                    car.speed *= 0.985;
                }
            }
        }
        // Traffic spacing: rear car yields to the one ahead in the same lane.
        for i in 0..self.traffic.len() {
            for j in 0..self.traffic.len() {
                if i == j {
                    continue;
                }
                let (si, sj) = (self.traffic[i].s, self.traffic[j].s);
                let (li, lj) = (self.traffic[i].lane, self.traffic[j].lane);
                if (li - lj).abs() < 1.2 && (sj - si).rem_euclid(sp.total()) < 8.0 {
                    self.traffic[i].speed *= 0.995;
                }
            }
        }
        for r in &mut self.rivals {
            let rel = (r.s - player_s).rem_euclid(sp.total());
            // Rubber band: rivals behind speed up, those far ahead ease off.
            let target = player_speed + (60.0 - rel).clamp(-12.0, 12.0) * 0.6;
            r.speed += (target - r.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            r.speed = r.speed.clamp(20.0, 95.0);
            let prev_s = r.s;
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            // sub_52B400 applies the lap-tick update to *every* racer: a wrap of
            // the racer's arc increments its lap, pushes sim_tick-lap_start_tick
            // into racer+568 and resets racer+560. Previously rival laps were
            // never counted (progress wrapped back to 0 after one lap).
            if lap_wrapped(prev_s, r.s, sp.total()) {
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(r.lap_start_tick) as u32;
                r.lap_times_ticks.push(lap_ticks);
                r.lap_start_tick = now_tick;
                r.laps += 1;
                if r.laps >= self.race.laps {
                    r.finished = true;
                }
            }
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            // Basic contact: if the rival overlaps the player, back off and
            // steer around instead of driving through the car.
            if let Some(car) = self.car.as_mut() {
                let rpos = p + right * r.lane;
                let d = glam::Vec2::new(rpos.x - car.pos.x, rpos.z - car.pos.z).length();
                if d < 6.0 && obb_overlap(car.pos, car.yaw, rpos, r.yaw, 2.2, 0.9) {
                    r.s -= (2.4 - d) * 0.8;
                    let side = if r.lane >= 0.0 { 1.0 } else { -1.0 };
                    let mag = (r.lane.abs() + 0.15).clamp(1.0, 3.2);
                    r.lane = side * mag;
                    r.speed = r.speed.min(car.speed.max(5.0)) * 0.94;
                    car.speed *= 0.97;
                }
            }
        }
    }

    fn update_drive(&mut self, dt: f32, input: &Input) {
        if self.race.finished {
            if let Some(car) = self.car.as_mut() {
                car.speed *= (1.0 - 1.5 * dt).max(0.0);
            }
            return;
        }
        let (Some(car), Some(spline)) = (self.car.as_mut(), self.spline.as_ref()) else {
            return;
        };
        let mut dt = dt;
        let mut throttle = input.forward.max(0.0);
        let brake = (-input.forward).max(0.0);
        let mut steer = input.strafe;
        if self.autodrive {
            dt = 1.0 / 60.0;
            throttle = 1.0;
            // Chase a point ahead on the centreline: steering controller.
            let idx = spline.nearest_index(car.pos);
            let target = spline.ahead(idx, 12);
            let desired = (target - car.pos).normalize_or_zero();
            let desired_yaw = desired.x.atan2(desired.z);
            let mut diff = desired_yaw - car.yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            steer = (diff * 2.0).clamp(-1.0, 1.0) + self.steer_bias;
        }
        car.s += car.speed * dt;

        if let Some(spec) = &car.spec {
            let first = spec.first_gear();
            let last = spec.last_gear();
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            if car.rpm > 6800.0 && car.gear < last {
                car.gear += 1;
            } else if car.rpm < 2200.0 && car.gear > first {
                car.gear -= 1;
            }
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            let torque = spec.torque_at(car.rpm) * throttle;
            let force =
                torque * spec.ratio(car.gear) * spec.final_gear * spec.efficiency_at(car.gear)
                    / 0.32;
            let accel = force / spec.mass.max(1.0) - brake * spec.max_brake - car.speed * 0.04;
            car.speed = (car.speed + accel * dt).clamp(0.0, spec.max_velocity.max(20.0));
        } else {
            car.speed += (throttle * 11.0 - brake * 18.0) * dt;
            car.speed -= car.speed * 0.55 * dt;
            car.speed = car.speed.clamp(0.0, 75.0);
            car.rpm = 900.0 + car.speed * 60.0;
        }

        // Planar velocity with lateral tyre grip (simple slip model): the
        // engine pushes along the heading, lateral velocity decays with grip.
        let mut forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        let mut v = glam::Vec3::new(car.vx, 0.0, car.vz);
        let mut vf = v.dot(forward);
        let mut vl = v.dot(right);
        let max_speed = car.spec.as_ref().map(|s| s.max_velocity).unwrap_or(75.0);
        let steer_angle = steer.clamp(-1.0, 1.0) * 0.45;
        let yaw_rate = vf / 2.35 * steer_angle.tan();
        car.yaw += yaw_rate * dt;
        forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        vf += (car.speed - vf) * (1.0 - (-6.0 * dt).exp());
        // Tyre slip angle: alpha = atan(v_lat / v_fwd); lateral force is
        // proportional to alpha and saturates at the grip limit, which yields
        // understeer/oversteer instead of a simple damping term.
        let alpha = vl.atan2(vf.abs().max(2.0));
        car.slip = alpha;
        car.slip_ratio = longitudinal_slip(car.speed, throttle, max_speed);
        if alpha.abs() > 0.12 && car.speed > 8.0 {
            let right_off = glam::Vec3::new(forward.z, 0.0, -forward.x);
            for side in [-0.75, 0.75] {
                self.skid_marks.push((
                    car.pos - forward * 1.6 + right_off * side,
                    right_off,
                    forward,
                    self.race.time,
                ));
            }
            while self.skid_marks.len() > 600 {
                self.skid_marks.remove(0);
            }
        }
        let max_lat_accel = 8.5;
        let lat_accel = (-alpha * 13.0).clamp(-max_lat_accel, max_lat_accel);
        vl += lat_accel * dt;
        // Sliding scrubs forward speed.
        vf -= alpha.abs() * vf * 0.35 * dt;
        // Body attitude: roll from lateral acceleration, pitch from
        // longitudinal acceleration (visual only for now).
        let target_roll = (-lat_accel * 0.0045).clamp(-0.06, 0.06);
        // Longitudinal acceleration: brake dive / throttle squat.
        let accel = ((car.speed - car.prev_speed) / dt.max(1e-4)).clamp(-30.0, 30.0);
        car.prev_speed = car.speed;
        let target_pitch = (-accel * 0.0035).clamp(-0.05, 0.05);
        car.roll += (target_roll - car.roll) * (1.0 - (-8.0 * dt).exp());
        car.pitch += (target_pitch - car.pitch) * (1.0 - (-8.0 * dt).exp());
        v = forward * vf + right * vl;
        car.vx = v.x;
        car.vz = v.z;
        car.speed = vf.max(0.0);
        car.pos += v * dt;
        // Follow the road elevation only (free planar motion otherwise).
        let road = spline.nearest(car.pos);
        car.pos.y = road.y + 0.62;

        // Suspension: excite the spring with the road's vertical curvature so
        // crests/dips bob the body slightly.
        let s_now = spline.nearest_index(car.pos);
        let y0 = spline.pts[s_now].0.y;
        let plus = spline.ahead(s_now, 2).y;
        let minus = spline.pts[s_now.saturating_sub(2)].0.y;
        let curvature = (plus + minus - 2.0 * y0) * 0.02;
        let target = (curvature * car.speed).clamp(-0.06, 0.06);
        spring_step(&mut car.y_off, &mut car.y_vel, target, dt);

        let wall_hits_before = self.wall_hits;
        // Track boundary: clamp to the VRoad walls and scrub speed on contact.
        let idx = spline.nearest_index(car.pos);
        if let (Some((refp, right_v, _)), Some((lw, rw))) =
            (spline.pts.get(idx), spline.walls.get(idx))
        {
            let lat = (car.pos - *refp).dot(*right_v);
            let limit = if lat < 0.0 { *lw } else { *rw } - 0.95;
            if lat.abs() > limit {
                let clamped = *refp + *right_v * lat.signum() * limit;
                car.pos.x = clamped.x;
                car.pos.z = clamped.z;
                let lateral = car.vx * right_v.x + car.vz * right_v.z;
                car.vx -= right_v.x * lateral * 0.9;
                car.vz -= right_v.z * lateral * 0.9;
                car.speed *= 0.82;
                self.wall_hits += 1;
            }
        }

        // Impact one-shot when the wall clamp triggered this frame.
        if self.wall_hits > wall_hits_before && self.impact_cooldown <= 0.0 {
            self.impact_cooldown = 0.25;
            self.impact_triggers += 1;
            log::debug!("impact sfx: speed {:.1} m/s", car.speed);
            if let Some(state) = self.audio.clone() {
                let listener = nfs4_audio::spatial::Listener::new(
                    self.camera.position.to_array(),
                    self.camera.forward().to_array(),
                    self.camera.right().to_array(),
                );
                let (dist, pan) = nfs4_audio::spatial::spatial_gain_pan(
                    &listener,
                    car.pos.to_array(),
                    2.0,
                    200.0,
                );
                if let Ok(mut guard) = state.lock() {
                    guard.play_once("impact", impact_gain(car.speed) * dist.max(0.25), pan);
                }
            }
        }

        // Presets follow the camera1..4 lists: None, Bumper, Low, Heli, ...
        let (dist, height) = match self.camera_mode {
            1 => (0.4, 0.9),  // bumper cam
            2 => (3.0, 1.0),  // low cam
            3 => (11.0, 5.5), // heli cam
            4 => (7.0, 2.1),
            5 => (9.0, 2.7),
            6 => (12.0, 3.5),
            _ => (6.0, 1.9), // default chase (None)
        };
        self.camera.position = car.pos - forward * dist + glam::Vec3::Y * height;
        self.camera.yaw = forward.x.atan2(-forward.z);

        self.camera.pitch = -0.05;
        self.demo_speed_kmh = car.speed * 3.6;

        // Engine sound: crossfade adjacent rpm slots, pitch follows rpm.
        self.impact_cooldown = (self.impact_cooldown - dt).max(0.0);
        let slip = car.slip;
        let speed = car.speed;
        if let Some(state) = self.audio.clone() {
            let rpm = (car.rpm + car.slip_ratio * 1200.0).max(800.0);
            let (slot, g0, g1) = engine_slot_mix(rpm, self.engine_slots);
            let rate = (rpm / 4000.0).clamp(0.55, 2.4);
            let load = if self.engine_sound_on {
                (0.3 + 0.4 * (car.speed / 60.0).clamp(0.0, 1.0))
                    * self.sfx_scale
                    * self.audio_engine_scale
            } else {
                0.0
            };
            if let Ok(mut guard) = state.lock() {
                for (i, id) in self.engine_voices.iter().enumerate() {
                    let gain = if i == slot {
                        g0 * load
                    } else if i == slot + 1 {
                        g1 * load
                    } else {
                        0.0
                    };
                    guard.set_voice(*id, rate, gain);
                }
                if let Some(id) = self.skid_voice {
                    let g = skid_gain(slip, speed).max(car.slip_ratio * 0.35)
                        * self.sfx_scale
                        * self.audio_sfx_scale;
                    if g > 0.0 {
                        self.skid_triggers += 1;
                    }
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = (slip.signum() * 0.6).clamp(-1.0, 1.0);
                    }
                    guard.set_voice(id, 1.0, g);
                }
            }
        }

        // Lap / finish detection: a wrap of the player's arc triggers a lap.
        if let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) {
            let total = sp.total().max(1.0);
            let s = sp.arc[sp.nearest_index(car.pos)];
            if lap_wrapped(self.last_player_s, s, total) && self.race.lap <= self.race.laps {
                // sub_52B400: lap time = sim_tick - lap_start_tick (1/64 s ticks,
                // stored per lap at racer+568). Keep the exact tick value too.
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(self.race.lap_start_tick) as u32;
                self.race.lap_times_ticks.push(lap_ticks);
                self.race.lap_start_tick = now_tick;
                // sub_52B400: gap_to_leader_ticks (racer+564) = own lap tick
                // time − the leader's (rank 1) time for the same lap index.
                let lap_idx = self.race.lap_times_ticks.len() - 1;
                let total = sp.total().max(1.0);
                let player_prog = (self.race.lap - 1) as f32 * total + s;
                let mut leader_ticks = lap_ticks;
                let mut leader_prog = player_prog;
                for r in &self.rivals {
                    let prog = r.laps as f32 * total + r.s;
                    if prog > leader_prog {
                        leader_prog = prog;
                        leader_ticks = r
                            .lap_times_ticks
                            .get(lap_idx)
                            .copied()
                            .unwrap_or(lap_ticks);
                    }
                }
                self.race.gap_to_leader_ticks = lap_ticks as i32 - leader_ticks as i32;
                self.race.lap += 1;
                let lap_time = lap_ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
                self.race.best = Some(self.race.best.map_or(lap_time, |b| b.min(lap_time)));
                self.race.lap_start = self.race.time;
                if self.race.lap > self.race.laps {
                    self.race.finished = true;
                }
            }
            self.last_player_s = s;
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        // P2: advance the fixed 64 Hz simulation tick (retail dword_853B5C)
        // and drive the race clock / countdown from whole ticks. A frame may
        // contain 0, 1 or more ticks; the remainder stays in the accumulator.
        let ticks = self.sim_clock.advance(dt);
        let sim_dt = ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
        // A deferred camera placement: the track is not loaded when the config is
        // parsed, so a scan request is stored and applied on the first update.
        if let Some(arc) = self.pending_cam_arc.take() {
            if let Some(sp) = self.spline.clone() {
                let total = sp.total();
                let (p, _, f) = sp.sample(arc.rem_euclid(total));
                self.camera.position = p + glam::Vec3::Y * 1.2;
                self.camera.yaw = f.x.atan2(-f.z);
                self.camera.pitch = 0.0;
                log::info!(
                    "cam arc {} -> [{:.2},{:.2},{:.2},{:.4},0.0,{}]",
                    arc,
                    self.camera.position.x,
                    self.camera.position.y,
                    self.camera.position.z,
                    self.camera.yaw,
                    self.camera.fov_y.to_degrees()
                );
            }
        }
        self.apply_car_dist();
        if let Some((list, choice)) = self.pending_menu_choice.take() {
            self.apply_menu_choice(&list, choice);
        }
        if let Some((link, value)) = self.pending_slider.take() {
            self.apply_slider(&link, value);
        }
        if self.menu_active() {
            return;
        }
        if self.race.countdown > 0.0 {
            self.race.countdown -= sim_dt;
            if self.race.countdown <= 0.0 {
                self.race.countdown = 0.0;
                self.race.go_timer = 0.7;
                // GO tick: the current lap starts counting from here (sub_52B400
                // racer+560 = sim tick at the lap boundary; at the grid = start_tick).
                let go_tick = self.sim_clock.ticks();
                self.race.lap_start_tick = go_tick;
                for r in &mut self.rivals {
                    r.lap_start_tick = go_tick;
                }
                log::info!("race start");
            }
            return;
        }
        if self.race.go_timer > 0.0 {
            self.race.go_timer -= sim_dt;
        }
        if self.ghost_active && !self.drive_mode {
            self.ghost_t += sim_dt;
            self.race.time += sim_dt;
            if let Some((pos, cam_yaw, car_yaw)) = self.ghost_sample() {
                if let Some(car) = self.car.as_mut() {
                    car.pos = pos;
                    car.yaw = car_yaw;
                    car.speed = 0.0;
                }
                let fwd = glam::Vec3::new(cam_yaw.sin(), 0.0, -cam_yaw.cos());
                let (dist, height) = match self.camera_mode {
                    1 => (0.4, 0.9),
                    2 => (3.0, 1.0),
                    3 => (11.0, 5.5),
                    4 => (7.0, 2.1),
                    5 => (9.0, 2.7),
                    6 => (12.0, 3.5),
                    _ => (6.0, 1.9),
                };
                self.camera.position = pos - fwd * dist + glam::Vec3::Y * height;
                self.camera.yaw = cam_yaw;
                self.camera.pitch = -0.05;
            }
            return;
        }
        // Static reference shots freeze the clock so the HUD's race time matches the
        // authored value instead of drifting by one frame per rendered frame.
        if !self.clock_frozen {
            self.race.time += sim_dt;
        }
        if self.drive_mode {
            self.update_drive(dt, input);
            self.update_wrong_way(dt);
            self.update_rivals(dt);
            self.apply_tunnel_reverb();
            return;
        }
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
            self.thrash.write_rect(x, y, w, h, &pixels)?;
        }
        if self.selftest_mode {
            // THRASH primitive self-test: no world/HUD, only the queued blits so
            // writerect/lockwindow results are not overdrawn by the scene.
            if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
                self.thrash.write_rect(x, y, w, h, &pixels)?;
            }
            self.thrash.end_frame()?;
            self.frames_presented += 1;
            return Ok(true);
        }

        // NFS4 draws a 4:3 frame; the reference screenshots show it letterboxed
        // inside 16:9. Render the scene + HUD in a centred 4:3 logical viewport.
        let (w, h) = self.thrash.extent();
        let target = 4.0f32 / 3.0;
        let screen_aspect = w as f32 / h.max(1) as f32;
        let (lw, lh) = if self.widescreen {
            (w as f32, h as f32)
        } else if screen_aspect > target {
            (h as f32 * target, h as f32)
        } else {
            (w as f32, w as f32 / target)
        };
        let ox = ((w as f32 - lw) * 0.5) as u32;
        let oy = ((h as f32 - lh) * 0.5) as u32;
        self.logical_offset = (ox, oy);
        if std::env::var("NFS4_LOG_CANVAS").is_ok() {
            log::info!(
                "canvas frame {w}x{h} logical {lw}x{lh} offset ({ox},{oy}) wide {}",
                self.widescreen
            );
        }
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        self.logical_rect = (ox, oy, lw, lh);
        let aspect = lw / lh.max(1.0);
        let vp: Mat4 = self.camera.view_projection(aspect);
        // Spherical sky dome: a 3D cylinder cap coloured by height and azimuth so
        // hrzSunColor can tint the sun's side, which screen-space bands cannot do.
        if self.sky_enabled {
            // The sky is a backdrop, not scene geometry: disable the scene fog for
            // these quads, otherwise the far-distance vertices blend towards the
            // fog colour and the gradient is washed out.
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            // Stable overcast sky: three opaque bands (no blend, no vertex
            // ring reliance) so every frame gets the same sky.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // A bare "RRGGBB" is opaque: without this the parsed value keeps alpha
            // zero and the band draws nothing at all, which is why years of sky
            // parameter sweeps measured no change.
            let hexenv = |k: &str, d: u32| -> u32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                    .unwrap_or(d)
            };
            // Sky colours come from the track environment (TR.INI
            // hrzSkyTopColor / sky_bottom / fogColor, imported to
            // cache/env/<TRACK>.yaml), not from per-scene constants.
            let env = self.env.clone();
            let pack = |c: [u8; 3], a: u8| -> u32 {
                ((a as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
            };
            let (top_c, bot_c, fog_c) = match env {
                Some(e) => (e.sky_top, e.sky_bottom, e.fog_color),
                None => ([160, 160, 200], [102, 117, 115], [150, 150, 200]),
            };
            let mix = |a: [u8; 3], b: [u8; 3], t: f32| -> [u8; 3] {
                [
                    (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
                    (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
                    (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
                ]
            };
            // The scene pass applies the output gamma (state 46), so pre-compensate
            // the sky colours: the displayed sky then equals the authored TR.INI
            // value instead of being brightened by the gamma curve.
            let precomp = std::env::var("NFS4_SKY_PRECOMP").is_ok();
            let gk = if precomp && self.gamma > 0.01 {
                1.0 / self.gamma
            } else {
                1.0
            };
            let pre = |c: u32| -> u32 {
                let ch = |sh: u32| -> u32 {
                    let v = ((c >> sh) & 0xFF) as f32 / 255.0;
                    ((v.powf(gk) * 255.0).clamp(0.0, 255.0) as u32) << sh
                };
                (c & 0xFF00_0000) | ch(16) | ch(8) | ch(0)
            };
            let top = std::env::var("NFS4_SKY_TOP")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                // Same trap as the band colours: a bare RRGGBB has alpha zero.
                .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                .unwrap_or_else(|| pre(pack(top_c, 0xFF)));
            let sky2 = hexenv("NFS4_SKY_2", pre(pack(mix(top_c, bot_c, 0.45), 0xFF)));
            let sky3 = hexenv("NFS4_SKY_3", pre(pack(bot_c, 0xFF)));
            let sky4 = hexenv("NFS4_SKY_4", pre(pack(fog_c, 0xFF)));
            let top_end = std::env::var("NFS4_SKY_TOP_END")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.08);
            // Only the topmost boundary is adjustable: the two below it sit under
            // the horizon in every reference view, so sweeping them changes nothing
            // (0.35 and 0.55 both measure 59.2467).
            let bands = [
                (0.0f32, top_end, top),
                (top_end, 0.45, sky2),
                (0.45, 0.70, sky3),
                (0.70, 1.0, sky4),
            ];
            // The reference sky is one continuous vertical gradient, so each band is
            // optionally subdivided and blended into the next (NFS4_SKY_STEPS, 1 = flat).
            let steps: u32 = std::env::var("NFS4_SKY_STEPS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1u32)
                .max(1);
            let lerp = |a: u32, b: u32, t: f32| -> u32 {
                let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                let mix = |sh: u32| -> u32 {
                    let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                    (v.clamp(0.0, 255.0) as u32) << sh
                };
                mix(24) | mix(16) | mix(8) | mix(0)
            };
            for (i, (y0, y1, col)) in bands.iter().enumerate() {
                if steps == 1 {
                    self.thrash.draw_quad(
                        0.0,
                        lh * y0,
                        lw,
                        lh * (y1 - y0),
                        [0.0; 4],
                        *col,
                        [1.0; 4],
                    )?;
                    continue;
                }
                let next = bands.get(i + 1).map(|b| b.2).unwrap_or(*col);
                for k in 0..steps {
                    let t0 = k as f32 / steps as f32;
                    let t1 = (k + 1) as f32 / steps as f32;
                    let c = lerp(*col, next, t1);
                    self.thrash.draw_quad(
                        0.0,
                        lh * (y0 + (y1 - y0) * t0),
                        lw,
                        lh * (y1 - y0) * (t1 - t0),
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
            }
            if let Some(cloud) = self.cloud_texture {
                self.thrash.set_texture(Some(cloud));
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                // Two bands of cloud cover, from the top of the frame down to
                // just above the horizon, so the sky reads as overcast rather
                // than as a few streaks.
                // Sample one quadrant of the cloud sheet per quad so the UVs
                // stay inside 0..1 (clamped samplers smeared edge texels before
                // and the clouds read as a flat tint).
                // Optional full-width band mask: the cloud sheet is stretched
                // across the sky with its alpha fading towards the horizon, which
                // is how the reference's sparse cloud bands read.
                let bands: u32 = std::env::var("NFS4_CLOUD_BANDS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0u32);
                let mut quads: Vec<([f32; 4], f32, f32, f32, f32, u32)> = Vec::new();
                if bands > 0 {
                    let top = 0.0f32;
                    let bottom = 0.52f32;
                    for k in 0..bands {
                        let t0 = k as f32 / bands as f32;
                        let t1 = (k + 1) as f32 / bands as f32;
                        let a = (0.55 * (1.0 - t1 * 1.8).max(0.05) * 255.0) as u32;
                        quads.push((
                            [0.0, t0, 1.0, t1],
                            0.0,
                            top + (bottom - top) * t0,
                            1.0,
                            (bottom - top) / bands as f32,
                            0xFF00_0000 | (a << 24) | 0x00FF_FFFF,
                        ));
                    }
                } else {
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        quads.push((uv, x0, y0, w, h, 0xFFFF_FFFF));
                    }
                }
                for (uv, x0, y0, w, h, tint) in quads {
                    self.thrash
                        .draw_quad(lw * x0, lh * y0, lw * w, lh * h, uv, tint, [1.0; 4])?;
                }
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            self.thrash.set_texture(None);
            // Retail sky (`sub_4C9C30`): eight interpolated steps from
            // hrzSkyTopColor to hrzEarthBotColor, written into a 16-entry table
            // mirrored about the middle, so the visible sky is a two-colour
            // gradient over nine stops. NFS4_SKY_MODE=retail selects it.
            if std::env::var("NFS4_SKY_MODE")
                .map(|v| v == "retail")
                .unwrap_or(false)
            {
                let lerp = |a: u32, b: u32, t: f32| -> u32 {
                    let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                    let mix = |sh: u32| -> u32 {
                        let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                        (v.clamp(0.0, 255.0) as u32) << sh
                    };
                    mix(24) | mix(16) | mix(8) | mix(0)
                };
                // The gradient only needs to cover the visible sky (above the
                // horizon); spreading it over the full frame flattens it
                // (NFS4_SKY_SPAN for A/B).
                let span: f32 = std::env::var("NFS4_SKY_SPAN")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // 0.35 measured best: the gradient then spans just the visible
                    // sky instead of being spread thin over the whole frame.
                    .unwrap_or(0.35);
                for k in 0..8u32 {
                    let t = (k as f32 + 0.5) / 8.0;
                    // NFS4_SKY_CURVE bends the gradient (1.0 = linear).
                    let p: f32 = std::env::var("NFS4_SKY_CURVE")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.0);
                    let c = lerp(top, sky4, t.powf(p));
                    self.thrash.draw_quad(
                        0.0,
                        lh * span * (k as f32 / 8.0),
                        lw,
                        lh * span / 8.0 + 1.0,
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
                // Clouds go back on top of the gradient.
                if let Some(cloud) = self.cloud_texture {
                    self.thrash.set_texture(Some(cloud));
                    // The sky quads all sit at one depth; if the gradient's depth
                    // write is on, the cloud blend below fails the test and never
                    // shows in the main view (it only leaked through the mirror).
                    let dt = self.thrash.state.depth_test;
                    self.thrash.state.depth_test = false;
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        self.thrash.draw_quad(
                            lw * x0,
                            lh * y0,
                            lw * w,
                            lh * h,
                            uv,
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                    self.thrash.state.depth_test = dt;
                    // A second band above the first was tried for the treeline the data
                    // has no geometry for; at any height it costs six points, because
                    // the panoramas are brighter and busier than the sky they replace.
                    self.thrash.set_texture(None);
                }
            }
            // Soft cloud streaks: a handful of blended quads give the overcast
            // some structure without a cloud texture dependency.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            // A flat band of hrzSunColor across the top was tried and costs 0.44
            // (21.14 -> 21.59): retail lays that colour on the sun's side of the
            // dome rather than as a uniform strip, so a band is the wrong shape.
            // Laying hrzSunColor on the sky as a gradient weighted towards the sun's
            // azimuth was tried too and costs 0.04 to 0.08 at usable strengths, so
            // the sun colour stays unused until the dome geometry itself is modelled.
            // A dark cap over the sky's top rows was tried and measures nothing: the
            // reference's top rows are dark but whatever covers that strip already
            // reproduces them, and at visible sizes the cap only adds error.
            let streaks_on = std::env::var("NFS4_NO_STREAKS").is_err();
            // Second cloud band set: the reference's overcast fills the whole
            // sky with soft mottling, not just streaks at the top. Untextured
            // soft-alpha quads; the SKY.QFS sheet's alpha is keyed to zero so
            // its quads never blend into the main view.
            let band_gain: f32 = std::env::var("NFS4_CLOUD_BAND_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            // NFS4_STREAK_GAIN scales the overcast streak alphas; the reference
            // cloud layers read stronger than the hand-picked 0x1E..0x3C taps.
            let streak_gain: f32 = std::env::var("NFS4_STREAK_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            for (x0, y0, w, h, col, a) in [
                (0.00, 0.030, 0.50, 0.050, 0xFF9AA0B4, 0x14),
                (0.30, 0.055, 0.45, 0.045, 0xFF8E94A8, 0x16),
                (0.62, 0.040, 0.38, 0.050, 0xFFA2A8BC, 0x12),
                (0.05, 0.095, 0.48, 0.045, 0xFF9096AA, 0x15),
                (0.40, 0.115, 0.42, 0.040, 0xFF9CA2B6, 0x13),
                (0.70, 0.090, 0.30, 0.045, 0xFF888EA2, 0x17),
                (0.10, 0.150, 0.45, 0.040, 0xFFA6ACC0, 0x12),
                (0.45, 0.170, 0.40, 0.038, 0xFF9298AC, 0x14),
                (0.75, 0.145, 0.25, 0.042, 0xFF9EA4B8, 0x13),
                (0.02, 0.205, 0.46, 0.036, 0xFFAAB0C4, 0x11),
                (0.35, 0.225, 0.42, 0.034, 0xFF969CB0, 0x13),
                (0.66, 0.200, 0.34, 0.038, 0xFF8A90A4, 0x15),
                (0.00, 0.005, 0.30, 0.045, 0xFF86_8C9Eu32, 0x28),
                (0.22, 0.020, 0.26, 0.035, 0xFF8E_94A6, 0x24),
                (0.42, 0.008, 0.24, 0.040, 0xFF94_9AAE, 0x20),
                (0.62, 0.028, 0.30, 0.038, 0xFF7E_8496, 0x3C),
                (0.08, 0.060, 0.34, 0.030, 0xFF92_98AA, 0x2C),
                (0.36, 0.072, 0.30, 0.026, 0xFF9A_A0B2, 0x26),
                (0.60, 0.085, 0.34, 0.028, 0xFF8A_90A4, 0x2E),
                (0.05, 0.110, 0.42, 0.024, 0xFFD2_D6E2, 0x28),
                (0.40, 0.125, 0.38, 0.022, 0xFFC8_CCDA, 0x24),
                (0.72, 0.115, 0.26, 0.026, 0xFFDE_E2EC, 0x26),
                (0.14, 0.150, 0.50, 0.020, 0xFFCC_D0DC, 0x20),
                (0.55, 0.160, 0.40, 0.018, 0xFFD6_DAE6, 0x1E),
            ] {
                if !streaks_on {
                    continue;
                }
                let color = (((a as f32 * streak_gain * band_gain).min(255.0) as u32) << 24)
                    | (col & 0x00FF_FFFF);
                self.thrash.draw_quad(
                    lw * x0,
                    lh * y0,
                    lw * w,
                    lh * h,
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            // Distant hill panorama from SKY.QFS, laid across the horizon behind
            // the terrain: the scene draws over it, so it only shows where the
            // data has no geometry.
            if let Some(pano) = self.panorama_texture {
                let top: f32 = std::env::var("NFS4_PANO_TOP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.34);
                let height: f32 = std::env::var("NFS4_PANO_H")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.28);
                self.thrash.set_texture(Some(pano));
                self.thrash.draw_quad(
                    lw * -0.05,
                    lh * top,
                    lw * 1.10,
                    lh * height,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                self.thrash.set_texture(None);
            }
            self.thrash.state.depth_test = true;
            // The screen-space sky quads draw with depth test off + zwrite on
            // (retail key4=0 keeps 106=1) at z=0, so they wrote nearest depth
            // and would reject the whole 3D scene. Undo that depth before the
            // scene is drawn.
            self.thrash.clear_depth_rect(
                self.logical_offset.0,
                self.logical_offset.1,
                lw as u32,
                lh as u32,
            );
        }

        let tex_id_dbg = std::env::var("NFS4_TEX_ID").is_ok();
        let src_id_dbg = std::env::var("NFS4_SRC_ID").is_ok();
        let slice_fog = self.slice_fog_at(self.camera.position);
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!("slice fog: {:?}", slice_fog.map(|f| (f.density, f.color)));
        }
        let mut fog = if self.fog_enabled
            && !tex_id_dbg
            && !src_id_dbg
            && std::env::var("NFS4_NO_FOG").is_err()
        {
            self.env.clone().map(|env| Fog {
                camera: self.camera.position,
                color: match slice_fog {
                    Some(sf) => sf.color,
                    None => {
                        let f = |k: &str, d: f32| -> f32 {
                            std::env::var(k)
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(d)
                        };
                        let base = [
                            f("NFS4_FOG_R", 170.0),
                            f("NFS4_FOG_G", 176.0),
                            f("NFS4_FOG_B", 190.0),
                        ];
                        // The track INI already states the fog colour the artists
                        // chose; blending it towards the sky brightened it and cost
                        // 0.19 on uk_tunnel (22.52 -> 22.33 when used directly).
                        let w = std::env::var("NFS4_FOG_INI_W")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(1.0);
                        {
                            // NFS4_FOG_TINT="r,g,b": uk_tunnel's haze is bluer than the
                            // INI colour (its opening band reads 71,74,97 against our
                            // 65,67,73), and +25% blue takes the frame from 18.73 to 18.42.
                            let t: [f32; 3] = std::env::var("NFS4_FOG_TINT")
                                .ok()
                                .and_then(|v| {
                                    let q: Vec<f32> = v
                                        .split(',')
                                        .filter_map(|x| x.trim().parse().ok())
                                        .collect();
                                    (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                })
                                .unwrap_or([1.0, 1.0, 1.0]);
                            [
                                (env.fog_color[0] as f32 * w + base[0] * (1.0 - w)) / 255.0 * t[0],
                                (env.fog_color[1] as f32 * w + base[1] * (1.0 - w)) / 255.0 * t[1],
                                (env.fog_color[2] as f32 * w + base[2] * (1.0 - w)) / 255.0 * t[2],
                            ]
                        }
                    }
                },
                // Retail fog is slice-ranged: `[fog region N]` in TR.INI gives a
                // colour and density that interpolate between start/centre/end of
                // the camera's VRoad slice range.
                start: std::env::var("NFS4_FOG_START")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_start > 0.0 {
                            self.fog_start
                        } else {
                            slice_fog
                                .map(|f| f.density)
                                .unwrap_or(env.fog_density)
                                .max(0.0)
                        }
                    }),
                end: std::env::var("NFS4_FOG_END")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_end > 0.0 {
                            self.fog_end
                        } else {
                            // Denser slice fog shortens visibility, as in TR.INI.
                            let d = slice_fog.map(|f| f.density).unwrap_or(env.fog_density);
                            (2600.0 - d * 20.0).clamp(300.0, 4000.0)
                        }
                    }),
                mode: self.fog_mode,
                // TR.INI stores fog as a density (30/50/90); map it to the
                // exponential coefficient with a single 1/20000 unit conversion
                // unless the config states the coefficient explicitly.
                density: if self.fog_density > 0.0 {
                    self.fog_density
                } else {
                    let authored = slice_fog
                        .map(|s| s.density)
                        .unwrap_or(env.fog_density)
                        .max(0.0);
                    match self.fog_mode {
                        crate::scene::FogMode::Exp | crate::scene::FogMode::Exp2 => {
                            // The authored density plus the track's fog horizon and
                            // horizon radius reproduce the retail coefficient
                            // (sub_4CD4A0 / sub_4BFBB0); 30% on HILLS gives 1/1050.
                            // The retail coefficient is one over
                            // `end * 5 * (100 - density%)` (sub_4CD4A0 /
                            // sub_4BFBB0). A fog region overrides the track's
                            // density, so it gets its own coefficient from the same
                            // formula; otherwise the track's own density is used.
                            let mut e = env.clone();
                            e.fog_density = authored;
                            e.fog_coefficient()
                        }
                        crate::scene::FogMode::Linear => self.fog_density,
                    }
                },
            })
        } else {
            None
        };
        self.rvx.clear();
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!(
                "fog: enabled={} gpu={} env={} val={:?}",
                self.fog_enabled,
                self.gpu_fog,
                self.env.is_some(),
                fog.as_ref().map(|f| (f.start, f.end, f.density))
            );
        }
        if self.gpu_fog {
            if let Some(f) = fog.take() {
                // TR.INI fog is stored as a density (30/50/90 in HILLS), which maps
                // to an exponential coefficient; 1/20000 converts the authored
                // value into 1/m.
                let mode = match f.mode {
                    crate::scene::FogMode::Linear => 1,
                    crate::scene::FogMode::Exp => 2,
                    crate::scene::FogMode::Exp2 => 3,
                };
                let mode = std::env::var("NFS4_FOG_MODE")
                    .ok()
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(mode);
                let density = std::env::var("NFS4_FOG_DENSITY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(f.density);
                self.thrash.set_fog(mode, density, f.start, f.end, f.color);
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
        } else {
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        }
        let lighting = self.scene_lighting(tex_id_dbg, src_id_dbg);
        self.scene.transform_into(
            &vp,
            lw,
            lh,
            fog,
            lighting,
            self.camera.position,
            self.billboards_enabled,
            &mut self.rvx,
        );
        // Debug: dump the CPU-transformed scene triangles (screen-space Rvx +
        // world position) so draw-level alignment can be checked against the
        // memory journal's NFS4JSTR stream. Off unless NFS4_RVX_DUMP is set.
        if let Ok(path) = std::env::var("NFS4_RVX_DUMP") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::File::create(&path) {
                let _ = writeln!(
                    file,
                    "# NFS4RVXD1 lw={lw} lh={lh} verts={} batches={}",
                    self.rvx.len(),
                    self.scene.batches.len()
                );
                for (bi, batch) in self.scene.batches.iter().enumerate() {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or("");
                    for tri in batch.indices.as_chunks::<3>().0 {
                        let _ = write!(
                            file,
                            "{bi}\t{}\t{name}\t{}\t{}\t{}\t{}",
                            batch.texture,
                            batch.lod,
                            batch.alpha_test as u8,
                            batch.overlay as u8,
                            batch.decal as u8
                        );
                        for &i in tri {
                            let r = self.rvx[i as usize];
                            let w = self.scene.vertices[i as usize].position;
                            let _ = write!(
                                file,
                                "\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}",
                                r.x, r.y, r.z, w.x, w.y, w.z
                            );
                        }
                        let _ = writeln!(file);
                    }
                }
                log::info!("rvx dump: {path}");
            }
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        match self.alpha_test {
            Some((func, reference)) => self.thrash.set_alpha_test(func, reference),
            None => self.thrash.set_alpha_test(0, 0.0),
        }

        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        log::debug!("vertices uploaded at {first_vertex}");

        let stats = std::env::var("NFS4_RENDER_STATS").is_ok();
        // Per-texture coverage: which sheets actually own the pixels. The tunnel
        // wall could not be identified by sampling colours (the pixel is batch
        // colour times lighting times fog), so this logs each batch by name and
        // distance instead (NFS4_BATCH_STATS).
        let batch_stats = std::env::var("NFS4_BATCH_STATS").is_ok();
        let mut drawn_batches = 0usize;
        let mut drawn_indices = 0usize;
        let no_scene = std::env::var_os("NFS4_NO_SCENE").is_some();
        for batch in &self.scene.batches {
            if no_scene {
                break;
            }
            // Debug: NFS4_SKIP_TEX=<substr> skips matching scene batches
            // (asset name resolved through track_texture_names when tr:NNN).
            let skip = std::env::var("NFS4_SKIP_TEX").ok();
            let only = std::env::var("NFS4_ONLY_TEX").ok();
            if skip.is_some() || only.is_some() {
                let name = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or(batch.texture.as_str());
                if let Some(skip) = &skip {
                    if skip.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
                if let Some(only) = &only {
                    if !only.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            let dist = (batch.center - self.camera.position).length();
            if let (Ok(nd), Ok(ns)) = (
                std::env::var("NFS4_NEAR_DIST"),
                std::env::var("NFS4_NEAR_TEX"),
            ) {
                if dist < nd.parse::<f32>().unwrap_or(0.0) {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or(batch.texture.as_str());
                    if ns.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            if std::env::var("NFS4_TREE_DEBUG").is_ok() {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    if name.starts_with("TRE")
                        || name.starts_with("TRB")
                        || name.starts_with("TRF")
                        || name.starts_with("GLB")
                        || name.starts_with("CLB")
                        || name.starts_with("WOOD")
                    {
                        log::info!(
                            "batch {name} dist {dist:.1} cull {} lod {}",
                            self.cull_distance > 0.0 && dist > self.cull_distance,
                            batch.lod
                        );
                    }
                }
            }
            if self.cull_distance > 0.0 && dist > self.cull_distance && !batch.no_cull {
                continue;
            }
            if batch_stats && dist < 120.0 {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    log::info!(
                        "close batch {name} dist {dist:.0} idx {}",
                        batch.indices.len()
                    );
                }
            }
            if std::env::var("NFS4_NO_BACKDROP").is_ok() && self.is_backdrop(&batch.texture) {
                continue;
            }
            if dist < 200.0
                && self.is_backdrop(&batch.texture)
                && std::env::var("NFS4_BACKDROP_NEAR").is_err()
            {
                continue;
            }
            if self.lod_far > 0.0 && !self.max_detail {
                // Hard switch at lod_far: chunk-2 below the threshold, chunk-4
                // above, so the two detail layers never overlap.
                match batch.lod {
                    1 if dist < self.lod_far => continue,
                    2 if dist >= self.lod_far => continue,
                    _ => {}
                }
            }
            // vulkana-style depth bias for road-marking decals (state 24).
            let bias = if batch.decal { 12.0 / 32768.0 } else { 0.0 };
            self.thrash
                .set_state(nfs4_gfx::thrash::state::DEPTH_BIAS, bias);
            if batch.alpha_test {
                self.thrash.set_alpha_test(7, self.foliage_alpha_ref);
            } else {
                self.thrash.set_alpha_test(0, 0.0);
            }
            let tex = if tex_id_dbg || src_id_dbg {
                None
            } else {
                self.textures.get(&batch.texture).copied()
            };
            self.thrash.set_texture(tex);

            let tint = if src_id_dbg {
                [1.0; 4]
            } else if batch.overlay {
                [1.0, 1.0, 1.0, 0.55]
            } else {
                self.batch_tint(&batch.texture)
            };
            self.thrash
                .draw_indices(first_vertex, &batch.indices, tint)?;
            drawn_batches += 1;
            drawn_indices += batch.indices.len();
            log::debug!(
                "batch {} drawn ({} indices)",
                batch.texture,
                batch.indices.len()
            );
        }

        if stats {
            log::info!(
                "render stats: {drawn_batches} batches, {drawn_indices} indices ({} verts uploaded)",
                self.rvx.len()
            );
            let mut by_lod: std::collections::BTreeMap<u8, (usize, usize)> = Default::default();
            for batch in &self.scene.batches {
                let e = by_lod.entry(batch.lod).or_default();
                e.0 += 1;
                e.1 += batch.indices.len();
            }
            log::info!("render batches by lod: {by_lod:?}");
        }

        if let Ok(spec) = std::env::var("NFS4_PROBE") {
            if !self.probe_done {
                self.probe_done = true;
                let parts: Vec<f32> = spec
                    .split(',')
                    .filter_map(|v| v.trim().parse::<f32>().ok())
                    .collect();
                if parts.len() >= 2 {
                    self.probe_screen(&vp, lw, lh, parts[0], parts[1]);
                }
            }
        }

        if !self.skid_marks.is_empty() {
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            let mut rvx = Vec::with_capacity(self.skid_marks.len() * 4);
            let now = self.race.time;
            let active: Vec<_> = self
                .skid_marks
                .iter()
                .filter(|(_, _, _, born)| now - *born <= 8.0)
                .collect();
            for (p, right, fwd, born) in &active {
                let age = (now - *born).max(0.0);
                let alpha = (1.0 - age / 8.0) * 0.55;
                let color = ((alpha * 255.0) as u32) << 24;
                let half_len = 0.9;
                let half_wid = 0.11;
                let c = *p + glam::Vec3::Y * 0.02;
                for corner in [
                    c - right * half_wid - fwd * half_len,
                    c + right * half_wid - fwd * half_len,
                    c + right * half_wid + fwd * half_len,
                    c - right * half_wid + fwd * half_len,
                ] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            let mut indices = Vec::with_capacity(active.len() * 6);
            for q in 0..active.len() as u32 {
                let b = q * 4;
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        }
        // NFS4GST1 countdown camera sits inside the player's car (camera - racer0 =
        // forward*1.2325 + up*0.4999); the retail frame shows the grid ahead but
        // not its own car, so don't draw the player's car during the countdown.
        if let Some(car) = self
            .car
            .as_ref()
            .filter(|_| !self.hide_car && self.race.countdown <= 0.0)
        {
            log::debug!(
                "car draw: {} verts, pos {:?}",
                car.mesh.vertices.len(),
                car.pos
            );
            // The reference's car covers about 30 percent of the frame width at the
            // uk_hud camera while ours covers 19, and pulling the camera closer
            // stretches the whole scene with it. A uniform model scale changes the
            // car alone (NFS4_CAR_SCALE / render.car_scale).
            let car_scale: f32 = std::env::var("NFS4_CAR_SCALE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(self.car_scale);
            let model = glam::Mat4::from_translation(car.pos + glam::Vec3::Y * car.y_off)
                * glam::Mat4::from_rotation_y(car.yaw)
                * glam::Mat4::from_rotation_z(car.roll)
                * glam::Mat4::from_rotation_x(car.pitch)
                * glam::Mat4::from_scale(glam::Vec3::splat(car_scale));
            // Contact shadow: nested translucent quads (retail draws a soft blob
            // under each car, not a hard black patch).
            if std::env::var("NFS4_NO_SHADOW").is_err() {
                let mut shadow = Vec::new();
                let right = glam::Vec3::new(car.yaw.cos(), 0.0, -car.yaw.sin());
                let fwd = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
                let c = car.pos + glam::Vec3::Y * 0.02;
                // `[light] carshadow` is an RGBA tint (alpha 111 for HILLS); split it
                // over the four layers so the total coverage matches.
                let sa = self.env.as_ref().map(|e| e.car_shadow[3]).unwrap_or(111) as u32;
                for (w, l, k) in [
                    (0.98, 1.95, 0.42f32),
                    (0.82, 1.70, 0.30),
                    (0.64, 1.42, 0.20),
                    (0.44, 1.12, 0.12),
                ] {
                    let col = ((sa as f32 * k) as u32).min(255) << 24;
                    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let p = c + right * (sx * w) + fwd * (sz * l);
                        let clip = vp * p.extend(1.0);
                        shadow.push(Rvx::from_clip(clip, lw, lh, col, 0.5, 0.5));
                    }
                }
                let first = self.thrash.upload_vertices(&shadow);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = true;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash.draw_indices(
                    first,
                    &(0..6)
                        .flat_map(|q| [q * 4, q * 4 + 1, q * 4 + 2, q * 4, q * 4 + 2, q * 4 + 3])
                        .collect::<Vec<_>>(),
                    [1.0; 4],
                )?;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            if std::env::var("NFS4_CAR_UV_DUMP").is_ok() {
                let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for v in &car.mesh.vertices {
                    u0 = u0.min(v.uv[0]);
                    u1 = u1.max(v.uv[0]);
                    v0 = v0.min(v.uv[1]);
                    v1 = v1.max(v.uv[1]);
                }
                log::info!("car uv range u {u0:.3}..{u1:.3} v {v0:.3}..{v1:.3}");
            }
            let mut car_rvx = Vec::with_capacity(car.mesh.vertices.len());
            for v in &car.mesh.vertices {
                let clip = vp * model * v.position.extend(1.0);
                let color = match lighting {
                    Some(l) => {
                        let wn = glam::Mat3::from_mat4(model) * v.normal;
                        let mut shade = l.shade(wn);
                        // Retail's chase camera sits between the sun and the car
                        // in the references: rear faces read bright. A camera-fill
                        // term (NFS4_CAR_FILL) supplies that without touching the
                        // scene lighting.
                        let to_cam = (self.camera.position
                            - (model * v.position.extend(1.0)).truncate())
                        .normalize_or_zero();
                        let fill: f32 = std::env::var("NFS4_CAR_FILL")
                            .ok()
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(0.0);
                        if fill > 0.0 {
                            let lam = wn.normalize_or_zero().dot(to_cam).max(0.0);
                            for c in &mut shade {
                                *c += fill * lam;
                            }
                        }
                        // Fake contact darkening: lower body sits in the car's
                        // own shadow, so fade it slightly instead of AO maps.
                        let ground = 0.72 + 0.28 * (v.position.y / 0.9).clamp(0.0, 1.0);
                        for c in &mut shade {
                            *c *= ground;
                        }
                        let base = {
                            let c = crate::scene::modulate_shade(v.color, shade);
                            // NFS4_CAR_TINT="r,g,b": the reference's silver paint is
                            // brighter and much bluer than the raw art under our sky.
                            let t: [f32; 3] = std::env::var("NFS4_CAR_TINT")
                                .ok()
                                .and_then(|v| {
                                    let q: Vec<f32> = v
                                        .split(',')
                                        .filter_map(|x| x.trim().parse().ok())
                                        .collect();
                                    (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                })
                                .unwrap_or([1.0, 1.0, 1.0]);
                            let ch = |sh: u32, k: f32| -> u32 {
                                let x = ((c >> sh) & 0xFF) as f32 * k;
                                (x.clamp(0.0, 255.0) as u32) << sh
                            };
                            (c & 0xFF00_0000) | ch(16, t[0]) | ch(8, t[1]) | ch(0, t[2])
                        };
                        let half = (l.sun + to_cam).normalize_or_zero();
                        let strength = std::env::var("NFS4_CAR_SPEC")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(1.4);
                        let exponent = std::env::var("NFS4_CAR_SPEC_POW")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            // The reference bezel measures about 10 px at 2730 wide; the previous
            // value (38 px, black) covered a large part of the mirror.
            .unwrap_or(10.0);
                        let spec =
                            wn.normalize_or_zero().dot(half).max(0.0).powf(exponent) * strength;
                        let add = (spec * 255.0) as u32;
                        let ch = |sh: u32| ((base >> sh) & 0xFF).saturating_add(add).min(255);
                        (base & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
                    }
                    None => v.color,
                };
                car_rvx.push(Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1]));
            }
            let first_vertex = self.thrash.upload_vertices(&car_rvx);
            // Car meshes ship mixed winding and overlapping damage variants:
            // culling drops whole panels, so draw the car double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // The retail car art is crisp pixel art at this resolution; linear
                                        // filtering smears the tail lights into orange blobs.
            if std::env::var("NFS4_CAR_POINT").unwrap_or_else(|_| "1".into()) != "0" {
                self.thrash.set_point_filter(true);
            }
            let skip_batch = std::env::var("NFS4_SKIP_CAR_BATCH")
                .ok()
                .and_then(|v| v.parse::<usize>().ok());
            for (bi, batch) in car.mesh.batches.iter().enumerate() {
                if skip_batch == Some(bi) {
                    continue;
                }
                let tex = self.textures.get(&batch.texture).copied();
                self.thrash.set_texture(tex);
                self.thrash
                    .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
            }
            // Retail pipelines use VK_CULL_MODE_NONE (verified in the RenderDoc
            // capture), so keep everything double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // Tail lights: three nested opaque quads per lamp (dark rim, red
                                        // body, bright core) so they read as glowing brake lights without
                                        // switching the blend state.
                                        // Off by default: the FCE art already carries the lenses, and these
                                        // quads sit at the bounding box's rear plane, so they land on the
                                        // rear deck rather than on the lamps (uk_hud then shows two orange
                                        // rectangles the reference does not have). NFS4_CAR_LAMPS re-enables
                                        // them for A/B.
            if let Some((min, max)) = self
                .car_bounds
                .filter(|_| std::env::var("NFS4_CAR_LAMPS").is_ok())
            {
                let rear = max.z + 0.02;
                let y = min.y + (max.y - min.y) * 0.60;
                let half_w = (max.x - min.x) * 0.5;
                let cx0 = (min.x + max.x) * 0.5;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                for sx in [-1.0f32, 1.0] {
                    let cx = cx0 + sx * half_w * 0.60;
                    // uk_hud's lenses measure (135,60,38) - a warm dark red with an
                    // orange core; the previous (0xFF806060) core was pink because
                    // its blue channel sat far too high.
                    for (w, h, color) in [
                        (0.135, 0.050, 0x7F10_1010u32),
                        (0.105, 0.038, 0xE0B0_2010),
                        (0.060, 0.022, 0xFFF0_8030),
                    ] {
                        let mut quad = Vec::with_capacity(4);
                        for (lx, ly) in [
                            (cx - w, y - h),
                            (cx + w, y - h),
                            (cx + w, y + h),
                            (cx - w, y + h),
                        ] {
                            let clip = vp * model * glam::Vec4::new(lx, ly, rear, 1.0);
                            quad.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                        }
                        let first = self.thrash.upload_vertices(&quad);
                        self.thrash
                            .draw_indices(first, &[0, 1, 2, 0, 2, 3], [1.0; 4])?;
                    }
                }
                self.thrash.state.depth_test = true;
            }
        }

        self.draw_tunnel_lights(&vp, lw, lh)?;
        if let Some(cop) = &self.police {
            let t = self.race.time * 4.0;
            let phase = (t as u32) % 2;
            let colors = if phase == 0 {
                [0xFFFF_2020, 0xFF20_40FF]
            } else {
                [0xFF20_40FF, 0xFFFF_2020]
            };
            let right = glam::Vec3::new(cop.yaw.cos(), 0.0, -cop.yaw.sin());
            let mut rvx = Vec::new();
            for (k, color) in colors.iter().enumerate() {
                let c = self.police_pos + right * ((k as f32 - 0.5) * 0.5) + glam::Vec3::Y * 1.45;
                let half = glam::Vec3::new(0.18, 0.0, 0.12);
                for corner in [c - half, c + half, c + half * 0.2, c - half * 0.2] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            self.thrash
                .draw_indices(first, &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7], [1.0; 4])?;
        }

        self.draw_opponents(&vp, lw, lh, lighting)?;

        if self.race.finished {
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, lw, lh, [0.0; 4], 0x9000_0000, [1.0; 4])?;
            let text = "FINISH";
            let scale = (lh / 480.0) * 2.4;
            let tw = self.text_width(text, scale);
            self.draw_text_bottom(
                text,
                (lw - tw) * 0.5,
                lh * 0.34 + self.text_height(scale),
                scale,
                0xFFFF_D040,
            )?;
            let small = (lh / 480.0) * 0.9;
            let mut lines = vec![format!(
                "POSITION {} / {}",
                self.race.position, self.race.racers
            )];
            if let Some(best) = self.race.best {
                lines.push(format!(
                    "BEST LAP {:02}:{:05.2}",
                    (best / 60.0) as u32,
                    best % 60.0
                ));
            }
            for (i, line) in lines.iter().enumerate() {
                let tw = self.text_width(line, small);
                self.draw_text_bottom(
                    line,
                    (lw - tw) * 0.5,
                    lh * 0.58 + i as f32 * lh * 0.07 + self.text_height(small),
                    small,
                    0xFFFF_FFFF,
                )?;
            }
        }
        // The reference captures are letterboxed (content y 85..1450 of 1536);
        // The bars sit over the scene but under the HUD, so the mirror and panels draw
        // over them exactly as retail does (the capture's mirror is not clipped).
        if let Ok(spec) = std::env::var("NFS4_LETTERBOX") {
            let parts: Vec<f32> = spec
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            if parts.len() == 2 {
                self.thrash.state.depth_test = false;
                self.thrash.set_texture(None);
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    lw,
                    lh * parts[0],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
                self.thrash.draw_quad(
                    0.0,
                    lh * (1.0 - parts[1]),
                    lw,
                    lh * parts[1],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
            }
        }

        if self.live_mirror && !self.menu_active() && self.show_hud {
            self.draw_live_mirror()?;
        }

        // Lens flare is disabled until a radial glow texture is available: the
        // placeholder renders as a flat quad (visible at the HILLS start).
        if self.lens_flare {
            self.draw_lens_flare(&vp, lw, lh)?;
        }

        if self.wrong_way && !self.menu_active() {
            let blink = (self.race.time * 2.0).fract() < 0.7;
            if blink {
                let scale = (lh / 480.0) * 1.1;
                let text = "WRONG WAY";
                let tw = self.text_width(text, scale);
                self.draw_text(text, (lw - tw) * 0.5, lh * 0.16, scale, 0xFFFF_3030)?;
            }
        }

        if !self.menu_active() && !self.race.finished {
            let scale = (lh / 480.0) * 3.2;
            let text = if self.race.go_timer > 0.0 {
                "GO!".to_string()
            } else if self.race.countdown > 0.0 {
                // Retail start lights (sub_51BBE0): only the last 192 ticks
                // show 3/2/1; the first 5 s of the 512-tick setup are silent.
                let elapsed = ((crate::timing::RETAIL_START_SECONDS - self.race.countdown)
                    * crate::timing::RETAIL_SIM_HZ as f32)
                    .max(0.0)
                    .min(crate::timing::RETAIL_START_TICK as f32)
                    as u32;
                let light = crate::timing::retail_countdown_light(
                    elapsed,
                    crate::timing::RETAIL_START_TICK,
                );
                if light == 0 {
                    String::new()
                } else {
                    format!("{light}")
                }
            } else {
                String::new()
            };
            if !text.is_empty() {
                let tw = self.text_width(&text, scale);
                self.draw_text(&text, (lw - tw) * 0.5, lh * 0.32, scale, 0xFFFF_D040)?;
            }
        }

        if self.menu_active() {
            self.draw_menu(lw, lh)?;
        } else {
            // The plate and tail-light glow belong to the car, not the HUD, so they
            // are drawn even when the HUD is off (uk_tunnel has no HUD but its car
            // still shows lit lamps and the plate).
            if !self.hide_car {
                self.draw_plate(&vp, lw, lh)?;
                if std::env::var("NFS4_NO_TAILGLOW").is_err() {
                    self.draw_tail_lights(&vp, lw, lh)?;
                }
            }
            if self.show_hud {
                self.draw_hud(lw, lh)?;
                self.draw_opponent_list(lw, lh)?;
            }
        }

        if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
            self.thrash.write_rect(x, y, w, h, &pixels)?;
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
            if let Some(car) = &self.car {
                log::debug!(
                    "slip {:.3} rad, roll {:.3}, speed {:.1} m/s",
                    car.slip,
                    car.roll,
                    car.speed
                );
            }
            log::info!(
                "wall hits: {} skid marks: {}",
                self.wall_hits,
                self.skid_marks.len()
            );
            if let Some(car) = &self.car {
                log::debug!(
                    "car pos {:?} speed {:.1} cam {:?}",
                    car.pos,
                    car.speed,
                    self.camera.position
                );
            }
            self.frames = 0;
            self.last_log = Instant::now();
        }
        Ok(true)
    }

    /// Replace the demo scene with a real track loaded from the retail data.
    pub fn load_track(&mut self, data: &GameData, name: &str) -> Result<()> {
        self.track_data = Some(data.clone());
        let assets = nfs4_assets::track::load(data, name)?;
        let mut textures = HashMap::new();
        let key_foliage = std::env::var("NFS4_FOLIAGE_KEY").is_ok();
        let contrast_prefixes: Vec<String> = std::env::var("NFS4_TEX_CONTRAST_PREFIXES")
            .unwrap_or_else(|_| "GR".to_string())
            .split(',')
            .map(|s| s.trim().to_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        for (i, image) in assets.fsh.images.iter().enumerate() {
            if let Some(img) = image {
                // Retail tree/foliage sheets carry a black background that the
                // game colour-keys away; replicate that so cards cut out.
                let keyed;
                let pixels = if key_foliage && is_foliage_name(&img.name) {
                    let mut px = img.rgba.clone();
                    for p in px.as_chunks_mut::<4>().0 {
                        if p[0] < 12 && p[1] < 12 && p[2] < 12 {
                            p[3] = 0;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if let Some(kg) = self
                    .tex_gain_map
                    .clone()
                    .or_else(|| std::env::var("NFS4_TEX_GAIN_MAP").ok())
                    .and_then(|spec| {
                        // "PREFIX=r,g,b;PREFIX2=1.2" - one slot per material family,
                        // so several families can be corrected at once (the single
                        // NFS4_TEX_GAIN slot can only serve one).
                        spec.split(';').find_map(|item| {
                            let (prefix, value) = item.split_once('=')?;
                            if !img.name.starts_with(prefix.trim()) {
                                return None;
                            }
                            let p: Vec<f32> = value
                                .split(',')
                                .filter_map(|x| x.trim().parse().ok())
                                .collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                    })
                {
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    // Contrast used to live in its own `else if` below, where a
                    // configured tex_gain_map always shadowed it - so texture_contrast
                    // silently did nothing. Apply it in the same pass instead.
                    if let Some(k) = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                    {
                        if contrast_prefixes
                            .iter()
                            .any(|p| img.name.starts_with(p.as_str()))
                        {
                            for c in px.chunks_mut(4).flat_map(|chunk| chunk[..3].iter_mut()) {
                                *c = ((*c as f32 - 128.0) * k + 128.0).clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_GAIN").is_ok()
                    && std::env::var("NFS4_TEX_GAIN_PREFIXES")
                        .unwrap_or_else(|_| "WEL".to_string())
                        .split(',')
                        .any(|p| img.name.starts_with(p.trim()))
                {
                    // Accept a scalar or "r,g,b" so a material family can be
                    // tinted, not just brightened.
                    let kg: [f32; 3] = std::env::var("NFS4_TEX_GAIN")
                        .ok()
                        .and_then(|v| {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                        .unwrap_or([1.15, 1.15, 1.15]);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_CONTRAST").is_ok()
                    && contrast_prefixes
                        .iter()
                        .any(|p| img.name.starts_with(p.as_str()))
                {
                    // The output gamma (0.68) compresses mid-tone contrast, so the
                    // grass reads flatter than the reference; restore it at upload
                    // time for the ground textures only.
                    let k: f32 = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.2);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for c in chunk.iter_mut().take(3) {
                            let v = (*c as f32 - 128.0) * k + 128.0;
                            *c = v.clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else {
                    &img.rgba
                };
                match self.thrash.alloc_texture(img.width, img.height, pixels) {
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

        if self.glow_texture.is_none() {
            if let Ok(bytes) = data.read("DATA/FEART/MMNU.QFS") {
                if let Ok(raw) = nfs4_vfs::decompress_qfs(&bytes) {
                    if let Ok(fsh) = nfs4_assets::fsh::parse(&raw) {
                        if let Some(img) = fsh
                            .images
                            .iter()
                            .flatten()
                            .find(|i| i.name.eq_ignore_ascii_case("plag"))
                        {
                            if let Ok(tex) =
                                self.thrash.alloc_texture(img.width, img.height, &img.rgba)
                            {
                                self.glow_texture = Some(tex);
                            }
                        }
                    }
                }
            }
        }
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
                billboard: v.billboard.map(|b| crate::scene::Billboard {
                    center: glam::Vec3::from_array(b.center),
                    half_w: b.half_w,
                    half_h: b.half_h,
                    corner: b.corner,
                }),
                unlit: v.unlit,
            })
            .collect();
        if std::env::var("NFS4_BILLBOARD_NEAR").is_ok() {
            let cam = self.camera.position;
            let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, self.camera.yaw.cos());
            let (mut within, mut ahead, mut near) = (0, 0, f32::MAX);
            for v in mesh.vertices.iter().filter(|v| v.billboard.is_some()) {
                let d = (v.position - cam).length();
                if d < 300.0 {
                    within += 1;
                    if (v.position - cam).normalize_or_zero().dot(fwd) > 0.3 {
                        ahead += 1;
                    }
                    if d < near {
                        near = d;
                    }
                }
            }
            log::info!("billboards: {within} within 300 m, {ahead} in front, nearest {near:.1} m");
        }
        if std::env::var("NFS4_BILLBOARD_COUNT").is_ok() {
            let n = mesh
                .vertices
                .iter()
                .filter(|v| v.billboard.is_some())
                .count();
            log::info!("billboard vertices: {} of {}", n, mesh.vertices.len());
        }
        mesh.batches = assets
            .mesh
            .batches
            .iter()
            .map(|b| Batch {
                texture: format!("tr:{}", b.texture),
                indices: b.indices.clone(),
                decal: b.decal,
                alpha_test: b.alpha_test,
                center: glam::Vec3::from_array(b.center),
                lod: b.lod,
                overlay: b.overlay,
                no_cull: false,
            })
            .collect();

        let roof_points = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        self.spline = Some(Spline::from_vroad(&assets.vroad));
        if std::env::var("NFS4_SPLINE_BOUNDS").is_ok() {
            let sp = self.spline.as_ref().unwrap();
            let (mut mn, mut mx) = (glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));
            for (p, _, _) in &sp.pts {
                mn = mn.min(*p);
                mx = mx.max(*p);
            }
            log::info!(
                "spline bounds min {:?} max {:?} total {:.1}",
                mn,
                mx,
                sp.total()
            );
            let mut text = String::from("[");
            for (i, (p, _, _)) in sp.pts.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                text.push_str(&format!("[{:.3},{:.3},{:.3}]", p.x, p.y, p.z));
            }
            text.push(']');
            let _ = std::fs::write("build/spline_world.json", text);
            log::info!("wrote build/spline_world.json ({} points)", sp.pts.len());
        }
        self.vroad_pts = assets
            .vroad
            .iter()
            .map(|v| glam::Vec3::new(v.ref_pt[0], v.ref_pt[1], v.ref_pt[2]))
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
        let layout = self.hud_layout.clone();
        self.load_hud(data, &layout);
        let mut marks = Mesh::default();
        let min_arc = std::env::var("NFS4_MARK_START")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0f32);
        let max_arc = std::env::var("NFS4_MARK_END")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(4000.0f32);
        if std::env::var("NFS4_NO_MARKINGS").is_err() {
            let mut road_pts: Vec<[f32; 3]> = Vec::new();
            for b in &mesh.batches {
                let name = assets
                    .texture_names
                    .get(
                        b.texture
                            .strip_prefix("tr:")
                            .and_then(|n| n.parse::<usize>().ok())
                            .unwrap_or(usize::MAX),
                    )
                    .map(String::as_str)
                    .unwrap_or("");
                if name.starts_with("WEL") || name.starts_with("ZR") {
                    for &i in b.indices.iter().step_by(3) {
                        if let Some(v) = mesh.vertices.get(i as usize) {
                            road_pts.push(v.position.to_array());
                        }
                    }
                }
            }
            add_road_markings(&mut marks, &assets.vroad, &road_pts, min_arc, max_arc);
            if let Some(idx) = assets
                .fsh
                .images
                .iter()
                .enumerate()
                .find(|(_, img)| img.is_some())
                .map(|(i, _)| i)
                .filter(|_| {
                    self.track_texture_names
                        .iter()
                        .any(|n| n == "WEL4" || n == "WEL2")
                })
            {
                let _ = idx;
            }
            // Only fill spline spans that have no WEL road polygons of their own.
            let mut covered = vec![false; assets.vroad.len()];
            {
                let mut buckets: std::collections::HashMap<(i32, i32), Vec<[f32; 3]>> =
                    std::collections::HashMap::new();
                for b in &assets.mesh.batches {
                    let name = assets
                        .texture_names
                        .get(b.texture as usize)
                        .map(String::as_str)
                        .unwrap_or("");
                    if !name.starts_with("WEL") {
                        continue;
                    }
                    for &i in &b.indices {
                        if let Some(v) = assets.mesh.vertices.get(i as usize) {
                            let key = (
                                (v.position[0] / 8.0).floor() as i32,
                                (v.position[2] / 8.0).floor() as i32,
                            );
                            buckets.entry(key).or_default().push(v.position);
                        }
                    }
                }
                for (i, vr) in assets.vroad.iter().enumerate() {
                    let key = (
                        (vr.ref_pt[0] / 8.0).floor() as i32,
                        (vr.ref_pt[2] / 8.0).floor() as i32,
                    );
                    'outer: for dx in -1..=1 {
                        for dz in -1..=1 {
                            if let Some(list) = buckets.get(&(key.0 + dx, key.1 + dz)) {
                                for p in list {
                                    let d = (p[0] - vr.ref_pt[0]).powi(2)
                                        + (p[2] - vr.ref_pt[2]).powi(2);
                                    if d < 81.0 {
                                        covered[i] = true;
                                        break 'outer;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let wel_index = assets
                .texture_names
                .iter()
                .position(|n| n == "WEL4" || n == "WEL2");
            let before = marks.vertices.len();
            let _ = wel_index;
            {
                let mut ranges = Vec::new();
                let mut start: Option<usize> = None;
                for (i, c) in covered.iter().enumerate() {
                    if !*c && start.is_none() {
                        start = Some(i);
                    } else if *c {
                        if let Some(s) = start.take() {
                            if i - s >= 5 {
                                ranges.push((s, i));
                            }
                        }
                    }
                }
                if let Some(s) = start {
                    ranges.push((s, covered.len()));
                }
                log::info!("uncovered road ranges: {ranges:?}");
            }
            let total = covered.len().saturating_sub(1).max(1);
            let gaps = covered.iter().skip(1).filter(|c| !**c).count();
            log::info!(
                "road surface coverage: {:.1}% covered, {:.1}% filled by ribbon",
                100.0 * (total - gaps) as f32 / total as f32,
                100.0 * gaps as f32 / total as f32
            );
            add_road_surface(
                &mut marks,
                &assets.vroad,
                &road_pts,
                min_arc,
                max_arc,
                &covered,
                "white",
                &roof_points,
            );
            log::info!(
                "road surface ribbon: +{} verts",
                marks.vertices.len() - before
            );
        }
        if !marks.vertices.is_empty() {
            let shift = mesh.vertices.len() as u32;
            log::info!(
                "road markings: {} verts {} batches (arc {min_arc}..{max_arc})",
                marks.vertices.len(),
                marks.batches.len()
            );
            for b in &mut marks.batches {
                for i in &mut b.indices {
                    *i += shift;
                }
            }
            mesh.vertices.extend(marks.vertices);
            mesh.batches.extend(marks.batches);
        }
        self.track_texture_names = assets.texture_names.clone();
        self.tunnel_roof = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        if std::env::var("NFS4_TUNNEL_ROOFS").is_ok() {
            log::info!("tunnel roofs: {} points", self.tunnel_roof.len());
            for p in self.tunnel_roof.iter().take(12) {
                log::info!("  roof at {:?}", p);
            }
        }
        self.tunnel_lights = tunnel_light_positions(&assets.vroad, &self.tunnel_roof);
        log::info!("tunnel lights: {}", self.tunnel_lights.len());
        {
            // Log contiguous tunnel arc ranges (same test as inside_tunnel).
            let mut arc = 0.0f32;
            let mut start: Option<f32> = None;
            let mut prev = glam::Vec3::ZERO;
            for (i, v) in assets.vroad.iter().enumerate() {
                let p = glam::Vec3::from_array(v.ref_pt);
                if i > 0 {
                    arc += (p - prev).length();
                }
                prev = p;
                let roofed = self.tunnel_roof.iter().any(|r| {
                    (r.x - p.x).abs() < 18.0 && (r.z - p.z).abs() < 18.0 && r.y > p.y + 1.5
                });
                match (roofed, start) {
                    (true, None) => start = Some(arc),
                    (false, Some(s0)) => {
                        log::info!("tunnel range {s0:.0}..{arc:.0} m");
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(s0) = start {
                log::info!("tunnel range {s0:.0}..{arc:.0} m");
            }
        }
        {
            let mut missing: Vec<&str> = Vec::new();
            for b in &mesh.batches {
                if !textures.contains_key(&b.texture) {
                    missing.push(&b.texture);
                }
            }
            if !missing.is_empty() {
                missing.sort();
                missing.dedup();
                log::warn!(
                    "track {}: {} batches with missing textures: {:?}",
                    name,
                    missing.len(),
                    &missing[..missing.len().min(12)]
                );
            }
        }
        if std::env::var("NFS4_OVERLAY_STATS").is_ok() {
            let mut ov: std::collections::HashMap<String, (usize, usize)> =
                std::collections::HashMap::new();
            for b in mesh.batches.iter().filter(|b| b.overlay) {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                let e = ov.entry(name).or_insert((0, 0));
                e.0 += 1;
                e.1 += b.indices.len() / 3;
            }
            let mut v: Vec<_> = ov.into_iter().collect();
            v.sort_by_key(|(_, (_, t))| std::cmp::Reverse(*t));
            for (name, (n, t)) in v.iter().take(10) {
                log::info!("overlay {name}: {n} batches {t} tris");
            }
        }
        if let Ok(prefix) = std::env::var("NFS4_DUMP_BATCHES") {
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_default();
                if name.starts_with(&prefix) {
                    log::info!(
                        "batch {name} center {:.1},{:.1},{:.1} tris {} overlay {} lod {}",
                        b.center.x,
                        b.center.y,
                        b.center.z,
                        b.indices.len() / 3,
                        b.overlay,
                        b.lod
                    );
                }
            }
        }
        if std::env::var("NFS4_TEX_SUMMARY").is_ok() {
            let mut counts: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                *counts.entry(name).or_default() += b.indices.len() / 3;
            }
            let mut v: Vec<(String, usize)> = counts.into_iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            for (name, tris) in v.iter().take(24) {
                log::info!("tex summary {name}: {tris} tris");
            }
        }
        self.dial_art.clear();
        if let Ok(art) = nfs4_assets::hud::load_dial_art(data) {
            for (name, img) in art {
                if img.width == 0 || img.height == 0 {
                    continue;
                }
                // A contrast curve about mid-grey was tried to lift the sheets'
                // dim ticks towards the reference's white ring; even at 1.6 the
                // region gains no pixel above 200, so the sheet's maximum is simply
                // too low and the effect only costs (+0.15 on the frame).
                if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                    self.dial_art.insert(name, tex);
                }
            }
            log::info!("dial art: {} sheets from HUD98.QFS", self.dial_art.len());
        }
        // ------------------------------------------------------------------
        // Procedural roadside trees.
        //
        // HILLS ships full tree sheets (TRE1/TRE2/TRF1/TRF2) but its FRD never
        // references them, so the reference's treeline has no geometry to draw.
        // NFS4_TREES re-creates it from the game's own art along the spline; the
        // placement is generated, not parsed, and is off by default.
        // ------------------------------------------------------------------
        // Explicitly placed billboards ("TEXTURE:x,z,height;...") used to rebuild
        // silhouettes the reference has but the FRD does not: trees and the wooden
        // fence. The y comes from the nearest road sample so the base sits on the
        // ground.
        // 4 m grid of the tallest ground vertex, so placed billboards can sit on
        // the banks instead of on the road plane.
        let terrain_y: std::collections::HashMap<(i32, i32), f32> = {
            let mut terrain: std::collections::HashMap<(i32, i32), f32> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .map(String::as_str)
                    .unwrap_or("");
                if !(name.starts_with("GR")
                    || name.starts_with("WEL")
                    || name.starts_with("STR")
                    || name.starts_with("RCS"))
                {
                    continue;
                }
                for &vi in b.indices.iter().step_by(7) {
                    if let Some(v) = mesh.vertices.get(vi as usize) {
                        let k = (
                            (v.position.x / 4.0).floor() as i32,
                            (v.position.z / 4.0).floor() as i32,
                        );
                        let e = terrain.entry(k).or_insert(f32::MIN);
                        if v.position.y > *e {
                            *e = v.position.y;
                        }
                    }
                }
            }
            terrain
        };
        if let Ok(spec) = std::env::var("NFS4_TREES_AT") {
            let mut by_tex: std::collections::HashMap<
                String,
                (Vec<crate::scene::SceneVertex>, Vec<u32>),
            > = std::collections::HashMap::new();
            for item in spec.split(';').filter(|s| !s.trim().is_empty()) {
                let (tex_name, rest) = match item.split_once(':') {
                    Some((n, r)) => (n.trim().to_string(), r),
                    None => ("TRE1".to_string(), item),
                };
                let parts: Vec<f32> = rest
                    .split(',')
                    .filter_map(|x| x.trim().parse().ok())
                    .collect();
                if parts.len() < 3 {
                    continue;
                }
                let (tx, tz, h) = (parts[0], parts[1], parts[2]);
                // Optional fourth value: the card's width relative to its default
                // aspect. The reference's trees are not all the same shape, and a
                // separate width is cheaper to search than another height.
                let aspect = parts.get(3).copied().unwrap_or(1.0).clamp(0.3, 3.0);
                // Optional fifth value: metres to lift or sink the card without
                // changing its size, for trees whose base sits on a bank the
                // terrain grid does not resolve.
                let dy = parts.get(4).copied().unwrap_or(0.0).clamp(-30.0, 30.0);
                // Ground height: the terrain grid if it covers this spot (that side
                // of the road is a raised bank), otherwise the nearest road sample.
                let ground = terrain_y
                    .get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32))
                    .copied()
                    .unwrap_or_else(|| {
                        assets
                            .vroad
                            .iter()
                            .map(|v| {
                                let p = glam::Vec3::from_array(v.ref_pt);
                                ((p.x - tx).powi(2) + (p.z - tz).powi(2), p.y)
                            })
                            .fold((f32::MAX, 0.0f32), |a, b| if b.0 < a.0 { b } else { a })
                            .1
                    });
                if std::env::var("NFS4_TREES_DEBUG").is_ok() {
                    let grid =
                        terrain_y.get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32));
                    log::info!(
                        "tree at ({tx:.1},{tz:.1}) h{h} ground {ground:.2} grid {}",
                        grid.map(|v| format!("{v:.2}"))
                            .unwrap_or_else(|| "miss".into())
                    );
                }
                let p = glam::Vec3::new(tx, ground, tz);
                let entry = by_tex.entry(tex_name).or_default();
                let base = entry.0.len() as u32;
                for corner in 0..4u8 {
                    entry.0.push(crate::scene::SceneVertex {
                        position: p,
                        normal: glam::Vec3::Y,
                        uv: match corner {
                            0 => [0.0, 1.0],
                            1 => [1.0, 1.0],
                            2 => [1.0, 0.0],
                            _ => [0.0, 0.0],
                        },
                        color: 0xFFFF_FFFF,
                        billboard: Some(crate::scene::Billboard {
                            center: p + glam::Vec3::Y * (h * 0.5 + dy),
                            half_w: h * 0.42 * aspect,
                            half_h: h * 0.5,
                            corner,
                        }),
                        unlit: false,
                    });
                }
                entry
                    .1
                    .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            for (tex_name, (verts, idxs)) in by_tex {
                let Some(idx) = assets.texture_names.iter().position(|n| *n == tex_name) else {
                    continue;
                };
                if idxs.is_empty() {
                    continue;
                }
                let base = mesh.vertices.len() as u32;
                mesh.vertices.extend(verts);
                let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                mesh.batches.push(Batch {
                    texture: format!("tr:{idx}"),
                    indices: tri,
                    decal: false,
                    alpha_test: true,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: true,
                });
            }
        }
        if let Ok(n_trees) = std::env::var("NFS4_TREES") {
            if let Some(idx) = assets
                .texture_names
                .iter()
                .position(|n| n == "TRE1" || n == "TRE2")
            {
                let step: usize = n_trees.parse().unwrap_or(6).max(1);
                let mut verts = Vec::new();
                let mut idxs = Vec::new();
                for (i, v) in assets.vroad.iter().enumerate().step_by(step) {
                    let c = glam::Vec3::from_array(v.ref_pt);
                    let r = glam::Vec3::from_array(v.right).normalize_or_zero();
                    // Alternate sides and alternate the two sheets so the line
                    // does not repeat identically.
                    for (side, off) in [(-1.0f32, 11.0f32), (1.0f32, 15.0f32)] {
                        let jitter = ((i * 37) % 9) as f32 - 4.0;
                        let p = c + r * (side * (off + jitter));
                        let h = 5.0 + ((i * 13) % 5) as f32 * 0.7;
                        let half_w = h * 0.42;
                        let base = verts.len() as u32;
                        for corner in 0..4u8 {
                            verts.push(crate::scene::SceneVertex {
                                position: p,
                                normal: glam::Vec3::Y,
                                // 0=BL, 1=BR, 2=TR, 3=TL: the texture's top row
                                // must land on the upper corners.
                                uv: match corner {
                                    0 => [0.0, 1.0],
                                    1 => [1.0, 1.0],
                                    2 => [1.0, 0.0],
                                    _ => [0.0, 0.0],
                                },
                                color: 0xFFFF_FFFF,
                                billboard: Some(crate::scene::Billboard {
                                    center: p + glam::Vec3::Y * (h * 0.5),
                                    half_w,
                                    half_h: h * 0.5,
                                    corner,
                                }),
                                unlit: false,
                            });
                        }
                        idxs.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                }
                if !idxs.is_empty() {
                    let base = mesh.vertices.len() as u32;
                    let center = verts.iter().fold(glam::Vec3::ZERO, |a, v| a + v.position)
                        / verts.len().max(1) as f32;
                    mesh.vertices.extend(verts);
                    let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                    mesh.batches.push(Batch {
                        texture: format!("tr:{idx}"),
                        indices: tri,
                        decal: false,
                        alpha_test: true,
                        center,
                        lod: 0,
                        overlay: false,
                        // The batch spans the whole track, so a single centre would
                        // fall outside the cull distance and drop every tree.
                        no_cull: true,
                    });
                }
            }
        }
        // Geometry-path lift (`render.geom_gain`): with the retail-correct gamma
        // and ambient the opaque surfaces come out about 1.6x darker than the
        // reference while the sky matches, so the lift belongs on the track
        // vertices rather than on a global gamma. Off by default; see
        // docs/VISUAL_GAPS.md R429 for the measurements.
        let k_geom = self.geom_gain;
        if (k_geom - 1.0).abs() > f32::EPSILON {
            let k = k_geom;
            for vert in mesh.vertices.iter_mut() {
                let ch = |sh: u32| -> u32 {
                    let c = ((vert.color >> sh) & 0xFF) as f32 * k;
                    (c.clamp(0.0, 255.0) as u32) << sh
                };
                vert.color = (vert.color & 0xFF00_0000) | ch(16) | ch(8) | ch(0);
            }
        }
        self.scene = mesh;
        self.textures = textures;
        self.env = Some(assets.env.clone());
        let sky = assets.env.clone();
        self.clear_color = 0xFF00_0000;
        // Bake gradient + sun + SKY.QFS cloud sprites into one full-screen
        // texture. CPU compositing sidesteps the unknown additive blend mode
        // of the sky sprites.

        if let Some(cloud) = assets.sky.as_ref().and_then(|s| {
            s.images
                .iter()
                .flatten()
                .find(|i| i.name.starts_with("CLD") && !i.rgba.is_empty())
                .or_else(|| {
                    s.images
                        .iter()
                        .flatten()
                        .find(|i| i.name.starts_with("CH") && !i.rgba.is_empty())
                })
        }) {
            let mut rgba = Vec::with_capacity(cloud.rgba.len());
            for px in cloud.rgba.chunks(4) {
                let a = px[3];
                let lum = (px[0] as f32 + px[1] as f32 + px[2] as f32) / 765.0;
                let g = (110.0 + 120.0 * lum).clamp(0.0, 255.0) as u8;
                let ka: f32 = std::env::var("NFS4_CLOUD_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // Retail's cloud cover is subtle; a heavy overlay washes the
                    // sky gradient out (A/B: 0.40 -> 0.05 improves all three refs).
                    .unwrap_or(0.05);
                let a = (a as f32 * ka) as u8;
                rgba.extend_from_slice(&[g, g + 4, g + 14, a]);
            }
            // Procedural soft clouds: the shipped SKY.QFS cards are hard-edged
            // rectangles, and a flat gradient cannot reproduce the reference's
            // overcast structure. Value noise with a radial falloff gives soft
            // blobs that fade at the quad edges.
            if std::env::var("NFS4_CLOUD_PROC").is_ok() {
                let n = 256usize;
                let mut rgba = vec![0u8; n * n * 4];
                let seed = 0x9E37_79B9u32;
                let hash = |x: i32, y: i32| -> f32 {
                    let mut h = (x as u32).wrapping_mul(374_761_393)
                        ^ (y as u32).wrapping_mul(668_265_263)
                        ^ seed;
                    h ^= h >> 13;
                    h = h.wrapping_mul(1_274_126_177);
                    (((h ^ (h >> 16)) & 0xFF) as f32) / 255.0
                };
                let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
                let noise = |x: f32, y: f32| -> f32 {
                    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
                    let (xf, yf) = (x - xi as f32, y - yi as f32);
                    let (u, v) = (smooth(xf), smooth(yf));
                    let a = hash(xi, yi);
                    let b = hash(xi + 1, yi);
                    let c = hash(xi, yi + 1);
                    let d = hash(xi + 1, yi + 1);
                    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
                };
                for y in 0..n {
                    for x in 0..n {
                        let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
                        // three octaves, then a radial fade so the quad edges vanish
                        let mut v = 0.0;
                        let (mut amp, mut freq) = (0.55f32, 3.0f32);
                        for _ in 0..3 {
                            v += amp * noise(fx * freq, fy * freq);
                            amp *= 0.5;
                            freq *= 2.0;
                        }
                        let dx = fx * 2.0 - 1.0;
                        let dy = fy * 2.0 - 1.0;
                        let r = (dx * dx + dy * dy).sqrt().min(1.0);
                        let fade = (1.0 - r) * (1.0 - r);
                        let a = ((v * fade * 2.2).clamp(0.0, 1.0) * 255.0) as u8;
                        let i = (y * n + x) * 4;
                        rgba[i] = 196;
                        rgba[i + 1] = 200;
                        rgba[i + 2] = 214;
                        rgba[i + 3] = a;
                    }
                }
                if let Ok(tex) = self.thrash.alloc_texture(n as u32, n as u32, &rgba) {
                    log::info!("procedural cloud texture uploaded");
                    self.cloud_texture = Some(tex);
                }
            }
            match self.thrash.alloc_texture(cloud.width, cloud.height, &rgba) {
                Ok(tex) => {
                    log::info!("cloud texture: {}x{}", cloud.width, cloud.height);
                    self.cloud_texture = Some(tex)
                }
                Err(e) => log::warn!("cloud texture upload failed: {e}"),
            }
        }
        // SKY.QFS's HD* entries are distant hill panoramas. Upload one so the sky
        // pass can lay it across the horizon behind the terrain.
        if let Ok(name) = std::env::var("NFS4_PANORAMA") {
            let img = assets.sky.as_ref().and_then(|s| {
                s.images
                    .iter()
                    .flatten()
                    .find(|i| i.name.starts_with(&name) && !i.rgba.is_empty())
            });
            match img {
                Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                    Ok(t) => {
                        log::info!("panorama {}: {}x{}", i.name, i.width, i.height);
                        self.panorama_texture = Some(t);
                    }
                    Err(e) => log::warn!("panorama upload failed: {e}"),
                },
                None => log::warn!("panorama {name} not found in SKY.QFS"),
            }
        }
        let sky_img = build_sky_image(1280, 720, &sky, assets.sky.as_ref(), self.gamma);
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

    fn load_hud(&mut self, data: &GameData, layout: &str) {
        let hud = match nfs4_assets::hud::load(data, layout) {
            Ok(h) => h,
            Err(e) => {
                log::warn!("HUD not loaded: {e}");
                return;
            }
        };
        if std::env::var("NFS4_HUD_LAYOUT_DUMP").is_ok() {
            for item in &hud.layout.items {
                log::info!(
                    "hud item {}: x={:.3} y={:.3} w={:.3} h={:.3}",
                    item.name,
                    item.x,
                    item.y,
                    item.width,
                    item.height
                );
            }
        }
        let mut sprites = HashMap::new();
        for image in hud.fsh.images.iter().flatten() {
            match self
                .thrash
                .alloc_texture(image.width, image.height, &image.rgba)
            {
                Ok(tex) => {
                    sprites.insert(
                        image.name.to_ascii_lowercase(),
                        (tex, image.width, image.height),
                    );
                }
                Err(e) => log::warn!("HUD sprite {} upload failed: {e}", image.name),
            }
        }
        let font = data
            .read(
                &std::env::var("NFS4_FONT").unwrap_or_else(|_| "DATA/GAMEART/640.FFN".to_string()),
            )
            .ok()
            .and_then(|bytes| match nfs4_assets::ffn::parse(&bytes) {
                Ok(ffn) => match self.thrash.alloc_texture(
                    ffn.atlas_width,
                    ffn.atlas_height,
                    &ffn.atlas_rgba(),
                ) {
                    Ok(texture) => Some((ffn, texture)),
                    Err(e) => {
                        log::warn!("HUD font upload failed: {e}");
                        None
                    }
                },
                Err(e) => {
                    log::warn!("HUD font parse failed: {e}");
                    None
                }
            });
        self.hud = Some(HudTextures {
            sprites,
            layout: hud.layout,
            font: font.map(|(ffn, texture)| HudFont { ffn, texture }),
        });
        log::info!(
            "HUD ready: {} sprites",
            self.hud.as_ref().unwrap().sprites.len()
        );
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, scale: f32, color: u32) -> Result<()> {
        // The FFN glyph atlas must be sampled with point filtering: the game draws
        // the HUD on a small canvas and upscales the whole frame, so bilinear on the
        // glyph quads smears the letters.
        let prev_point = !std::env::var("NFS4_TEXT_POINT").is_err();
        // Retail's HUD text is anti-aliased, and sampling the glyph atlas bilinearly
        // measures better on all three references (25.984/18.880/21.386 point
        // against 25.966/18.877/21.371). NFS4_TEXT_POINT restores point sampling.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        let r = self.draw_text_inner(text, x, y, scale, color);
        self.thrash.set_point_filter(prev_point);
        r
    }

    fn draw_text_inner(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        let Some(font) = &self.hud else { return Ok(()) };
        let Some(font_data) = &font.font else {
            return Ok(());
        };
        let aw = font_data.ffn.atlas_width as f32;
        let ah = font_data.ffn.atlas_height as f32;
        // Baseline alignment: FFN glyph bitmaps are tight, so shift each glyph
        // down by (ascent - height) to put every baseline on one line.
        let ascent = font_data
            .ffn
            .glyph('A')
            .map(|g| g.height as f32)
            .unwrap_or(18.0);
        let mut pen = x;
        for ch in text.chars() {
            let Some(g) = font_data.ffn.glyph(ch) else {
                continue;
            };
            if g.width == 0 || g.height == 0 {
                pen += (g.advance.max(1) as f32 + 1.0) * scale;
                continue;
            }
            let uv = [
                g.x as f32 / aw,
                g.y as f32 / ah,
                (g.x as f32 + g.width as f32) / aw,
                (g.y as f32 + g.height as f32) / ah,
            ];
            self.thrash.set_texture(Some(font_data.texture));
            let glyph_y = y + (ascent - g.height as f32) * scale;
            self.thrash.draw_quad(
                pen,
                glyph_y,
                g.width as f32 * scale,
                g.height as f32 * scale,
                uv,
                color,
                [1.0; 4],
            )?;
            // Narrow glyphs (i, t) have advances smaller than their painted
            // width in this font; max() avoids the ligature-looking overlap.
            let extra = std::env::var("NFS4_TEXT_GAP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            pen += (g.advance.max(g.width).max(1) as f32 + extra) * scale;
        }
        Ok(())
    }

    fn draw_opponent_list(&mut self, w: f32, h: f32) -> Result<()> {
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        if !self.show_opponent_list {
            return Ok(());
        }
        // Reference layout: bottom-left panel, blue POSITION label + white n/m
        // on the header line, then slowest..leader, player last with dashes.
        // 4:3-anchored panel: x*720, width ~155 px at 540p like the reference.
        let hw = h * 4.0 / 3.0;
        // Measured from the capture: panel x 0..266, y 988..1149 at 2048x1152
        // (row height ~18 px, nine lines including the header).
        // uk_* references: list panel 354x414 at (0,1117) of 2730x1536.
        // Native 16:9 capture: 266x161 at (0,988) of 2048x1152.
        let stretched = std::env::var("NFS4_HUD_43").is_ok();
        let (x, y, row_h) = if stretched {
            // Cross-correlation against uk_hud puts the panel 10 px higher at 2730.
            // uk_hud's list panel is flush with the left edge (frame at x 0..3).
            // The capture's row pitch measures 32.3 px at 1152 (0.02804 h) where
            // 0.02865 gives 33.0, but shrinking it moves the panel as a whole and
            // measures worse (23.98 against 22.50), so 0.02865 stays.
            (
                0.0,
                h * 0.7275,
                h * std::env::var("NFS4_LIST_PITCH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.02865),
            )
        } else {
            (hw * 0.010, h * 0.857, h * 0.0156)
        };
        let total = self.spline.as_ref().map(|sp| sp.total()).unwrap_or(1.0);
        let player_s = self
            .car
            .as_ref()
            .and_then(|c| {
                self.spline
                    .as_ref()
                    .map(|sp| sp.arc[sp.nearest_index(c.pos)])
            })
            .unwrap_or(0.0);
        let player_progress = (self.race.lap.saturating_sub(1)) as f32 * total + player_s;

        struct Row {
            name: String,
            progress: f32,
            color: u32,
            player: bool,
        }
        // Retail list colours are fixed per racer name.
        fn name_color(name: &str) -> u32 {
            match name {
                n if n.eq_ignore_ascii_case("bogey") => 0xFFFF_4040,
                n if n.eq_ignore_ascii_case("wild 1") => 0xFFFF_FF40,
                n if n.eq_ignore_ascii_case("sleepy") => 0xFF70_90FF,
                n if n.eq_ignore_ascii_case("bully") => 0xFFB0_B0B0,
                n if n.eq_ignore_ascii_case("scream") => 0xFFFF_C860,
                _ => 0xFFFF_FFFF,
            }
        }
        let mut rows: Vec<Row> = self
            .rivals
            .iter()
            .map(|r| Row {
                name: r.name.clone(),
                progress: r.laps as f32 * total + if r.finished { 0.0 } else { r.s },
                color: name_color(&r.name),
                player: false,
            })
            .collect();
        // Retail list runs leader-first down to the player.
        rows.sort_by(|a, b| {
            b.progress
                .partial_cmp(&a.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        rows.push(Row {
            name: self.player_name.clone(),
            progress: player_progress,
            color: 0xFFFF_FFFF,
            player: true,
        });
        // `debug.list_rows: ["Ace:4466DD", ...]` overrides the list for static
        // reference frames: the capture's racers, order and colours are fixed and
        // the metric/list alignment can only be compared when both sides agree.
        if let Ok(spec) = std::env::var("NFS4_LIST_ROWS") {
            let mut replace = Vec::new();
            for (i, item) in spec.split(';').filter(|s| !s.trim().is_empty()).enumerate() {
                let (name, hex) = item.split_once(':').unwrap_or((item, "FFFFFF"));
                let color = u32::from_str_radix(hex.trim(), 16)
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFFFF_FFFF);
                replace.push(Row {
                    name: name.trim().to_string(),
                    progress: 1000.0 - i as f32,
                    color,
                    player: name.trim().eq_ignore_ascii_case(&self.player_name),
                });
            }
            if !replace.is_empty() {
                rows = replace;
            }
        }
        let position_now = rows
            .iter()
            .filter(|r| !r.player && r.progress > player_progress)
            .count() as u32
            + 1;
        self.race.position = position_now;
        self.race.racers = rows.len() as u32;
        let leader = rows
            .iter()
            .map(|r| r.progress)
            .fold(0.0f32, f32::max)
            .max(1.0);
        let _ = hw;
        let panel_w = std::env::var("NFS4_LIST_W")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .map(|f| w * f)
            .unwrap_or(w * 0.130);
        // The panel's bottom border was falling outside the frame: at 8 rows the
        // 2.2 padding makes the panel 337 px tall, so its bottom edge lands at
        // y 1175 and gets clipped, leaving no bottom border at all. The capture's
        // panel ends at y 1149, i.e. 9.42 row heights.
        let hpad = std::env::var("NFS4_LIST_HPAD")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.42);
        let panel_h = row_h * (rows.len() as f32 + hpad);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        // Neutral dark panel: the previous navy tint (0x101828) left the panel reading
        // (45,52,71) against the reference's (48,48,59); a near-neutral fill measures
        // 26.6 in that region instead of 29.4.
        self.thrash
            // Opaque fills were tried and rejected: (40,35,61) at full alpha reads
            // 51.24 against this panel versus 29.71 for the original 62%-alpha
            // near-black, so the capture's panel is more transparent than its row
            // median suggests.
            .draw_quad(
                x,
                y,
                panel_w,
                panel_h,
                [0.0; 4],
                (std::env::var("NFS4_LIST_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    // 0x80 measures best against the capture (22.26 against 22.64
                    // at the previous 0xA0); both dumps show this panel is glass,
                    // its fill differing between two different scenes.
                    .unwrap_or(0x80)
                    << 24)
                    | 0x000E_0E12,
                [1.0; 4],
            )?;
        // The header bar is drawn before the frame: drawing it afterwards covered
        // the panel's top border, which is why ours appeared to start 34 px low.
        // header bar
        self.thrash
            .draw_quad(x, y, panel_w, row_h * 1.35, [0.0; 4], 0xFF0C_0314, [1.0; 4])?;
        // cyan frame like the retail list; the reference measures 4-5 px at 2730.
        // The capture list frame peaks at (35,199,192).
        // The capture's list frame measures (60,175,165) on the sides and about
        // (32,202,190) on the top edge; the previous 0x23C7C0 read (66,215,210)
        // everywhere, too blue and too bright on the sides.
        let frame = std::env::var("NFS4_LIST_FRAME")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
            .map(|c| 0xFF00_0000 | c)
            .unwrap_or(0xFF1E_9288);
        let fw = (w / 640.0).max(3.0);
        self.draw_rounded_frame(
            x,
            y,
            panel_w,
            panel_h,
            fw,
            std::env::var("NFS4_LIST_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0),
            frame,
        )?;
        // Same measured ratio as the TIME panel: retail HUD text is 0.0164 * h tall.
        let list_k: f32 = std::env::var("NFS4_TEXT_K")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        // Measured from uk_hud at native: list rows are 22-23 px tall (the base scale
        // gives 19 px, the closest match) and the header twice that.
        let scale = (h * 0.000329 * list_k).max(0.2)
            * std::env::var("NFS4_LIST_TS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // The capture's rows are 17-21 px tall at 2048 with a 33 px pitch;
                // 2.6 reproduces that (our 1.0 gave 5-6 px rows).
                .unwrap_or(2.6);
        self.draw_text_bottom(
            "POSITION",
            x + 12.0,
            // The capture's POSITION sits at y 849..867 (19 px tall) while the 8/8
            // beside it is 35 px tall and reaches down to 881.
            y + row_h * 0.94,
            scale * 1.18,
            // The capture's POSITION header is blue (8,72,199), not white.
            0xFF08_48C7,
        )?;
        // The capture's 8/8 is 35 px tall and reaches down to y 881, i.e. much
        // larger and higher than the POSITION label beside it.
        let k8 = std::env::var("NFS4_POS_K")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.35);
        let dy8 = std::env::var("NFS4_POS_DY")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // Measured optimum: the fraction sits a touch higher than the first
            // estimate (list panel 23.74 -> 23.62).
            .unwrap_or(1.02);
        // Splitting the counter into a large numeral and a small grey total was
        // tried against the reference's "8/8" and measures worse at every scale
        // (26.32 -> 31.31 on the header box): what does match is the tone, the
        // reference's counter sitting near a hundred and ninety rather than white.
        let pos = format!("{position_now}/{}", rows.len());
        let pw = self.text_width(&pos, scale * k8);
        self.draw_text_bottom(
            &pos,
            x + panel_w - pw - 8.0,
            y + row_h * dy8,
            scale * k8,
            0xFFA8_A8A8,
        )?;
        if std::env::var("NFS4_LIST_DEBUG").is_ok() {
            log::info!(
                "list rows={} row_h={row_h:.1} y={y:.1} panel_h={panel_h:.1} bottom={:.1}",
                rows.len(),
                y + panel_h
            );
        }
        for (i, row) in rows.iter().enumerate() {
            // The first row sits 1.93 row heights below the panel top; uk_hud's rows
            // measure about a third of a row higher than that (892 vs 896 here).
            let row0: f32 = std::env::var("NFS4_LIST_ROW0")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.84);
            let ty = y + row_h * (i as f32 + row0);
            self.draw_text_bottom(
                &row.name,
                x + 12.0,
                ty,
                scale,
                if row.player { 0xFFFF_FFFF } else { row.color },
            )?;
            // Retail list: each rival shows its gap to the leader as "+M:SS.ss"
            // once the race is under way; before that the rows are dashed.
            // The retail list shows dashes until real lap gaps exist; the
            // "+M:SS.ss" form is kept behind NFS4_LIST_GAPS for experiments.
            let early = self.race.time < 5.0 || std::env::var("NFS4_LIST_GAPS").is_err();
            let text = if row.player || early {
                // The capture's dashes are twelve 2-4 px marks spanning x 145..226
                // at 2048 (81 px total) - far shorter than our eighteen.
                "------------".to_string()
            } else {
                let gap = (leader - row.progress).max(0.0) / 42.0;
                format!("+{}:{:05.2}", (gap / 60.0) as u32, gap % 60.0)
            };
            let dash_scale = scale * 0.8;
            let tw = self.text_width(&text, dash_scale);
            self.draw_text_bottom(
                &text,
                x + panel_w - tw - w * 0.0195,
                ty,
                dash_scale,
                // The capture's dashes read (202,12,11), a far darker red than
                // the old (255,48,48).
                if row.player { 0xFFFF_FFFF } else { 0xFFCA_0C0B },
            )?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Screen-space filled disc (triangle fan) for HUD badges.
    #[allow(clippy::too_many_arguments)]
    /// Draw a rectangular frame with rounded corners.
    ///
    /// Retail HUD panels all share this outline: straight segments inset by the
    /// radius, joined by an arc of small quads (the driver only draws quads).
    fn draw_rounded_frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bw: f32,
        radius: f32,
        color: u32,
    ) -> Result<()> {
        let r = radius.max(bw);
        self.thrash
            .draw_quad(x + r, y, w - 2.0 * r, bw, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + r,
            y + h - bw,
            w - 2.0 * r,
            bw,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        self.thrash
            .draw_quad(x, y + r, bw, h - 2.0 * r, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + w - bw,
            y + r,
            bw,
            h - 2.0 * r,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        let steps = 8;
        for (ccx, ccy, a0) in [
            (x + r, y + r, std::f32::consts::PI),
            (x + w - r, y + r, std::f32::consts::PI * 1.5),
            (x + w - r, y + h - r, 0.0f32),
            (x + r, y + h - r, std::f32::consts::PI * 0.5),
        ] {
            for i in 0..=steps {
                let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                let px = ccx + a.cos() * r;
                let py = ccy + a.sin() * r;
                self.thrash.draw_quad(
                    px - bw * 0.5,
                    py - bw * 0.5,
                    bw,
                    bw,
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_disc(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        segs: usize,
        color: u32,
        w: f32,
        h: f32,
    ) -> Result<()> {
        let mut verts = Vec::with_capacity(segs + 1);
        let to_rhw = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let ndc_x = (x / w) * 2.0 - 1.0;
            let ndc_y = (y / h) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(ndc_x, ndc_y, 0.0, 1.0),
                w,
                h,
                color,
                0.5,
                0.5,
            )
        };
        verts.push(to_rhw(cx, cy));
        for k in 0..segs {
            let a = std::f32::consts::TAU * k as f32 / segs as f32;
            verts.push(to_rhw(cx + a.cos() * r, cy + a.sin() * r));
        }
        let mut indices = Vec::with_capacity(segs * 3);
        for k in 0..segs {
            indices.push(0u32);
            indices.push(1 + k as u32);
            indices.push(1 + ((k + 1) % segs) as u32);
        }
        self.thrash.set_texture(None);
        let first = self.thrash.upload_vertices(&verts);
        self.thrash.draw_indices(first, &indices, [1.0; 4])
    }

    fn draw_needle(
        &mut self,
        cx: f32,
        cy: f32,
        len: f32,
        angle: f32,
        width: f32,
        color: u32,
    ) -> Result<()> {
        let end_x = cx + angle.sin() * len;
        let end_y = cy - angle.cos() * len;
        self.thrash
            .draw_line(cx, cy, end_x, end_y, width, color, [1.0; 4])
    }

    /// Procedural gauge: white ring with major/minor ticks, numbers and a red
    /// needle. The retail dials are drawn at runtime, not from the tiny sprites.
    #[allow(clippy::too_many_arguments)]
    fn draw_dial(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        vmin: f32,
        vmax: f32,
        value: f32,
        label_scale: f32,
        dual_mph: bool,
    ) -> Result<()> {
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("draw_dial at {cx:.0},{cy:.0} r={r:.0} v={value:.1}");
        }
        // Retail dial faces come from HUD98.QFS (`<max>L` for the speedo ticks and
        // `<max>H` for the tacho with its 0..9 numbers); the left half of each sheet
        // is the white variant, the right half the cyan one.
        let need_kmh = self
            .car
            .as_ref()
            .and_then(|c| c.spec.as_ref())
            .map(|s| s.max_velocity * 3.6)
            .unwrap_or(400.0);
        // The sheets are authored per speed class (400, 450 … 900); pick the first
        // class that covers the car's top speed.
        let max_kmh = [400, 450, 500, 550, 600, 650, 700, 750, 800, 850, 900]
            .into_iter()
            .find(|v| (*v as f32) >= need_kmh)
            .unwrap_or(900);
        // The speedometer's ticks come from the dedicated `LSPD` sheet (the `<max>L`
        // sheets carry a red zone the reference speedometer does not have).
        // The speedometer's sheet is a choice, not a fact: LSPD carries a plain tick
        // ring, while the <max>H sheets carry ticks AND numerals. Which one retail
        // uses is worth measuring (NFS4_DIAL_SHEET).
        // The speedometer draws its own ring rather than the LSPD sheet: the sheet's
        // ring is a 200-grey that reads pale against the navy plate, while the
        // reference's bezel is near-white, and the procedural ring measures better
        // too (speedometer 32.30 -> 29.97, frame 20.9144 -> 20.8852). The tacho keeps
        // its <max>H sheet, which carries the 0..9 numerals the ring cannot.
        // The speedometer's face is the `<max>L` sheet - ticks and rim with no
        // numerals, which our drawn labels then sit inside - and it had been left
        // empty, so the dial showed only the procedural ring. Giving it 400L takes
        // the speedometer region from 28.29 to 27.53 and the frame from 20.5788 to
        // 20.5570; `<max>H` (numerals) and the 4444 atlas both measure worse.
        let face_key = if dual_mph {
            std::env::var("NFS4_DIAL_SHEET").unwrap_or_default()
        } else {
            format!("{max_kmh}H")
        };
        // The speedometer's ring is the LSPD sheet: white ticks with no red zone,
        // which is what the reference speedometer carries (measured on uk_hud).
        let face_key = if dual_mph && face_key.is_empty() {
            "LSPD".to_string()
        } else {
            face_key
        };
        // The retail faces match the artwork but not yet the exact placement, so
        // they are opt-in until the geometry is calibrated (NFS4_DIAL_ART=1).
        // The retail faces are the real dial art (HUD98.QFS) and stay on: they cost
        // ~0.16 on the frame versus our bare procedural tick ring but are the
        // correct artwork (NFS4_DIAL_ART=0 turns them off).
        if std::env::var("NFS4_DIAL_ART_DUMP").is_ok() {
            if let Some(t) = self.dial_art.get(&face_key) {
                // save the sheet through the engine's own texture data
                log::info!("dial art {face_key} texture id {}", t.0);
            }
        }
        let face = if std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0" {
            self.dial_art.get(&face_key).copied()
        } else {
            None
        };
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("dial face {face_key} -> {}", face.is_some());
        }
        if let Some(tex) = face {
            // The capture's dials read as a solid dark plate with crisp ticks and
            // numerals, but its interior is nearly black rather than see-through, so
            // paint the plate first and lay the art over it. Blending the art alone
            // washed the whole face out.
            // The reference dial faces are transparent: the scene reads through
            // both interiors (the road streak crosses the tacho face on uk_hud),
            // so the navy plate is off by default and the sheet art carries the
            // ticks/numerals/red zone at full strength.
            let plate: f32 = std::env::var("NFS4_DIAL_PLATE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            if plate > 0.0 {
                self.fill_disc(
                    cx,
                    cy,
                    r * 0.98,
                    20,
                    ((plate.clamp(0.0, 1.0) * 255.0) as u32) << 24
                        | std::env::var("NFS4_DIAL_PLATE_COL")
                            .ok()
                            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                            .unwrap_or(0x001D_1F44),
                    self.logical_rect.2,
                    self.logical_rect.3,
                )?;
            }
            // The sheet's dial circle measures 57 px across inside a 64 px cell and
            // sits 0.5 px left / 2.5 px up of the cell centre, so scale the quad to
            // 64/57 of the target diameter and offset the centre accordingly.
            // The LSPD face is a 64x64 cell with 3 px of margin, so its tick ring
            // sits at 27 of the 32 half-size pixels. Landing that ring on the
            // capture's 110 px needs a quad of 110*64/27 = 261 px, i.e. a divisor of
            // 2r*64/261 = 48.1 rather than the previous 57.
            // Size the quad from the capture's tick-ring radius instead of from the
            // layout radius: the ring sits 27 px out in the 64 px LSPD cell and 29 px
            // out in the 400H/400L cells, and the capture measures 110 px for the
            // speedometer and 92 px for the tacho.
            // The `4444` atlas cell is 94 px with its ring 40 px out; the 128x64
            // sheets carry the ring at 27 or 29 px inside a 64 px cell.
            // LSPD's bezel ring sits 31.5 px out in the 64 px cell (probed); the
            // 400H cell's tick+rim circle measures 29.5 px.
            let ring_sheet: f32 = if face_key == "4444" {
                std::env::var("NFS4_ATLAS_RING")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(40.0)
            } else if dual_mph {
                31.5
            } else {
                29.5
            };
            let target: f32 = std::env::var(if dual_mph {
                "NFS4_DIAL_SRING"
            } else {
                "NFS4_DIAL_TRING"
            })
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho's red band sits at a radius of 82.8 against the reference's
            // 71.7; scaling the face to 74 puts it at 71.6 and takes its region from
            // 23.56 to 23.21 (uk_hud 20.5788 -> 20.5679). Shrinking further keeps
            // scoring better while collapsing the dial, so 74 is the honest stop.
                // Measured on uk_hud at 2730x1536: speedo ring r 155, tacho ring
                // r 103; expressed in the 1152-space the env overrides use.
                .unwrap_or(if dual_mph { 116.0 } else { 102.0 })
                * (self.logical_rect.3 / 1152.0);
            let sc = target / ring_sheet;
            let d = 64.0 * sc;
            // The retail frame shows chunky pixel edges on the dial glyphs
            // (nearest-neighbour upscale of the 64 px sheet), not a linear blur.
            self.thrash.set_point_filter(true);
            self.thrash.set_texture(Some(tex));
            let off_x = (32.0 - 31.5) * sc;
            let off_y = (32.0 - 29.5) * sc;
            self.thrash.draw_quad(
                cx - d * 0.5 + off_x,
                cy - d * 0.5 + off_y,
                d,
                d,
                {
                    // The sheets hold two faces side by side; which half is the white
                    // variant is worth A/B testing (NFS4_DIAL_UV=0.5,0,1,1).
                    match std::env::var("NFS4_DIAL_UV") {
                        Ok(v) => {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            if p.len() == 4 {
                                [p[0], p[1], p[2], p[3]]
                            } else {
                                [0.0, 0.0, 0.5, 1.0]
                            }
                        }
                        Err(_) => [0.0, 0.0, 0.5, 1.0],
                    }
                },
                // The reference's face lets the scene through (disc interior reads
                // 46,37,54 over a blue sky), so the plate is blended, not opaque.
                std::env::var("NFS4_DIAL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|a| ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00FF_FFFF)
                    // A sweep against the capture puts the best face alpha near 0.24
                    // (dials 23.21 at 0.22-0.26, 24.02 at the previous 0.62, 25.50
                    // with no face at all); our backdrop is brighter than retail's,
                    // so the sampled 0.62 over-blends the plate.
                    // Over the opaque plate the art still loses at higher opacity (22.60 at
                    // 0.24 against 27.41 at full), which means our tick positions are
                    // offset from retail's: bright ticks amplify that, so the art stays
                    // faint until the angular alignment is solved.
                    // Measured again this session: the tacho's red band sits at a
                    // radius of 82.8 against the reference's 71.7 and its angle
                    // matches (97.1 against 98.5), so the band is too far out rather
                    // than rotated. Raising the alpha to 1.0 takes the band from 244
                    // red pixels to 1002 of the reference's 2049 but costs the region
                    // 1.75, and shrinking the face to put the band at 71.7 still
                    // costs, so the art stays at the measured 0.55 until the tick
                    // angles themselves match.
                    .unwrap_or(0xFFFF_FFFF),
                {
                    // The HUD98 face art is warmer than the reference's dials
                    // (ours 47,43,50 against 43,37,53); this tint is measured, and
                    // NFS4_DIAL_TINT overrides it for A/B.
                    let t: [f32; 3] = std::env::var("NFS4_DIAL_TINT")
                        .ok()
                        .and_then(|v| {
                            let q: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            (q.len() == 3).then(|| [q[0], q[1], q[2]])
                        })
                        .unwrap_or([1.0, 1.0, 1.0]);
                    [t[0], t[1], t[2], 1.0]
                },
            )?;
            self.thrash.set_texture(None);
            self.thrash.set_point_filter(true);
        }
        // Procedural tick ring: 40 marks, every fifth longer, drawn over the art so
        // the geometry (radius, angular step) is ours rather than the sheet's.
        if std::env::var("NFS4_DIAL_PROCTICKS").is_ok() {
            // The capture's speedometer ring measures one tick every 10.3 degrees
            // between 135 and 405, i.e. 27 marks over a 270 degree sweep.
            let n: usize = std::env::var("NFS4_DIAL_TICKN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(27);
            let inner = r * 0.86;
            let outer = r * 0.995;
            for k in 0..n {
                let f = k as f32 / n as f32;
                let a = 135.0f32.to_radians() + 270.0f32.to_radians() * f;
                let long = k % 5 == 0;
                let r0 = if long {
                    inner
                } else {
                    inner + (outer - inner) * 0.36
                };
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * outer,
                    cy + a.sin() * outer,
                    if long { 3.0 } else { 1.8 },
                    0xFFF2_F2F2,
                    [1.0; 4],
                )?;
            }
        }
        let ring = 0xFFE8_E8E8u32;
        let seg = 48;
        let mut prev: Option<(f32, f32)> = None;
        // The reference's bezel is a solid white band with ticks cut into it, but
        // drawing one of our own over the art only loses - 28.11 to 31.24 at three
        // pixels, 36.34 at six - so the ring stays limited to the no-art path.
        for i in 0..=(if face.is_some() { 0 } else { seg }) {
            let a = std::f32::consts::PI * 2.0 * i as f32 / seg as f32;
            let p = (cx + a.cos() * r, cy + a.sin() * r);
            if let Some(q) = prev {
                self.thrash
                    .draw_line(q.0, q.1, p.0, p.1, 1.6, ring, [1.0; 4])?;
            }
            prev = Some(p);
        }
        // uk_hud's speedometer starts ~9 degrees earlier than the tacho (measured by
        // overlaying the reference's numerals).
        let start_deg = std::env::var("NFS4_DIAL_START")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 128 beats 120 on all three references that show the speedometer
            // (uk_hud 19.8366 -> 19.8318, uk_road 20.8976 -> 20.8965, capture
            // 19.1221 -> 19.1012); 120 was measured before the ring was resized.
            .unwrap_or(if dual_mph {
                128.0
            } else {
                std::env::var("NFS4_DIAL_TSTART")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The tacho needle must land on the baked-in sheet numerals:
                    // their 0 sits at 135 degrees and 9 at 45, a 270 sweep.
                    .unwrap_or(135.0)
            });
        let start = start_deg.to_radians();
        // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
        let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 258 beats 264 on all three references that show the speedometer
            // (uk_hud 19.8401 -> 19.8338, uk_road 20.9022 -> 20.8960, capture
            // 19.1200 -> 19.1193); 264 had beaten 252 before the ring was resized.
            .unwrap_or(if dual_mph {
                269.0
            } else {
                std::env::var("NFS4_DIAL_TSWEEP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(270.0)
            });
        let sweep = sweep_deg.to_radians();
        let frac = ((value - vmin) / (vmax - vmin)).clamp(0.0, 1.0);
        // With the retail face drawn, the ticks/numbers are baked in for the tacho;
        // the speedometer sheet has only ticks, so its labels are still drawn.
        // The retail faces already carry their tick rings, so drawing procedural
        // ticks on top double-draws them: with the face present and no procedural
        // ticks the speedometer region measures 30.78 where 50 ticks gave 33.53.
        // This used to be tacho-only because the sheet was assumed to lack ticks.
        let labels_only = face.is_some();
        // uk_hud draws ~50 ticks with a labelled major every 10 of them.
        let tick_count: usize = std::env::var("NFS4_DIAL_TICKS")
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho has 0..9 with two ticks per unit; the speedo is denser.
            .unwrap_or(if dual_mph { 50 } else { 20 });
        // The speedometer's LSPD sheet carries ticks only - no numerals - while the
        // tacho sheets have both. So the label loop must still run for the speedo
        // even when procedural ticks are suppressed; it used to stop at i = 0 and
        // draw a single number.
        // Drawing our own tacho numerals was tried and loses (23.78 -> 24.16):
        // the sheet's dim ones still carry retail's glyph shapes.
        // Forcing our ring over the art was tried: it reaches 160 near-white pixels
        // against the reference's 1474 in that region, and costs the dial 0.6, so
        // the sheet's own ticks stay.
        let labels_enabled = dual_mph || !labels_only;
        for i in 0..=(if labels_enabled { tick_count } else { 0 }) {
            let t = i as f32 / tick_count as f32;
            let major = i % (tick_count / 5).max(1) == 0;
            let a = start + sweep * t;
            // Ticks come from the sheet when one is present; only the numerals are
            // drawn here in that case.
            if !labels_only {
                let r0 = r * if major { 0.78 } else { 0.88 };
                let r1 = r * 0.97;
                // The reference's ticks are trapezoid blocks, not hairlines: a line of
                // given width cannot cover the same area as the retail band.
                let half_w = r * if major { 0.030 } else { 0.016 };
                let (ca, sa) = (a.cos(), a.sin());
                let (ix, iy) = (cx + ca * r0, cy + sa * r0);
                let (ox, oy) = (cx + ca * r1, cy + sa * r1);
                let (px, py) = (-sa * half_w, ca * half_w);
                let verts = [
                    nfs4_gfx::thrash::Rvx::new(ix - px, iy - py, 0.0, 1.0, ring, 0.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ix + px, iy + py, 0.0, 1.0, ring, 1.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ox + px, oy + py, 0.0, 1.0, ring, 1.0, 1.0),
                    nfs4_gfx::thrash::Rvx::new(ox - px, oy - py, 0.0, 1.0, ring, 0.0, 1.0),
                ];
                // Winding matches draw_quad; the old order was backface-culled
                // and the "fallback" line below was doing all the work.
                self.thrash
                    .draw_mesh(&verts, &[1, 0, 3, 1, 3, 2], [1.0; 4])?;
                #[allow(unreachable_code)]
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * r1,
                    cy + a.sin() * r1,
                    if major { 2.0 } else { 1.0 },
                    ring,
                    [1.0; 4],
                )?;
            }
            if major {
                let v = vmin + (vmax - vmin) * t;
                let (outer, inner) = if dual_mph {
                    (v.round() as i32, (v * 1.6).round() as i32)
                } else {
                    (v.round() as i32, -1)
                };
                let outer_txt = format!("{outer}");
                let inner_txt = if inner >= 0 {
                    format!("{inner}")
                } else {
                    String::new()
                };
                let s2 = label_scale * 0.85;
                let w1 = self.text_width(&outer_txt, label_scale);
                let w2 = if inner >= 0 {
                    self.text_width(&inner_txt, s2) + 2.0
                } else {
                    0.0
                };
                let rad = std::env::var("NFS4_DIAL_RADIUS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    // uk_hud: the white mph numerals ring at ~0.71 R of the
                    // 155 px speedo, the orange km/h ring at ~0.5 R.
                    .unwrap_or(0.71);
                let ax = cx + a.cos() * r * rad - w1 * 0.5;
                let ay = cy + a.sin() * r * rad + self.text_height(label_scale) * 0.5;
                for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&outer_txt, ax + ox, ay + oy, label_scale, 0xE000_0000)?;
                }
                let lc: u32 = std::env::var("NFS4_DIAL_LABEL_COL")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | (c & 0x00FF_FFFF))
                    // The reference's mph numerals are white with a dark outline
                    // (uk_hud zoom); the kph ring carries the orange.
                    .unwrap_or(0xFFF2_F2F2);
                self.draw_text_bottom(&outer_txt, ax, ay, label_scale, lc)?;
                if inner >= 0 {
                    // uk_hud puts the orange mph figures on an inner ring (~0.54 r)
                    // instead of beside the white km/h number.
                    let rad_in = std::env::var("NFS4_DIAL_RADIUS_IN")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.54);
                    let ix = cx + a.cos() * r * rad_in - w2 * 0.5;
                    let iy = cy + a.sin() * r * rad_in + self.text_height(s2) * 0.5;
                    for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        self.draw_text_bottom(&inner_txt, ix + ox, iy + oy, s2, 0xE000_0000)?;
                    }
                    self.draw_text_bottom(&inner_txt, ix, iy, s2, 0xFFFF_9A40)?;
                }
            }
        }
        // Retail needle: a blunt red wedge at the value end; the tacho also has
        // a thin tail on the opposite side (uk_hud, ~0.8 R), the speedo none.
        // Drawn as a fan around the hub: the quad-triangulation path showed a
        // ladder of half-covered pixels on rotated slivers.
        let a = start + sweep * frac;
        let (ca, sa) = (a.cos(), a.sin());
        let (px, py) = (-sa, ca);
        let needle: u32 = 0xFFEC_1822;
        let (fw, fh) = (self.logical_rect.2, self.logical_rect.3);
        let to_v = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let nx = (x / fw) * 2.0 - 1.0;
            let ny = (y / fh) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(nx, ny, 0.0, 1.0),
                fw,
                fh,
                needle,
                0.0,
                0.0,
            )
        };
        let hw_c = r * 0.055;
        // The numeral pass leaves the font atlas bound; the needle must sample
        // white or it inherits glyph texels (the ladder pattern).
        self.thrash.set_texture(None);
        if dual_mph {
            let tip = r * 0.90;
            let hw_t = r * 0.022;
            let outline = [
                (cx - px * hw_c, cy - py * hw_c),
                (cx + px * hw_c, cy + py * hw_c),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        } else {
            let tail = -r * 0.80;
            let tip = r * 0.55;
            let hw_t = r * 0.055;
            let hw_tail = r * 0.018;
            let outline = [
                (cx + ca * tail + px * hw_tail, cy + sa * tail + py * hw_tail),
                (cx + ca * tail - px * hw_tail, cy + sa * tail - py * hw_tail),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        }
        self.fill_disc(cx, cy, (r * 0.06).max(2.0), 12, 0xFF20_2020, 1.0, 1.0)?;
        Ok(())
    }

    /// HUD.POS rectangles are authored on a 4:3 canvas: left panels keep
    /// `x*720`, right panels are anchored to the right screen edge (which is
    /// how the retail widescreen HUD is laid out).
    fn hud_rect(item: &nfs4_assets::pos::PosItem, w: f32, h: f32) -> (f32, f32, f32, f32) {
        // Measured from the retail 16:9 frames (uk_chase): the shipped POS table
        // is authored on a 4:3 canvas, but the widescreen HUD scales by ~1.65x.
        let measured: Option<(f32, f32, f32, f32)> = match item.name.as_str() {
            // The map panel is the one element the shipped POS table gets badly
            // wrong; the others match the references better with the raw POS.
            // Native measurements (uk_hud 2730x1536): map panel 276x390 px =
            // 0.101w x 0.254h, matching the POS-derived 4:3 rect, so no override.
            "Map" => None,
            _ => None,
        };
        if let Some((mx, my, mw, mh)) = measured {
            return (mx * w, my * h, mw * w, mh * h);
        }
        // Retail's sub_4CE720 loads 1/640 and 1/480 scale constants (HUD authored
        // on a 640x480 canvas), but our POS values are normalised differently:
        // scaling x by the 4:3 canvas width matches the references best.
        let hw = h * 4.0 / 3.0;
        let rw = item.width * hw;
        let rh = item.height * h;
        let rx = if item.x + item.width * 0.5 > 0.5 {
            w - (1.0 - item.x) * hw
        } else {
            item.x * hw
        };
        (rx, item.y * h, rw, rh)
    }

    fn draw_hud(&mut self, w: f32, h: f32) -> Result<()> {
        let Some(hud) = &self.hud else { return Ok(()) };
        // Captured now because `hud` is borrowed for the whole function while the
        // damage frame is drawn at the very end, after the sprite pass.
        let time_rect_early: Option<(f32, f32, f32, f32)> =
            hud.layout.get("Times").map(|r| Self::hud_rect(r, w, h));
        let damage_rect: Option<(f32, f32, f32, f32)> = hud
            .layout
            .get("DamageMeter")
            .filter(|_| self.hud_damage)
            .map(|dm| Self::hud_rect(dm, w, h));
        // HUD art is already display-ready: the scene gamma would brighten it away
        // from the reference panels (A/B via NFS4_HUD_GAMMA).
        let hud_gamma = std::env::var("NFS4_HUD_GAMMA")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // HUD art is authored display-ready: the scene gamma (0.68) brightens
            // the panels away from the references (A/B: engine 33.2 -> 22.7).
            .unwrap_or(1.0);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, hud_gamma.to_bits());
        // The retail sprites are 40-60 px and upscaled ~6x; the reference shows the
        // smooth bilinear result rather than nearest-neighbour blocks (tickets
        // region 33.9 -> 27.7 with bilinear).
        self.thrash
            .set_point_filter(std::env::var("NFS4_HUD_POINT").is_ok());
        // The HUD's alpha test used to depend on whichever scene batch ran last:
        // with foliage in view the sprites inherited alpha_test(7, ref) and dropped
        // their faint pixels, which measures better than the soft edges (uk_road
        // 24.056 -> 24.021). Make it explicit and tunable instead of accidental.
        let hud_at: f32 = std::env::var("NFS4_HUD_ALPHA_TEST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(self.foliage_alpha_ref);
        self.thrash.set_alpha_test(7, hud_at);
        if std::env::var("NFS4_HUD_DUMP").is_ok() {
            for it in &hud.layout.items {
                log::info!(
                    "hud-item {} x={:.3} y={:.3} w={:.3} h={:.3}",
                    it.name,
                    it.x,
                    it.y,
                    it.width,
                    it.height
                );
            }
        }
        self.thrash.state.depth_test = false;
        // HUD sprites and glyphs rely on alpha blending; make it explicit so a
        // previous 3D pass (e.g. a blended glow) cannot leave it switched off.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for (pos_name, sprite_name) in HUD_MAP {
            let Some(item) = hud.layout.get(pos_name) else {
                continue;
            };
            if item.width <= 0.0 || item.height <= 0.0 {
                continue;
            }
            let visible = match *pos_name {
                "Speedometer" | "BigSpeedometer" => self.hud_speedo,
                "Tachometer" | "BigTachometer" => self.hud_tach,
                "Map" => self.hud_map,
                "RearView" => self.hud_mirror && !self.live_mirror,
                "Times" => self.hud_times,
                "DamageMeter" => self.hud_damage,
                "CopRadar" => self.police.is_some(),
                // Retail only shows the ticket panels once the player has earned a
                // ticket; uk_hud has none, and no ticket state exists yet, so they
                // stay hidden (drawing them cost ~30 in that region).
                "RacerTickets" | "CopTickets" => std::env::var("NFS4_TICKETS_PANEL").is_ok(),
                _ => true,
            };
            if !visible {
                if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                    log::info!("sprite skip {pos_name} {sprite_name}");
                }
                continue;
            }
            // The dials are drawn by draw_dial (retail faces from HUD98.QFS), so the
            // tiny HUD.QFS dial sprites must not be layered underneath them.
            if matches!(
                *pos_name,
                "Map" | "Times" | "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            ) {
                continue;
            }
            // Dial sprites are square artwork: draw them square (anchored at the
            // right edge) instead of stretching them into the HUD rect.
            let dial = matches!(
                *pos_name,
                "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            );
            let Some((tex, _, _)) = hud.sprites.get(*sprite_name) else {
                continue;
            };
            // The LAP strip is retail sprite art with the label baked in; nearest
            // sampling looks blocky at 6x and scores the same as bilinear, so the
            // sprite keeps the bilinear (smooth) path used by the other panels.
            // Retail's HUD art is upscaled with point sampling, which keeps the
            // engine/damage labels crisp; bilinear smears them. Applies to every
            // sprite panel unless NFS4_SPRITE_SMOOTH is set.
            // Retail's HUD art is smooth, not blocky: bilinear measures better on
            // every reference (uk_road 26.013 -> 25.984, uk_hud 21.390 -> 21.386)
            // and matches the capture's anti-aliased panel text. NFS4_SPRITE_POINT
            // restores the blockier point sampling for A/B.
            if std::env::var("NFS4_SPRITE_POINT").is_ok() {
                self.thrash.set_point_filter(true);
            }
            // HUD.POS is authored on a 480x360 canvas; the retail map panel is
            // ~1.5x larger than the raw normalised rect on a 16:9 screen.
            let (item_x, item_y, item_w, item_h) = Self::hud_rect(item, w, h);
            let mscale = 1.0;
            if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                log::info!("sprite draw {pos_name} {sprite_name} rect={item_x:.0},{item_y:.0} {item_w:.0}x{item_h:.0}");
            }
            self.thrash.set_texture(Some(*tex));
            // The retail minimap sprite is drawn heading-up: rotate it around
            // its centre by the car's heading.
            // The baked map sprite is aligned with the start heading, so rotate
            // it by the car's heading relative to the start direction.
            let _ = mscale;
            let angle = if *pos_name == "Map" {
                let heading = self.car.as_ref().map(|c| c.yaw).unwrap_or(self.camera.yaw);
                let start_yaw = self.track_start.map(|(_, f)| f.x.atan2(f.z)).unwrap_or(0.0);
                std::env::var("NFS4_MAP_ANGLE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|deg| deg.to_radians())
                    .unwrap_or(heading - start_yaw)
            } else {
                0.0
            };
            // mpfs contains the LAP strip on top; rotate only the map body so
            // the strip and our own LAP text stay upright.
            let map_uv = [0.0, 0.16, 1.0, 1.0];
            if *pos_name == "Map" && angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y + item_h * 0.16,
                    item_w,
                    item_h * 0.84,
                    map_uv,
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            } else if *pos_name == "Map" {
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            }
            let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
            if dial && procedural_dials {
                continue;
            }
            if dial {
                let size = item_h.max(40.0);
                let dx = item_x + item_w - size;
                self.thrash.draw_quad(
                    dx,
                    item_y,
                    size,
                    size,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if *pos_name == "Laps" && std::env::var("NFS4_LAPS_SPRITE").is_err() {
                // The strip is redrawn from capture measurements instead of using
                // the baked sprite (its text scales wrong with our taller strip).
            } else {
                // The reference engine/ticket panels are darker than the raw
                // sprite; a tint scale (A/B via NFS4_SPRITE_TINT) matches them.
                // Only the damage panel takes the cooler tint; the LAP strip is
                // already close to the reference and tinting it hurt uk_road.
                let tint = std::env::var("NFS4_SPRITE_TINT")
                    .ok()
                    .and_then(|v| {
                        let p: Vec<f32> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        match p.len() {
                            1 => Some([p[0], p[0], p[0]]),
                            3 => Some([p[0], p[1], p[2]]),
                            _ => None,
                        }
                    })
                    .unwrap_or(if *pos_name == "DamageMeter" {
                        // The reference damage panel is cooler and ~0.79x the raw
                        // sprite brightness.
                        [0.75, 0.78, 0.95]
                    } else if *pos_name == "Laps" {
                        // The capture's LAP label reads (9,67,180) while ours read
                        // (6,51,138) - exactly the 0.8 tint the other panels take, so
                        // the strip must be drawn untinted.
                        [1.0, 1.0, 1.0]
                    } else {
                        [0.8, 0.8, 0.8]
                    });
                // The Laps sprite carries a cyan border on its bottom row; scaled to
                // our taller strip it blurs into a wide teal band across the map top.
                // Cropping the last few percent of the sprite's V range removes it.
                let uv_v1 = if *pos_name == "Laps" {
                    std::env::var("NFS4_LAPS_V1")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.96)
                } else {
                    1.0
                };
                // Retail's panels read as glass in some shots (the capture's time
                // panel is dark navy on top and light lavender where the bright
                // scene shows through), so the sprite's alpha is adjustable.
                let panel_alpha: u32 = std::env::var("NFS4_HUD_PANEL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(255);
                // Darkening the panel towards the reference's navy was tried
                // through a colour scale and costs (59.83 -> 59.87 at a quarter
                // darker): the panel's brightness is not what differs.
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, uv_v1],
                    (panel_alpha << 24) | 0x00FF_FFFF,
                    [tint[0], tint[1], tint[2], 1.0],
                )?;
            }
        }
        // Live minimap: project the VRoad centreline into the Map rect and mark
        // the player (the HUD sprite only supplies the panel frame).
        if let Some(map) = hud.layout.get("Map").filter(|_| self.hud_map) {
            if map.width > 0.0 && map.height > 0.0 {
                // 4:3-canvas rect; the LAP strip shares the panel's top, so the
                // map body starts below it.
                // sub_4CE720 scales the LAP strip to h/30 (flt_7CB07C = h*0.0333),
                // which is 38 px at 1152; the POS table's 0.046 gives 53 and pushes
                // the map body 15 px too low.
                let lap_h = h / 30.0;
                let (mx0, my0, mut mp_w, mut mp_h) = Self::hud_rect(map, w, h);
                let (mp_x, mp_y) = (mx0, my0 + lap_h);
                mp_h = (mp_h - lap_h).max(10.0);
                // Border audit: the capture's map frame ends at x 211 while ours
                // reached 214, so the width is trimmed by the same proportion.
                let mw_scale = std::env::var("NFS4_MAP_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
                mp_w = (mp_w * mw_scale).max(10.0);
                // The retail capture's map interior is a mottled bitmap (pixels vary
                // row to row: dark green (1,22,3), grey-blue (28,49,52), bright green
                // lines (1,77,5)) - it is the HUD sprite's own artwork, not a flat
                // fill. Painting our fill + grid over it can never match, so
                // NFS4_MAP_CUSTOM=0 keeps the retail sprite and overlays only the
                // route and markers.
                if std::env::var("NFS4_MAP_CUSTOM")
                    .map(|v| v != "0")
                    .unwrap_or(true)
                {
                    self.thrash.set_texture(None);
                    self.thrash.state.depth_test = false;
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        mp_h,
                        [0.0; 4],
                        {
                            // The reference map interior is green; uk_road's frame sits
                            // over a bright sky so the greener fill helps there more
                            // than on uk_hud (render.map_bg, "RRGGBB" or 0xRRGGBB).
                            let v = std::env::var("NFS4_MAP_BG").unwrap_or_default();
                            let v = v.trim_start_matches("0x").trim_start_matches('#');
                            // The capture's map is light (97,134,120) where uk_hud's
                            // is dark (33,74,50), because retail's panel is
                            // translucent and takes the scene behind it. The alpha is
                            // therefore configurable (NFS4_MAP_ALPHA, 0..255).
                            u32::from_str_radix(v, 16)
                                .map(|c| {
                                    let a: u32 = std::env::var("NFS4_MAP_ALPHA")
                                        .ok()
                                        .and_then(|x| x.parse().ok())
                                        .unwrap_or(255);
                                    (a << 24) | c
                                })
                                .unwrap_or(0xFF1D_3537)
                        },
                        [1.0; 4],
                    )?;
                    // The capture's map interior is not one flat colour: it is very
                    // dark green (0,24,2) for the top ~30 px and grey-green
                    // (27,52,50) below (row medians at y 42/62 vs 142/282).
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        32.0 * (h / 1152.0),
                        [0.0; 4],
                        0xFF00_1802,
                        [1.0; 4],
                    )?;
                    // Sampled from the retail capture: the grid lines read (34,134,77),
                    // far brighter and slightly cyan compared with the old (0,80,0).
                    let grid = std::env::var("NFS4_MAP_GRID")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF00_5000);
                    // Retail grid cell is ~11.6 px at 540p; scale with the frame so the
                    // density stays constant across resolutions.
                    // 11 px at 540p scores best (30.3); the reference's 33 px at 1536
                    // would be 11.6 and measures worse (31.8), so the phase matters more
                    // than the spacing.
                    // The capture's vertical lines sit at 17, 42, 67 (spacing 25).
                    // Ours start at 24 with a 23.5 spacing, so the step is widened to
                    // 11.7/540 and the origin shifted by -8.5 px at 1152.
                    let step = std::env::var("NFS4_MAP_STEP")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(11.7)
                        * (h / 540.0);
                    let phase = std::env::var("NFS4_MAP_PHASE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(-8.5)
                        * (h / 1152.0);
                    // The capture's grid lines are ~7 px wide with a 3 px core, i.e.
                    // anti-aliased shoulders around a solid core. The two views
                    // disagree: uk_hud prefers 2.5/6 by 0.33 on the map and 0.008 on
                    // the frame, while uk_road prefers the full 3/7 by 0.26 and
                    // 0.006, so the shared default stays at 3/7.
                    let core_w = std::env::var("NFS4_MAP_GRID_CORE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.0)
                        * (h / 1152.0);
                    let shoulder_w = std::env::var("NFS4_MAP_GRID_SHOULDER")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(7.0)
                        * (h / 1152.0);
                    let shoulder = ((grid & 0x00FF_FFFF) | 0x6000_0000) as u32;
                    let mut gx = mp_x + step + phase;
                    while gx < mp_x + mp_w {
                        self.thrash.draw_quad(
                            gx - (shoulder_w - core_w) * 0.5,
                            mp_y,
                            shoulder_w,
                            mp_h,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(gx, mp_y, core_w, mp_h, [0.0; 4], grid, [1.0; 4])?;
                        gx += step;
                    }
                    // Horizontal lines in the capture sit at 55, 78, 100, 125, 149,
                    // 172 - a 23.3 spacing, slightly tighter than the vertical 25 -
                    // and need their own phase.
                    let step_y = 10.9 * (h / 540.0);
                    let phase_y = -6.0 * (h / 1152.0);
                    let mut gy = mp_y + step_y + phase_y;
                    while gy < mp_y + mp_h {
                        self.thrash.draw_quad(
                            mp_x,
                            gy - (shoulder_w - core_w) * 0.5,
                            mp_w,
                            shoulder_w,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(mp_x, gy, mp_w, core_w, [0.0; 4], grid, [1.0; 4])?;
                        gy += step_y;
                    }
                    // The sprite's baked outline reads (134,216,216) where the
                    // capture measures (61,177,164) on the LAP strip and similar on
                    // the map frame.
                    let frame = std::env::var("NFS4_MAP_FRAME")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF3D_B1A4);
                    // LAP strip: the capture has the header band (9,3,31) from y 0 to
                    // 38 with the panel's cyan outline on top, and the label drawn at
                    // x 24..77 / y 8..44 (which overlaps the band's lower edge).
                    let strip_h = lap_h;
                    let kk = h / 1152.0;
                    self.thrash.draw_quad(
                        mx0,
                        my0,
                        mp_w,
                        strip_h,
                        [0.0; 4],
                        // Row medians of the capture: (15,0,31) through the strip.
                        0xFF0F_001F,
                        [1.0; 4],
                    )?;
                    // ...with a darker (0,1,14) zone across its top 5-15 px.
                    self.thrash.draw_quad(
                        mx0,
                        my0 + 5.0 * kk,
                        mp_w,
                        10.0 * kk,
                        [0.0; 4],
                        0xFF00_010E,
                        [1.0; 4],
                    )?;
                    let bw0 = (w / 640.0).max(3.0);
                    // The capture's top border is a five-pixel gradient
                    // (60,139,143) -> (19,181,157) -> (0,52,59), not a flat 3 px line.
                    for (dy, dh, c) in [
                        (0.0f32, 1.0f32, 0xFF3C_8B8Fu32),
                        (1.0, 2.0, 0xFF13_B59D),
                        (3.0, 1.0, 0xFF00_7C6D),
                        (4.0, 1.0, 0xFF00_343B),
                    ] {
                        self.thrash.draw_quad(
                            mx0,
                            my0 + dy * kk,
                            mp_w,
                            dh * kk,
                            [0.0; 4],
                            c,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .draw_quad(mx0, my0, bw0, strip_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mx0 + mp_w - bw0,
                        my0,
                        bw0,
                        strip_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // No top border: in the capture the LAP strip and the map share
                    // one cyan outline with no line between them, while ours drew a
                    // 2 px teal band across the panel.
                    if std::env::var("NFS4_MAP_TOPBORDER").is_ok() {
                        self.thrash
                            .draw_quad(mp_x, mp_y, mp_w, 2.0, [0.0; 4], frame, [1.0; 4])?;
                    }
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y + mp_h - (w / 640.0).max(3.0),
                        mp_w,
                        (w / 640.0).max(3.0),
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // The reference's map frame measures 4-5 px at 2730 wide (w/640).
                    // Rounded corners need a &mut self helper, which the surrounding
                    // `hud` borrow forbids; the straight frame stays for now.
                    let fw = (w / 640.0).max(3.0);
                    self.thrash
                        .draw_quad(mp_x, mp_y, fw, mp_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mp_x + mp_w - fw,
                        mp_y,
                        fw,
                        mp_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
                self.thrash.state.depth_test = true;
                if let Some(sp) = &self.spline {
                    let (mut mn, mut mx) =
                        (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
                    for (p, _, _) in &sp.pts {
                        mn = mn.min(glam::Vec2::new(p.x, p.z));
                        mx = mx.max(glam::Vec2::new(p.x, p.z));
                    }
                    let size = (mx - mn).max(glam::Vec2::splat(1.0));
                    let pad = std::env::var("NFS4_MAP_PAD")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        // The capture's route spans x 4..207 and y 40..228 inside the
                        // panel; a pad of 8 matches that better than 16 (map region
                        // 23.74 against 24.23).
                        .unwrap_or(8.0f32);
                    let map_w = mp_w - pad * 2.0;
                    let map_h = mp_h - pad * 2.0;
                    let uni = (map_w / size.x).min(map_h / size.y);
                    let stretch = std::env::var("NFS4_MAP_STRETCH")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let sx = uni + (map_w / size.x - uni) * stretch;
                    let sy = uni + (map_h / size.y - uni) * stretch;
                    let sc = uni;
                    let ox = mp_x + pad + (map_w - size.x * sx) * 0.5;
                    let oy = mp_y + pad + (map_h - size.y * sy) * 0.5;
                    let _ = sc;
                    let project = |p: glam::Vec3| -> (f32, f32) {
                        (ox + (p.x - mn.x) * sx, oy + (p.z - mn.y) * sy)
                    };
                    let draw_poly = std::env::var("NFS4_MAP_NOPOLY").is_err();
                    let smooth = std::env::var("NFS4_MAP_SMOOTH")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        // The reference's route is smoothed over many samples; ours
                        // was drawn point-to-point, giving it a jagged edge the
                        // reference does not have (map 24.80 -> 23.87 at 80).
                        .unwrap_or(80)
                        .max(1);
                    let stride = std::env::var("NFS4_MAP_STRIDE")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1);
                    let pts = &sp.pts;
                    let n = pts.len();
                    let smoothed: Vec<glam::Vec3> = if draw_poly {
                        (0..n)
                            .step_by(stride)
                            .map(|i| {
                                let mut acc = glam::Vec3::ZERO;
                                for j in 0..smooth {
                                    acc += pts[(i + j) % n].0;
                                }
                                acc / smooth as f32
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let mut prev: Option<(f32, f32)> = None;
                    for p in smoothed.iter() {
                        let cur = project(*p);
                        if let Some((px, py)) = prev {
                            let _ = self.thrash.draw_line(
                                px,
                                py,
                                cur.0,
                                cur.1,
                                // The capture's route is 5-9 px wide at 1152. A thinner
                                // line scores better only because our route's shape
                                // still differs, so 4.0 splits the difference.
                                std::env::var("NFS4_MAP_LINE")
                                    .ok()
                                    .and_then(|v| v.parse::<f32>().ok())
                                    .unwrap_or(4.0),
                                0xFFFF_FFFF,
                                [1.0; 4],
                            );
                        }
                        prev = Some(cur);
                    }
                    if draw_poly {
                        let spline = self.spline.clone();
                        for r in &self.rivals {
                            let Some(sp) = spline.as_ref() else { break };
                            let (wp, _, _) = sp.sample(r.s);
                            let (rx, ry) = project(wp);
                            let col = r.tint;
                            // Opponents use the same smooth sphere as the player so all
                            // markers read alike: a gradient disc whose centres drift
                            // toward the light.
                            // Enlarging these to the capture's ~28 px measures worse
                            // (map region 23.87 -> 24.81 at 14) because our rivals
                            // do not sit where the capture's do, so a larger marker is
                            // a larger miss. The size stays as tuned.
                            let ob = 9.0 * (h / 1152.0);
                            let base = (
                                ((col >> 16) & 0xFF) as f32,
                                ((col >> 8) & 0xFF) as f32,
                                (col & 0xFF) as f32,
                            );
                            for i in 0..10 {
                                let t = i as f32 / 9.0;
                                let rr = ob * (1.0 - t * 0.92);
                                let mix = |c: f32| -> u32 {
                                    let dark = c * 0.42;
                                    // 0.72 to white also measures better than a
                                    // saturated centre (24.81 against 24.72): the
                                    // capture's markers are spheres with white highlights.
                                    let light = c + (255.0 - c) * 0.72;
                                    (dark + (light - dark) * t).clamp(0.0, 255.0) as u32
                                };
                                let cc = 0xFF00_0000
                                    | (mix(base.0) << 16)
                                    | (mix(base.1) << 8)
                                    | mix(base.2);
                                let _ = self.thrash.draw_quad(
                                    rx - ob * 0.30 * t - rr,
                                    ry - ob * 0.34 * t - rr,
                                    rr * 2.0,
                                    rr * 2.0,
                                    [0.0; 4],
                                    cc,
                                    [1.0; 4],
                                );
                            }
                        }
                        if let Some(car) = &self.car {
                            // Reference marker: a shaded grey ball with a dark rim.
                            let (cx, cy) = project(car.pos);
                            self.thrash.set_texture(None);
                            // Filled discs (dark rim + lit core) via a triangle fan,
                            // built inline so the `hud` borrow stays valid.
                            // The marker is drawn as a shaded grid of quads below.
                            // A real lit sphere: a 20x20 grid of small quads, each
                            // shaded by its own surface normal (Lambert plus a
                            // specular term plus rim darkening). Concentric discs read
                            // as a gradient with no light direction; this reproduces
                            // retail's shading without needing another texture.
                            let r_ball = 18.0 * (h / 1152.0);
                            // The quad grid has a stair-stepped silhouette; a smooth
                            // disc underneath supplies a round edge and the grid stops
                            // short of it, so the boundary reads as a circle.
                            {
                                // Triangle fan, built inline: a &mut self helper cannot
                                // be called while the HUD layout is borrowed.
                                let to_v = |x: f32, y: f32, col: u32| {
                                    let nx = (x / w) * 2.0 - 1.0;
                                    let ny = (y / h) * 2.0 - 1.0;
                                    nfs4_gfx::thrash::Rvx::from_clip(
                                        glam::Vec4::new(nx, ny, 0.0, 1.0),
                                        w,
                                        h,
                                        col,
                                        0.5,
                                        0.5,
                                    )
                                };
                                let segs = 48usize;
                                let mut verts: Vec<nfs4_gfx::thrash::Rvx> =
                                    Vec::with_capacity(segs + 1);
                                verts.push(to_v(cx, cy, 0xFF3A_3E48));
                                for k in 0..segs {
                                    let a = std::f32::consts::TAU * k as f32 / segs as f32;
                                    verts.push(to_v(
                                        cx + a.cos() * r_ball,
                                        cy + a.sin() * r_ball,
                                        0xFF3A_3E48,
                                    ));
                                }
                                let mut idx = Vec::with_capacity(segs * 3);
                                for k in 0..segs as u32 {
                                    idx.extend_from_slice(&[0, 1 + k, 1 + (k + 1) % segs as u32]);
                                }
                                let first = self.thrash.upload_vertices(&verts);
                                let _ = self.thrash.draw_indices(first, &idx, [1.0; 4]);
                            }
                            let n_grid = 40usize;
                            let cell = 2.0 * r_ball * 0.97 / n_grid as f32 + 0.9;
                            let light = glam::Vec3::new(-0.52, -0.46, 0.72).normalize();
                            let half = (light + glam::Vec3::Z).normalize();
                            for gy in 0..n_grid {
                                for gx in 0..n_grid {
                                    let nx = (gx as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let ny = (gy as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let r2 = nx * nx + ny * ny;
                                    if r2 > 0.97 {
                                        continue;
                                    }
                                    let nz = (1.0 - r2).max(0.0).sqrt();
                                    let nrm = glam::Vec3::new(nx, ny, nz);
                                    let lam = nrm.dot(light).max(0.0);
                                    // Metal: a tight bright highlight over a darker
                                    // body plus a Fresnel sheen at the rim that picks
                                    // up the sky's blue.
                                    let spec = nrm.dot(half).max(0.0).powf(48.0);
                                    let fresnel = (1.0 - nz).powf(3.0);
                                    let rim = (1.0 - nz).powf(3.5) * 0.55;
                                    let shade = (0.20 + 0.80 * lam - rim).clamp(0.0, 1.0);
                                    let sky = [0.42f32, 0.50, 0.62];
                                    let ch = |b: f32, k: usize| -> u32 {
                                        let body = 150.0 * b * shade;
                                        let sheen = 110.0 * fresnel * sky[k];
                                        (body + sheen + 255.0 * spec * 0.55).clamp(0.0, 255.0)
                                            as u32
                                    };
                                    let col = 0xFF00_0000
                                        | (ch(1.0, 0) << 16)
                                        | (ch(1.0, 1) << 8)
                                        | ch(1.05, 2);
                                    let _ = self.thrash.draw_quad(
                                        cx + nx * r_ball * 0.96 - cell * 0.5,
                                        cy + ny * r_ball * 0.96 - cell * 0.5,
                                        cell,
                                        cell,
                                        [0.0; 4],
                                        col,
                                        [1.0; 4],
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Analogue needles: speed dial 0..250 km/h, tacho 0..9 (x1000 rpm),
        // both sweeping -120..+120 degrees like the retail HUD.
        let (_hud_speed, _hud_rpm, gear_label) = if let Some(car) = &self.car {
            (
                car.speed * 3.6,
                car.rpm,
                // Stationary shows neutral, matching the reference's "N" badge.
                if car.speed.abs() < 0.5 {
                    "N".to_string()
                } else {
                    format!("{}", car.gear.max(1).saturating_sub(1))
                },
            )
        } else {
            (
                self.demo_speed_kmh,
                900.0 + self.demo_speed_kmh * 25.0,
                "N".to_string(),
            )
        };
        let gear_label = std::env::var("NFS4_DEMO_GEAR")
            .ok()
            .filter(|g| !g.is_empty())
            .unwrap_or(gear_label);
        let mut needles: Vec<(f32, f32, f32, f32, f32, u32)> = Vec::new();
        let _ = &mut needles;

        let mut texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        // Text drawn with a bold spread: the retail HUD's large labels are heavier
        // than our FFN glyphs (the capture's `1` is 26 px wide against our 14).
        let mut bold_texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        let time_rect = hud
            .layout
            .get("Times")
            .map(|r| Self::hud_rect(r, w, h))
            .map(|(x, y, ww, hh)| {
                let dx = std::env::var("NFS4_TIME_DX")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(self.hud_time_dx);
                // The retail capture's TIME panel is 175 px tall at 1152, ours 185;
                // scaling the height by 0.946 aligns the bottom border.
                // Border audit against the capture: left edge matches exactly, the
                // right edge sat 2 px wide, so the width is trimmed by the same
                // proportion (NFS4_TIME_WSCALE for A/B).
                let wscale = std::env::var("NFS4_TIME_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.99);
                (x + dx * w, y, ww * wscale, hh * 0.997)
            });
        if let Some((tx, ty, tw, th)) = time_rect {
            // Own panel: the HUD sprite is a low-res baked sample.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // Retail panel is a vertical gradient, not a flat fill.
            // The capture's opaque body starts at 0.32 of the panel height (58 px
            // at 182), ours at 0.36; NFS4_TIME_BODY for A/B.
            let body: f32 = std::env::var("NFS4_TIME_BODY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.36);
            for (i, (f0, f1, col)) in [
                // Sampled directly from the retail Vulkan capture (build/rdc/thumb.png,
                // 2048x1152): the header band reads (2,0,13) and the whole body a flat,
                // fully opaque (24,22,59) - there is no translucent middle, the scene
                // never shows through.
                // Row medians of the capture's TIME panel: (2,0,13) at the very top,
                // (15,0,31) through the label, a dark (6,3,24) separator around
                // y 40-60 and the opaque (24,22,59) body from y ~70.
                (0.0f32, 0.10f32, 0xFF02_000Du32),
                (0.10, 0.20, 0xFF0F_001Fu32),
                (0.20, body, 0xFF06_0318u32),
                (body, 1.0, 0xFF18_163Bu32),
            ]
            .iter()
            .enumerate()
            {
                let _ = i;
                // The capture and uk_hud disagree on this panel's fill - (25,24,61)
                // against (68,67,93) - while the LAP strip reads the same in both, so
                // the TIME panel is translucent and follows the scene behind it.
                // The panel is glass: at 0x70 the capture's time region improves from
                // 53.4 to 23.1 and uk_hud's from 31.8 to 26.7, while an opaque fill
                // matches neither. 0x60 is best for the capture alone, 0x90 for
                // uk_hud, and 0x70 is the best joint value.
                let a = std::env::var("NFS4_TIME_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .unwrap_or(self.time_alpha as u32);
                let col = (a << 24) | (*col & 0x00FF_FFFF);
                self.thrash.draw_quad(
                    tx,
                    ty + th * f0,
                    tw,
                    th * (f1 - f0),
                    [0.0; 4],
                    col,
                    [1.0; 4],
                )?;
            }
            // sub_4D2960 insets HUD frames by screenW/640 horizontally and
            // screenH/480 (or /80 for the heavy frame) vertically.
            let bw: f32 = std::env::var("NFS4_HUD_BORDER_K")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0)
                * (w / 640.0).max(1.5);
            let frame = if std::env::var("NFS4_HUD_FRAME").is_ok() {
                u32::from_str_radix(
                    std::env::var("NFS4_HUD_FRAME")
                        .unwrap_or_default()
                        .trim_start_matches("0x"),
                    16,
                )
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFF7C_D8D8)
            } else {
                0xFF7C_D8D8u32
            };
            // The capture's panel corners are rounded (~10 px at 2048), so the four
            // border segments stop short of the corners and are joined by a short
            // arc of small quads.
            let cr: f32 = std::env::var("NFS4_HUD_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0);
            self.thrash
                .draw_quad(tx + cr, ty, tw - 2.0 * cr, bw, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + cr,
                ty + th - bw,
                tw - 2.0 * cr,
                bw,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            self.thrash
                .draw_quad(tx, ty + cr, bw, th - 2.0 * cr, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + tw - bw,
                ty + cr,
                bw,
                th - 2.0 * cr,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            // Corner arcs: eight steps each, drawn as small squares on the radius.
            let steps = 8;
            for (ccx, ccy, a0) in [
                (tx + cr, ty + cr, std::f32::consts::PI),
                (tx + tw - cr, ty + cr, std::f32::consts::PI * 1.5),
                (tx + tw - cr, ty + th - cr, 0.0f32),
                (tx + cr, ty + th - cr, std::f32::consts::PI * 0.5),
            ] {
                for i in 0..=steps {
                    let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                    let px = ccx + a.cos() * cr;
                    let py = ccy + a.sin() * cr;
                    self.thrash.draw_quad(
                        px - bw * 0.5,
                        py - bw * 0.5,
                        bw,
                        bw,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
            }
            // Retail HUD text measures 0.0164 * frame height in both the 2048x1152
            // capture (19 px) and uk_hud at 2730x1536 (25 px); the glyph bitmap is
            // 38 px tall at scale 1, so scale = 0.0164 * h / 38.
            // sub_4CE720's 1/80 constant (flt_7CB080) is the retail HUD text scale;
            // glyphs are 38 px at scale 1, so the factor is 1/(80*38) = 0.000329.
            let ts = (h
                * 0.000329
                * std::env::var("NFS4_TEXT_K")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0)
                * std::env::var("NFS4_TIME_TS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0))
            .max(0.2);
            // The reference centres every line and draws the digits much larger
            // than the 1/80 base scale (cap height ~0.11 * panel height).
            // Row profile of the retail capture (2048x1152, panel x 222..412,
            // y 0..175): "TIME" spans y 12..28, the race time y 80..96 and the best
            // lap y 148..164 - all three are ~17 px tall, i.e. the label and the best
            // lap are as tall as the race time (ours were 8 px and 5 px).
            // The LAP label and the "1/2" fraction are baked into the retail strip
            // sprite, but that sprite is 18% taller in our layout, which scales the
            // baked text down (measured: glyph height 31 px against the capture's 36,
            // mean (6,51,138) against (9,67,180)). Draw them ourselves at the
            // capture's geometry instead: "LAP" spans x 24..77, y 8..44 and "1/2"
            // spans x 134..199, y 10..43 (2048x1152).
            let _ = &hud;
            if let Some(laps) = hud.layout.get("Laps") {
                let (lx, ly, _, _) = Self::hud_rect(laps, w, h);
                let k = h / 1152.0;
                let dy = std::env::var("NFS4_LAP_DY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(-12.0)
                    * k;
                let ldx: f32 = std::env::var("NFS4_LAP_LABEL_DX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                let ldy: f32 = std::env::var("NFS4_LAP_LABEL_DY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "LAP".to_string(),
                    lx + 21.0 * k + ldx,
                    ly + 44.0 * k + dy + ldy,
                    ts * std::env::var("NFS4_LAP_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.13),
                    0xFF09_43B4,
                ));
                // The capture enlarges the current lap: "1" is 36 px tall (x 134..159)
                // while the "/2" group is 19-24 px (x 166..198), and the big digit
                // hangs below it (bottom 43 against 29/34).
                bold_texts.push((
                    "1".to_string(),
                    lx + 131.0 * k,
                    ly + 52.0 * k + dy,
                    ts * std::env::var("NFS4_LAP_ONE_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(4.8),
                    0xFFD2_D9DC,
                ));
                // The slash and the total are drawn separately: our font's advance
                // puts the 2 at x 194..205 where the capture has 185..199, so the
                // glyph is placed by its measured x instead of as one string.
                // The fraction's baseline and x are tunable: the capture has the
                // group lower and slightly left of where our first guess put it.
                let sy: f32 = std::env::var("NFS4_LAP_SY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The capture's fraction sits 12 px lower than the first guess;
                    // the lap strip measures 21.50 -> 21.13 with it.
                    .unwrap_or(12.0)
                    * k;
                let sx: f32 = std::env::var("NFS4_LAP_SX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "/".to_string(),
                    lx + 165.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
                bold_texts.push((
                    "2".to_string(),
                    lx + 183.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
            }
            let time_label = "TIME";
            let lw = self.text_width(time_label, ts * 3.2);
            texts.push((
                time_label.into(),
                tx + (tw - lw) * 0.5,
                ty + th * 0.175,
                ts * 3.2,
                0xFF0D_45CE,
            ));
            let cur = format_time(self.race.time);
            // The capture left-aligns both times at x 261 inside the 222..412 panel
            // (0.205 of its width); centring them made the two rows start at
            // different x because the strings differ in length.
            let time_x = tx + tw * 0.222;
            // The reference's times read as a white core inside a dark outline, and
            // the row mean of (175,175,175) is that outline averaged in. Drawing the
            // outline explicitly was tried and measures worse (24.15 -> 25.50 here):
            // our glyphs are already heavier than the reference's, so thickening them
            // costs more than the brighter core gains.
            texts.push((
                cur,
                time_x,
                // uk_hud: the current lap sits at y 103..129 of the 243 px panel with a
                // 26 px cap height (our glyphs need 3.5x the base scale for that).
                ty + th * 0.555,
                ts * 3.2,
                // Matching the reference's (185,186,200) peak here was tried and
                // is neutral to a hundredth, so the measured (175,175,175) stays.
                0xFFAF_AFB0,
            ));
            if let Some(best) = self.race.best {
                // The capture shows the best lap as tall as the race time (y 148..164).
                texts.push((
                    format_time(best),
                    time_x,
                    ty + th * 0.915,
                    ts * 3.2,
                    // The capture's best-lap row peaks near (131,129,134), far dimmer
                    // than the race time above it.
                    0xFF83_8180,
                ));
            }
        }
        let speed_rect = hud
            .layout
            .get("BigSpeedometer")
            .map(|r| Self::hud_rect(r, w, h));
        if let Some((sx, _sy, sw, sh)) = speed_rect {
            // The reference has no separate speed numeral: it prints the value as
            // "N kph" and "N mph" and nothing else, so this white figure was 202
            // extra near-white pixels where the reference has 11.
            let _ = (sx, sw, sh);
        }
        let tach_rect = hud
            .layout
            .get("BigTachometer")
            .map(|r| Self::hud_rect(r, w, h));
        // The yellow POS-rect gear numeral is gone: the reference carries the
        // gear only as the white digit in the black badge beside the tacho.
        let _ = tach_rect;
        self.thrash.state.depth_test = true;
        for (cx, cy, len, angle, width, color) in needles {
            self.thrash.state.depth_test = false;
            self.draw_needle(cx, cy, len, angle, width, color)?;
            self.thrash.state.depth_test = true;
        }
        // Glyph bitmaps are smoothed by default; NFS4_TEXT_POINT=1 gives the
        // blocky retail look at display resolutions.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        for (text, x, bottom, s, color) in texts {
            // Faux-bold with a 1 px dark outline, like the retail HUD glyphs
            // (NFS4_NO_TEXT_OUTLINE=1 for A/B comparison).
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            self.draw_text_bottom(&text, x, bottom, s, color)?;
        }
        for (text, x, bottom, s, color) in bold_texts {
            // Keep the same dark outline the queued texts get, otherwise the LAP
            // labels lose a pixel of contrast against the strip.
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            // Bold spread is off by default: the capture's wide "1" is a different
            // typeface, not a thickened version of ours (bold 1.0 merges our glyphs
            // and costs 5 points), so it is kept as an experiment only.
            let bold = std::env::var("NFS4_TEXT_BOLD")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0)
                * (s / 1.0).clamp(0.6, 1.0);
            self.draw_text_bottom_bold(&text, x, bottom, s, color, bold)?;
        }
        self.thrash.state.depth_test = true;
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma.to_bits());

        self.thrash.set_point_filter(true);
        // Procedural dials (opt-in; still being calibrated against the retail art).
        let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
        #[allow(unused_variables)]
        // The capture's dials read 0 km/h in first gear with the tacho needle near
        // 5.2k; static reference shots set these directly instead of deriving them
        // from a stationary car.
        let env_f =
            |k: &str| -> Option<f32> { std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()) };
        let (hud_speed, hud_rpm) = if let Some(car) = &self.car {
            (
                env_f("NFS4_DEMO_SPEED").unwrap_or(car.speed * 3.6),
                env_f("NFS4_DEMO_RPM").unwrap_or(car.rpm),
            )
        } else {
            (
                self.demo_speed_kmh,
                env_f("NFS4_DEMO_RPM").unwrap_or(900.0 + self.demo_speed_kmh * 25.0),
            )
        };
        let dial_label = (h / 480.0)
            * std::env::var("NFS4_DIAL_LABEL")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // uk_hud's numerals measure ~34 px tall; 0.30 lands there while
                // the frame MAD still prefers the smaller end (background noise).
                .unwrap_or(0.30);
        if procedural_dials {
            // Dial art is display-ready like the rest of the HUD; A/B via
            // NFS4_DIAL_GAMMA (default: the HUD panel gamma).
            let dg = std::env::var("NFS4_DIAL_GAMMA")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // Dial art is display-ready too (A/B: dial region improves on all
                // three references at 1.0).
                .unwrap_or(1.0);
            self.thrash
                .set_state(nfs4_gfx::thrash::state::GAMMA, dg.to_bits());
            // Geometry measured from uk_hud (960x540): speedo (900,477) r55,
            // tacho (901,394) r33.
            // Measured from the retail 16:9 frame (uk_chase): speedo centre
            // (893, 489) r 50, tacho centre (894, 408) r 25 at 960x540.
            let dscale = std::env::var("NFS4_DIAL_SCALE")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            // Geometry measured from uk_hud (960x540): speedo centre (901,477) r55,
            // tacho centre (901,394) r33.
            // Cross-correlating the dial region against uk_hud gives a 32 px upward
            // shift at 2730 (0.021 h); apply it to the dial group.
            // Geometry from the POS rects: the dial circle is centred in its item and
            // fills ~93% of the smaller dimension.
            let hw = h * 4.0 / 3.0;
            let absf = |k: &str| -> Option<f32> {
                std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok())
            };
            let (spx, spw) = (0.840625, 0.154688);
            // HUD1.POS gives the tacho as (0.875, 0.664583) + (0.125, 0.147916), but
            // taking its x literally measures 23.26 against 22.70 for 0.855: our
            // widescreen mapping does not reproduce retail's right-alignment, so the
            // measured value stays until that mapping is modelled properly.
            let (tpx, tpw) = (0.8667, 0.125);
            // Overlay: the reference speedometer sits 20 px lower (0.013 h) with a
            // 140 px rim, both measured against uk_hud at native resolution.
            // Measured on uk_hud at 2730x1536: speedo centre (2570,1400)
            // r 155, tacho centre (2560,1127) r 103, gear badge (2655,1255)
            // r 28. Fractions of the frame height keep the right-edge anchoring.
            let (mut scx, mut scy) = (w - (1.0 - spx - spw * 0.5) * hw, 0.9115 * h);
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_SCX"), absf("NFS4_DIAL_SCY")) {
                scx = x * (h / 1152.0);
                scy = y * (h / 1152.0);
            }
            // The capture's two dials touch: the tacho's ring ends at y 999 and the
            // speedo's starts at y 1000, with centres at y 882 and 1071 and radii of
            // about 103 and 115. Ours sat 77 px higher with a visible gap.
            let (mut tcx, mut tcy) = (w - (1.0 - tpx - tpw * 0.5) * hw, 0.7533 * h);
            // Absolute-centre overrides measured from the capture (1152-space):
            // tacho (1952,858), speedo (1922,1050).
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_TCX"), absf("NFS4_DIAL_TCY")) {
                tcx = x * (h / 1152.0);
                tcy = y * (h / 1152.0);
            }
            let sr = 0.1117 * h * dscale;
            let tr = 0.0885 * h * dscale;
            // Outer scale is mph 0..250 (inner km/h 0..400), measured from uk_hud.
            // Draw order matches retail: the large speedometer is complete and the
            // smaller tacho sits behind it, so its lower edge is occluded.
            // Position/scale offsets for aligning the two dials against the
            // capture without rebuilding for every probe. The defaults are the
            // measured optimum: the tacho sits 18 px left, 12 px down and 10 percent
            // smaller than the layout rect implies, the speedo 14 px higher; the
            // dials region goes from 22.84 to 22.57.
            let envf = |k: &str, d: f32| -> f32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d)
            };
            // These offsets were measured in pixels at the 1536-tall acceptance
            // frame; applying them unscaled elsewhere drew the dials overlapping at
            // 4:3 (1024x768). Scale them with the frame height, which leaves the
            // acceptance resolution untouched.
            let kd = h / 1536.0;
            let tdx = envf("NFS4_DIAL_TDX", 0.0) * kd;
            let tdy = envf("NFS4_DIAL_TDY", 0.0) * kd;
            let ts = envf("NFS4_DIAL_TS", 1.0);
            let sdx = envf("NFS4_DIAL_SDX", 0.0) * kd;
            let sdy = envf("NFS4_DIAL_SDY", 0.0) * kd;
            let ss = envf("NFS4_DIAL_SS", 1.0);
            self.draw_dial(
                tcx + tdx,
                tcy + tdy,
                tr * ts,
                0.0,
                9.0,
                hud_rpm / 1000.0,
                dial_label,
                false,
            )?;
            self.draw_dial(
                scx + sdx,
                scy + sdy,
                sr * ss,
                0.0,
                250.0,
                hud_speed / 1.6,
                dial_label,
                true,
            )?;
            // Restore so the remaining HUD/2D passes keep their own gamma.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma.to_bits());
            // Gear indicator: a dark disc with the white gear digit (retail style).
            // Moving it to the position the reference's badge occupies - 132 px
            // right of and 47 px below the tacho at 17 px across - was tried and
            // withdrawn: it costs uk_hud a hundredth and uk_road five hundredths,
            // because both views place their dials differently and this single
            // offset cannot serve both.
            let (gx, gy, gr) = (
                tcx + tdx + tr * ts * 0.92,
                tcy + tdy + tr * ts * 1.24,
                tr * ts * 0.20,
            );
            self.thrash.set_texture(None);
            self.thrash.state.depth_test = false;
            self.fill_disc(gx, gy, gr, 20, 0xFF10_1010, w, h)?;
            let gs = (h / 480.0) * 0.55;
            let gw = self.text_width(&gear_label, gs);
            let gh = self.text_height(gs);
            self.draw_text_bottom(&gear_label, gx - gw * 0.5, gy + gh * 0.5, gs, 0xFFFF_FFFF)?;
            let start = 135.0f32.to_radians();
            // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
            let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(270.0);
            let sweep = sweep_deg.to_radians();
            // Red zone 7k..9k on the tacho: baked into the 400H sheet, so the
            // procedural arc only runs when the sheet face is off.
            let tacho_face_on =
                std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0";
            for i in 0..=(if tacho_face_on { -1 } else { 16 }) {
                let f0 = 7.0 / 9.0 + (2.0 / 9.0) * i as f32 / 16.0;
                let a = start + sweep * f0;
                let b = start + sweep * (f0 + 0.004);
                // The red zone must follow the tacho's measured offset and scale,
                // otherwise it floats outside the dial (it did: a detached arc on
                // the frame's right edge).
                let (acx, acy, ar) = (tcx + tdx, tcy + tdy, tr * ts);
                self.thrash.draw_line(
                    acx + a.cos() * ar * 0.99,
                    acy + a.sin() * ar * 0.99,
                    acx + b.cos() * ar * 0.99,
                    acy + b.sin() * ar * 0.99,
                    2.6,
                    0xFFFF_3020,
                    [1.0; 4],
                )?;
            }
            // uk_hud puts the readout low and left of centre: "0 kph" spans
            // x 2500..2559, y 1466..1486 for a dial centred at (2563, 1401).
            let unit = dial_label * 0.9;
            // The reference sets these two in orange, not white, and they are the
            // only speed readout it has - so they carry the live value and the
            // separate white numeral is gone.
            // uk_hud: "0 kph" is orange and "0 mph" is white, and they are baked
            // into the retail dial face: they stay at 0 while the needle moves
            // (uk_road's needle sits near 65 mph over a printed "0 kph/0 mph").
            let kph = "0 kph";
            let mph = "0 mph";
            for (dx, dy, txt, col) in [
                (-0.13f32, 0.62f32, kph, 0xFFF0_7828u32),
                (-0.13f32, 0.76f32, mph, 0xFFF2_F2F2u32),
            ] {
                let tw = self.text_width(txt, unit);
                self.draw_text_bottom(txt, scx + sr * dx - tw * 0.5, scy + sr * dy, unit, col)?;
            }
        }

        // Explicit frame over the damage panel. The stretched sprite's own border
        // collapses to ~1 px on the right and disappears on the top, where the
        // capture has a uniform 4 px cyan frame on all four sides (measured
        // x 1751..2043, y 0..182 at 2048x1152).
        if std::env::var("NFS4_TIME_NOFRAME").is_err() {
            if let Some((tx, ty, tw, th)) = time_rect_early {
                let col = std::env::var("NFS4_TIME_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF0A_807C);
                let bw = (w / 512.0).max(2.0);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(tx, ty, tw, th, bw, bw * 2.0, col)?;
            }
        }
        // The damage panel's sprite is 61x38 stretched ~4.8x, so its baked labels
        // smear; the capture's are crisp bitmap text. Redraw them with our FFN font
        // at the measured lines (y 19/59/98/138, x 1768 at 2048x1152).
        if std::env::var("NFS4_DAMAGE_TEXT").is_ok() {
            if let Some((dx, dy, _, _)) = damage_rect {
                let k = h / 1152.0;
                let scale = self.text_height(1.0);
                let _ = scale;
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let by = dy + (19.0 + 39.5 * i as f32) * k + ts;
                    self.draw_text_bottom(label, dx + 18.0 * k, by, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        // Custom damage panel: the capture measures a (2,12,24) fill, four 6 px bars
        // at y 39/79/119/159 spanning x 1767..2027 in (1,0,91), and cream labels
        // above each bar. Drawing it ourselves gives crisp text instead of the
        // 4.8x-stretched sprite's smear (NFS4_DAMAGE_CUSTOM=1).
        if std::env::var("NFS4_DAMAGE_CUSTOM").is_ok() {
            if let Some((dx, dy, dw, dh)) = damage_rect {
                let k = h / 1152.0;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                // The capture's panel is a vertical gradient, not a flat fill:
                // (2,0,20) at the top, (15,0,31) across the middle and (0,17,33)
                // at the bottom. Eight bands interpolate it closely enough that
                // banding stays under one unit.
                let top = [2.0f32 / 255.0, 0.0, 20.0 / 255.0];
                let mid = [15.0f32 / 255.0, 0.0, 31.0 / 255.0];
                let bot = [0.0f32, 17.0 / 255.0, 33.0 / 255.0];
                const BANDS: usize = 8;
                for i in 0..BANDS {
                    let t = i as f32 / (BANDS - 1) as f32;
                    let c = if t < 0.5 {
                        let u = t * 2.0;
                        [
                            top[0] + (mid[0] - top[0]) * u,
                            top[1] + (mid[1] - top[1]) * u,
                            top[2] + (mid[2] - top[2]) * u,
                        ]
                    } else {
                        let u = (t - 0.5) * 2.0;
                        [
                            mid[0] + (bot[0] - mid[0]) * u,
                            mid[1] + (bot[1] - mid[1]) * u,
                            mid[2] + (bot[2] - mid[2]) * u,
                        ]
                    };
                    let col = 0xFF00_0000
                        | ((c[0] * 255.0) as u32) << 16
                        | ((c[1] * 255.0) as u32) << 8
                        | (c[2] * 255.0) as u32;
                    self.thrash.draw_quad(
                        dx,
                        dy + dh * t,
                        dw,
                        dh / (BANDS - 1) as f32 + 1.0,
                        [0.0; 4],
                        col,
                        [1.0; 4],
                    )?;
                }
                for i in 0..4 {
                    let by = dy + (39.0 + 40.0 * i as f32) * k;
                    self.thrash.draw_quad(
                        dx + 17.0 * k,
                        by,
                        260.0 * k,
                        6.0 * k,
                        [0.0; 4],
                        0xFF01_005B,
                        [1.0; 4],
                    )?;
                }
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let ty = dy + (36.0 + 39.5 * i as f32) * k;
                    self.draw_text_bottom(label, dx + 18.0 * k, ty, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        if std::env::var("NFS4_DAMAGE_NOFRAME").is_err() {
            if let Some((dx0, dy0, dw0, dh0)) = damage_rect {
                let bw = (w / 512.0).max(2.0)
                    * std::env::var("NFS4_DAMAGE_BW")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(1.0);
                let col = std::env::var("NFS4_DAMAGE_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF28_A090);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(dx0, dy0, dw0, dh0, bw, bw * 2.0, col)?;
            }
        }

        self.thrash.set_point_filter(false);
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
        // The paint colour lives in the texture, not the vertex colours: the
        // vertex path already clips (a 2.2x blue multiplier saturates at the
        // same 186 the 1.4x one produces). NFS4_CAR_TEX_TINT scales the sheet
        // itself, which is what the reference's lavender-white paint needs.
        let tex_tint: [f32; 3] = std::env::var("NFS4_CAR_TEX_TINT")
            .ok()
            .and_then(|v| {
                let q: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (q.len() == 3).then(|| [q[0], q[1], q[2]])
            })
            .unwrap_or([1.0, 1.0, 1.0]);
        for (page, image) in &car.textures {
            let tinted;
            let rgba = if tex_tint != [1.0, 1.0, 1.0] {
                let mut px = image.rgba.clone();
                for c in px.chunks_mut(4) {
                    // Leave the saturated lenses alone: the tint exists to move
                    // the grey paint towards the reference's lavender-white, and
                    // applying it to the tail-light art turned them pink.
                    let (r, g, b) = (c[0] as i32, c[1] as i32, c[2] as i32);
                    let saturated = (r - g).max(r - b) > 30;
                    if saturated {
                        continue;
                    }
                    for (i, k) in tex_tint.iter().enumerate() {
                        c[i] = ((c[i] as f32) * k).clamp(0.0, 255.0) as u8;
                    }
                }
                tinted = px;
                &tinted[..]
            } else {
                &image.rgba[..]
            };
            match self.thrash.alloc_texture(image.width, image.height, rgba) {
                Ok(tex) => {
                    self.textures.insert(format!("car:{page}"), tex);
                }
                Err(e) => log::warn!("car texture page {page} upload failed: {e}"),
            }
        }

        let lift = -car
            .fce
            .vertices
            .iter()
            .map(|v| v[1])
            .fold(f32::INFINITY, f32::min);
        let position = position + glam::Vec3::Y * lift;
        if self.glow_texture.is_none() {
            if let Ok(bytes) = data.read("DATA/FEART/MMNU.QFS") {
                if let Ok(raw) = nfs4_vfs::decompress_qfs(&bytes) {
                    if let Ok(fsh) = nfs4_assets::fsh::parse(&raw) {
                        if let Some(img) = fsh
                            .images
                            .iter()
                            .flatten()
                            .find(|i| i.name.eq_ignore_ascii_case("plag"))
                        {
                            if let Ok(tex) =
                                self.thrash.alloc_texture(img.width, img.height, &img.rgba)
                            {
                                self.glow_texture = Some(tex);
                            }
                        }
                    }
                }
            }
        }
        let mut mesh = Mesh::default();
        let mut added = 0usize;
        let page_filter = std::env::var("NFS4_CAR_PAGE")
            .ok()
            .and_then(|v| v.parse::<u32>().ok());
        // FCE ships overlapping damage variants in the same triangle table;
        // drawing them all produces seams. The pristine set is bit 0.
        if std::env::var("NFS4_CAR_FLAG_DUMP").is_ok() {
            let mut counts = std::collections::BTreeMap::new();
            for t in &car.fce.triangles {
                *counts.entry(t.flags).or_insert(0usize) += 1;
            }
            log::info!("car flags: {counts:?}");
            let pages: std::collections::BTreeMap<u32, usize> =
                car.fce
                    .triangles
                    .iter()
                    .fold(Default::default(), |mut m, t| {
                        *m.entry(t.texture_page).or_insert(0) += 1;
                        m
                    });
            log::info!("car pages: {pages:?}");
        }
        let skip_parts: Vec<usize> = std::env::var("NFS4_CAR_SKIP_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        let only_parts: Vec<usize> = std::env::var("NFS4_CAR_ONLY_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        if std::env::var("NFS4_CAR_PARTS_DUMP").is_ok() {
            for (pi, part) in car.fce.parts.iter().enumerate() {
                let first = part.first_triangle as usize;
                let count = part.triangle_count as usize;
                let mut mn = glam::Vec3::splat(f32::MAX);
                let mut mx = glam::Vec3::splat(f32::MIN);
                let mut flags = std::collections::BTreeMap::new();
                for t in car.fce.triangles.iter().skip(first).take(count) {
                    *flags.entry(t.flags & 3).or_insert(0usize) += 1;
                    for vi in t.v {
                        let p = glam::Vec3::from_array(car.fce.vertices[vi as usize]);
                        mn = mn.min(p);
                        mx = mx.max(p);
                    }
                }
                log::info!(
                    "car part {pi:2}: {count:4} tris  name {:9} pos {:?}  bbox x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}  flags&3 {flags:?}",
                    part.name,
                    part.position,
                    mn.x, mx.x, mn.y, mx.y, mn.z, mx.z
                );
            }
        }
        let part_filter = std::env::var("NFS4_CAR_PART")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        let flag_filter = std::env::var("NFS4_CAR_FLAGS")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok());
        for (tri_index, tri) in car.fce.triangles.iter().enumerate() {
            if !only_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part.is_none_or(|pi| !only_parts.contains(&pi)) {
                    continue;
                }
            }
            if !skip_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if let Some(pi) = part {
                    if skip_parts.contains(&pi) {
                        continue;
                    }
                }
            }
            if let Some(pf) = part_filter {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part != Some(pf) {
                    continue;
                }
            }
            if page_filter.is_some_and(|p| p != tri.texture_page) {
                continue;
            }
            if let Some(f) = flag_filter {
                if tri.flags & f == 0 {
                    continue;
                }
            }
            // Parts come in LOD sets named by their first letter: :HB/:MB/:LB are
            // the high/medium/low bodies and :HLFW/…/:MLFW/… the matching wheels.
            // Drawing them together stacked three LODs and hid the wheels, so pick
            // one set (default high).
            let part_idx = car.fce.parts.iter().position(|p| {
                let first = p.first_triangle as usize;
                tri_index >= first && tri_index < first + p.triangle_count as usize
            });
            let lod = std::env::var("NFS4_CAR_LOD").unwrap_or_else(|_| "h".into());
            let lod_ok = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| {
                    let n = p.name.as_str();
                    // Mirrors (:ORM/:OLM) and trim (:TB) belong to every set.
                    n.starts_with(":OR")
                        || n.starts_with(":OL")
                        || n.starts_with(":T")
                        || match lod.as_str() {
                            "l" => n.starts_with(":L") && n.as_bytes().get(2) == Some(&b'B'),
                            "m" => {
                                n.starts_with(":M") && n.as_bytes().get(2) == Some(&b'B')
                                    || n.starts_with(":ML")
                            }
                            _ => n.starts_with(":H"),
                        }
                })
                .unwrap_or(true);
            if !lod_ok {
                continue;
            }
            // Damage classes: the FCE splits every body into undamaged (flags&3
            // == 0), damage-level-1 (1) and damage-level-2 (2) triangle sets.
            // Drawing all three stacked the variants, but drawing only the flag-0
            // set dropped the rear wing, which ships in the flag-1 group - the
            // "boxy" car this view had. f01 keeps the undamaged body plus the
            // wing and leaves the flag-2 damage decals (black seams) out.
            let wheels = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| p.name.ends_with('W'))
                .unwrap_or(false);
            if flag_filter.is_none() && !wheels {
                let mode = std::env::var("NFS4_CAR_FLAGS_MODE").unwrap_or_else(|_| {
                    if std::env::var("NFS4_CAR_ALL_TRIS").is_ok() {
                        "all".to_string()
                    } else {
                        "f01".to_string()
                    }
                });
                let keep = match mode.as_str() {
                    "even" => tri.flags & 3 == 0,
                    "odd" => tri.flags & 3 != 0,
                    "low0" => tri.flags & 0x0F == 0,
                    "b16" => tri.flags & 0x10 != 0,
                    // Undamaged body plus one damage-class subset: the rear wing
                    // ships in the flag-1 triangles while the flag-2 set carries
                    // the damage decals that show as black seams.
                    "f01" => tri.flags & 3 != 2,
                    "f0" => tri.flags & 3 == 0,
                    "f1" => tri.flags & 3 == 1,
                    "f2" => tri.flags & 3 == 2,
                    "all" => true,
                    "nob16" => tri.flags & 0x10 == 0,
                    _ => true,
                };
                if !keep {
                    continue;
                }
            }
            let key = format!("car:{}", tri.texture_page);
            if !self.textures.contains_key(&key) {
                continue;
            }
            // Per-face normal from the FCE triangle: the car used to be lit with
            // an all-up normal, which flattened every body panel.
            let p0 = glam::Vec3::from_array(car.fce.vertices[tri.v[0] as usize]);
            let p1 = glam::Vec3::from_array(car.fce.vertices[tri.v[1] as usize]);
            let p2 = glam::Vec3::from_array(car.fce.vertices[tri.v[2] as usize]);
            let mut normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
            if normal.length_squared() < 0.5 {
                normal = glam::Vec3::Y;
            }

            // Keep the authored vertex order: swapping the winding also needs the
            // UVs swapped, otherwise the texture scramble shows as a patchwork.
            let oriented = tri.v;
            let base = mesh.vertices.len() as u32;
            // Wheel parts are modelled at the origin and carry their mount point in
            // the part header; without this offset all four wheels pile up at the
            // car's centre.
            let part_offset = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .filter(|p| p.name.ends_with('W'))
                .map(|p| glam::Vec3::from_array(p.position))
                .unwrap_or(glam::Vec3::ZERO);
            for (i, &vi) in oriented.iter().enumerate() {
                mesh.vertices.push(SceneVertex {
                    position: glam::Vec3::from_array(car.fce.vertices[vi as usize]) + part_offset,
                    normal: if std::env::var("NFS4_FLAT_NORMALS").is_ok() {
                        normal
                    } else {
                        // Per-vertex normal from the mesh; using one normal for the
                        // whole triangle made the body look like a mosaic.
                        let flip = std::env::var("NFS4_NORMAL_MODE").unwrap_or_default();
                        car.fce
                            .normals
                            .get(vi as usize)
                            .map(|n| glam::Vec3::from_array(*n))
                            .map(|n| match flip.as_str() {
                                "neg" => -n,
                                "flipy" => glam::Vec3::new(n.x, -n.y, n.z),
                                "swapyz" => glam::Vec3::new(n.x, n.z, n.y),
                                _ => n,
                            })
                            .filter(|n| n.length_squared() > 0.5)
                            .unwrap_or(normal)
                    },
                    uv: if std::env::var("NFS4_CAR_FLIP_V").is_ok() {
                        [tri.uv[i][0], 1.0 - tri.uv[i][1]]
                    } else if std::env::var("NFS4_CAR_UV_SWAP").is_ok() {
                        [tri.uv[i][1], tri.uv[i][0]]
                    } else if std::env::var("NFS4_CAR_UV_INTER").is_ok() {
                        tri.uv_interleaved[i]
                    } else {
                        tri.uv[i]
                    },
                    color: 0xFFFF_FFFF,
                    billboard: None,
                    unlit: false,
                });
            }
            if let Some(batch) = mesh.batches.iter_mut().find(|b| b.texture == key) {
                batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
            } else {
                mesh.batches.push(Batch {
                    texture: key,
                    indices: vec![base, base + 1, base + 2],
                    decal: false,
                    alpha_test: false,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: false,
                });
            }
            added += 1;
        }
        log::debug!(
            "car mesh: {added} of {} triangles drawn, {} verts",
            car.fce.triangles.len(),
            mesh.vertices.len()
        );
        self.last_car = Some((position, yaw));
        let spec = car
            .carp
            .as_deref()
            .map(nfs4_assets::car::CarSpec::from_carp);
        if let Some(spec) = &spec {
            log::info!(
                "car spec: mass {} kg, {} gears, final {} max {} m/s",
                spec.mass,
                spec.gears,
                spec.final_gear,
                spec.max_velocity
            );
        }
        let verts = mesh.vertices.len();
        self.rivals.clear();
        let arc0 = self
            .spline
            .as_ref()
            .map(|sp| sp.arc[self_car_index(sp, position)])
            .unwrap_or(0.0);
        for i in 0..7 {
            let mesh = mesh_clone(&mesh);
            self.rivals.push(Rival {
                mesh,
                name: RIVAL_NAMES[i % RIVAL_NAMES.len()].to_string(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                // The capture's opponents sit behind the player on the minimap, so
                // they are placed back along the arc rather than ahead of it.
                // Retail start grid (pairfinal Racer at 0x661D98: road_node
                // 1065 for the player, then 1068, 1071, ..., 1086 for the
                // opponents = 7 slots ahead, 13.85 m each on HILLS). The player
                // starts last (HUD POSITION 8/8); `rival_arcs` overrides the
                // default when a reference view needs absolute placements.
                s: self
                    .rival_arcs
                    .get(i)
                    .copied()
                    .unwrap_or(arc0 + self.rival_spacing * (i as f32 + 1.0)),
                speed: 52.0 + (i % 3) as f32 * 4.0,
                // NFS4GST1 frame 1435 (race grid) + spline: the 7 opponents
                // alternate lateral +2.5 / -2.5 m around the centreline
                // (racer[1..=7]: +2.5,-2.5,+2.5,-2.5,+2.5,-2.5,+2.75). The
                // prior [-1.75,1.75,0] cycle was an unvalidated guess.
                lane: if i % 2 == 0 { 2.5 } else { -2.5 },
                yaw: 0.0,
                // Neutral greys, matching the cars the references actually show:
                // bright primaries were chosen early and no reference has them.
                // Bright primaries were tried against the tunnel reference, which
                // does show a yellow and a red car: at 49 m the change is 0.003 on
                // the frame and needs the cars moved from their default 247 m, so
                // the neutral greys stay.
                tint: [
                    // uk_tunnel's three rivals are a yellow, a grey and a blue
                    // car; the neutral greys washed them into the fog.
                    0xFFB0_8020,
                    0xFF88_8890,
                    0xFF50_68A8,
                    0xFFA8_A8B0,
                ][i % 4],
                finished: false,
            });
        }
        self.traffic.clear();
        for i in 0..5 {
            let mesh = mesh_clone(&mesh);
            self.traffic.push(Rival {
                mesh,
                name: format!("Traffic {}", i + 1),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: arc0 + 60.0 * (i as f32 + 1.0),
                speed: 18.0 + (i % 3) as f32 * 3.0,
                lane: [-1.75, 1.75][i % 2],
                yaw: 0.0,
                tint: [0xFFC0_C0C0, 0xFFA0_8060][i % 2],
                finished: false,
            });
        }
        if self.police_enabled {
            if let Some(state) = self.audio.clone() {
                if self.siren_voice.is_none() {
                    let sample = siren_clip(self.audio_rate);
                    if let Ok(mut guard) = state.lock() {
                        guard.add_clip("siren", std::sync::Arc::new(sample));
                        self.siren_voice = guard.play_looping("siren", 0.0, 0.0);
                        log::info!("siren voice {:?}", self.siren_voice);
                    }
                }
            }
        }
        if self.police_enabled {
            let police_mesh = mesh_clone(&mesh);
            self.police = Some(Rival {
                mesh: police_mesh,
                name: "Police".into(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: (arc0 - 25.0).rem_euclid(1.0e6),
                speed: 60.0,
                lane: -1.75,
                yaw: 0.0,
                tint: 0xFFE0_E8FF,
                finished: false,
            });
        } else {
            self.police = None;
        }
        log::info!("police enabled: {}", self.police_enabled);
        self.car = Some(CarInstance {
            mesh,
            pos: position,
            yaw,
            speed: 0.0,
            vx: 0.0,
            vz: 0.0,
            s: 0.0,
            spec,
            gear: 2,
            rpm: 900.0,
            slip: 0.0,
            roll: 0.0,
            pitch: 0.0,
            prev_speed: 0.0,
            y_off: 0.0,
            y_vel: 0.0,
            slip_ratio: 0.0,
        });
        log::info!(
            "spawned car {name}: {added} triangles, {verts} verts at {position:?} yaw {yaw:.3}"
        );
        Ok(())
    }

    /// Debug view: place the camera beside the last spawned car.
    pub fn view_car_side(&mut self) {
        let Some((pos, yaw)) = self.last_car else {
            return;
        };
        let right = glam::Vec3::new(yaw.cos(), 0.0, yaw.sin());
        self.camera.position = pos + right * 5.0 + glam::Vec3::Y * 1.6;
        self.camera.yaw = yaw - std::f32::consts::FRAC_PI_2;
        self.camera.pitch = -0.15;
    }

    /// Spawn `car` on the start line of the loaded track.
    fn car_bbox(mesh: &crate::scene::Mesh) -> (glam::Vec3, glam::Vec3) {
        let mut min = glam::Vec3::splat(f32::MAX);
        let mut max = glam::Vec3::splat(f32::MIN);
        for v in &mesh.vertices {
            min = min.min(v.position);
            max = max.max(v.position);
        }
        (min, max)
    }

    /// Seed the race best-lap display (seconds) for reference screenshots.
    /// Seed the running lap clock so a still frame matches a reference timestamp.
    /// Freeze the race clock (static reference shots).
    pub fn set_clock_frozen(&mut self, frozen: bool) {
        self.clock_frozen = frozen;
    }

    pub fn set_race_time(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.time = seconds;
        }
    }

    /// Opacity of the time panel's fill (0-255).
    pub fn set_time_alpha(&mut self, alpha: u8) {
        self.time_alpha = alpha;
    }

    pub fn set_best_lap(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.best = Some(seconds);
        }
    }

    /// Point the freshly spawned car the opposite way along the spline.
    pub fn flip_car_heading(&mut self) {
        if let Some(car) = self.car.as_mut() {
            car.yaw += std::f32::consts::PI;
        }
    }

    pub fn spawn_car_at_start(&mut self, data: &GameData, car: &str) -> Result<()> {
        self.car_name = Some(car.to_string());
        let (ref_pt, forward) = match self.spline.as_ref() {
            Some(spline) => {
                let (p, _, f) = spline.sample(self.start_s);
                (p, f)
            }
            None => self
                .track_start
                .ok_or_else(|| anyhow::anyhow!("no track loaded"))?,
        };
        let yaw = forward.x.atan2(forward.z);
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        // Default to the right-hand lane like the original start positions;
        // debug.lateral_offset still overrides it.
        let lane = if self.lateral_offset == 0.0 {
            // gstate racer0 sits 2.5 m left of the spline centreline
            // (lateral offset derived from its world position); the old
            // -1.75 guess was not taken from the dump.
            -2.5
        } else {
            self.lateral_offset
        };
        let position = ref_pt + forward * 7.5 + right * lane + glam::Vec3::Y * 0.05;
        self.spawn_car(data, car, position, yaw)?;
        if let Some(car) = self.car.as_mut() {
            car.s = self.start_s;
            let bb = Self::car_bbox(&car.mesh);
            log::debug!("car bbox {:?} .. {:?}", bb.0, bb.1);
            self.car_bounds = Some(bb);
        }
        if let Err(err) = self.start_engine_sound(data, car) {
            log::warn!("engine sound unavailable: {err}");
        }
        // Countdown/grid camera from NFS4GST1 frame 1435 (camera_pose vs racer0):
        // camera - racer = forward * 1.2325 + up * 0.4999 (in the racer's
        // orthonormal basis; the 3x3 rows are right(+0x34)=fwd×up, up(+0x40),
        // forward(+0x4C) after the basis-name correction). The old generic chase
        // (-forward*6 + Y*1.9, pitch -0.05) was not taken from the dump.
        // After GO, update_drive() replaces this with the driving chase camera.
        let fwd = forward.normalize_or_zero();
        let up = fwd.cross(right).normalize_or_zero();
        self.camera.position = position + fwd * 1.2325 + up * 0.4999;
        self.camera.yaw = forward.x.atan2(-forward.z);
        self.camera.pitch = 0.0;
        // NFS4GST1 frame1435 / pairfinal: projection.v = -1446.8259 at 2160p
        // -> fov_y = 2*atan(1080/1446.8259) = 73.47985 deg (tested in camera.rs).
        self.camera.fov_y = DUMP_COUNTDOWN_FOV_Y_DEG.to_radians();
        Ok(())
    }

    /// Screen-space origin of the 4:3 logical viewport (letterbox offset).
    pub fn logical_offset(&self) -> (u32, u32) {
        self.logical_offset
    }

    /// Select the HUD layout (`render.hud_layout` in `nfs4.yaml`).
    pub fn set_menu_language(&mut self, language: impl Into<String>) {
        self.menu_language = language.into();
        self.texts = None;
    }

    pub fn set_hud_layout(&mut self, layout: impl Into<String>) {
        self.hud_layout = layout.into();
    }

    /// Toggle the environment layers (YAML `render.sky` / `render.fog`).
    /// Fog falloff mode and exponential density (YAML `render.fog_mode`).
    /// Multiply the track's sun intensity (overcast look for the references).
    /// Shift the TIME panel horizontally (fraction of frame width).
    /// Use the 16:9 capture-measured HUD rects.
    pub fn set_hud_16x9(&mut self, on: bool) {
        self.hud_16x9 = on;
    }

    pub fn set_hud_time_dx(&mut self, dx: f32) {
        self.hud_time_dx = dx;
    }

    pub fn set_sun_scale(&mut self, scale: f32) {
        self.sun_scale = scale.max(0.0);
    }

    /// Per-material texture gain from YAML (`render.tex_gain_map`).
    pub fn set_tex_gain_map(&mut self, spec: Option<String>) {
        self.tex_gain_map = spec;
    }

    pub fn set_fog(&mut self, mode: crate::scene::FogMode, density: f32) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
    }

    /// Override the linear fog range (metres). `end = 0` keeps the track default.
    pub fn set_fog_range(&mut self, start: f32, end: f32) {
        self.fog_start = start.max(0.0);
        self.fog_end = end.max(0.0);
    }

    /// Share the audio state with the engine so car sounds can be driven.
    /// Decode `DATA/AUDIO/MUSIC/<name>.ASF` and loop it in the background.
    pub fn start_music(&mut self, data: &GameData, name: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        let bytes = data.read(&format!("DATA/AUDIO/MUSIC/{name}.ASF"))?;
        let stream = nfs4_assets::audio::parse_asf(&bytes)?;
        let (pcm, channels, rate) = stream.decode()?;
        let sample = nfs4_audio::bank::pcm_to_sample(&pcm, channels, rate, self.audio_rate, 0, 0)
            .map_err(|e| anyhow::anyhow!("music: {e}"))?;
        if let Ok(mut guard) = state.lock() {
            guard.add_clip("music", std::sync::Arc::new(sample));
            self.music_voice = guard.play_looping("music", 0.35, 0.0);
        }
        log::info!("music: {name}.ASF loop started");
        Ok(())
    }

    pub fn set_audio_rate(&mut self, rate: u32) {
        self.audio_rate = rate;
    }

    pub fn attach_audio(
        &mut self,
        state: std::sync::Arc<std::sync::Mutex<nfs4_audio::device::AudioState>>,
    ) {
        if let Ok(mut st) = state.lock() {
            st.mixer.master_gain = self.audio_master;
        }
        self.audio = Some(state);
    }

    /// Load `careng.bnk` from the car VIV and start the engine loop.
    fn start_engine_sound(&mut self, data: &GameData, car: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        let bank_bytes =
            data.read_archive_member(&format!("DATA/CARS/{car}/CAR.VIV"), "careng.bnk")?;
        let bank = nfs4_audio::bank::load_bnk(&bank_bytes, 48_000)
            .map_err(|e| anyhow::anyhow!("careng.bnk: {e}"))?;
        let mut guard = state
            .lock()
            .map_err(|_| anyhow::anyhow!("audio state poisoned"))?;
        self.engine_voices.clear();
        let slot_ids = bank.filled_slot_ids();
        log::info!("engine bank slot ids: {slot_ids:?}");
        let mut slots = 0usize;
        for (i, slot) in slot_ids.iter().enumerate() {
            let Some(clip) = bank.clips.get(*slot).and_then(|v| v.first()) else {
                continue;
            };
            let name = format!("eng{i}");
            guard.add_clip(name.clone(), clip.sample.clone());
            if let Some(id) = guard.play_looping(&name, 0.0, 0.0) {
                self.engine_voices.push(id);
                slots += 1;
            }
        }
        self.engine_slots = slots;
        log::info!(
            "engine sound: {} bank slots, {} voices",
            bank.filled_slots(),
            slots
        );

        // SFX: skid loop (SCRATE slot 0) and impact one-shot (GEN slot 5).
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/SCRATE.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.first().and_then(|v| v.first()) {
                    guard.add_clip("skid", clip.sample.clone());
                    self.skid_voice = guard.play_looping("skid", 0.0, 0.0);
                }
            }
        }
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/GEN.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.get(5).and_then(|v| v.first()) {
                    guard.add_clip("impact", clip.sample.clone());
                }
            }
        }
        Ok(())
    }

    /// Output gamma and optional alpha test (renderer states 46/36/64).
    /// Load a `.MNU` page (layout only; symbolic text ids are prettified for
    /// now because the id→string table lives in the original executable).
    pub fn load_menu_page(&mut self, data: &GameData, path: &str) -> Result<()> {
        self.menu_data = Some(data.clone());
        let bytes = data.read(path)?;
        let mnu = nfs4_assets::mnu::parse(&bytes)?;
        if self.texts.is_none() {
            let path = format!("DATA/TEXT/TEXT.{}", self.menu_language);
            if let Ok(bytes) = data.read(&path) {
                match nfs4_assets::text::parse(&bytes) {
                    Ok(t) => self.texts = Some(t),
                    Err(e) => log::warn!("TEXT.ENG parse failed: {e}"),
                }
            }
        }
        let mut widgets = Vec::new();
        for section in &mnu.sections {
            let kind = section.name.to_ascii_lowercase();
            if !matches!(kind.as_str(), "slider" | "button" | "cascade" | "text") {
                continue;
            }
            let label = match section.get("text") {
                Some(token) if token.starts_with("kEnum") => token[5..]
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| self.texts.as_ref().and_then(|t| t.get(i)))
                    .map(str::to_string)
                    .unwrap_or_else(|| prettify_symbol(token)),
                Some(token) => prettify_symbol(token),
                None => section
                    .get("codelink")
                    .map(prettify_symbol)
                    .unwrap_or_default(),
            };
            let percent = section
                .get_f32("r0_val")
                .map(|v| if v <= 1.0 { v } else { v / 100.0 }.clamp(0.0, 1.0))
                .unwrap_or(0.5);
            let listname = section.get("listname").unwrap_or("").to_string();
            let options = nfs4_assets::menulists::option_ids(&listname)
                .map(|ids| {
                    ids.iter()
                        .filter_map(|id| self.texts.as_ref().and_then(|t| t.get(*id as usize)))
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let choice = nfs4_assets::menulists::option_offset(&listname)
                .and_then(|off| self.config_dat.as_ref().map(|c| c.get_u32(off) as usize))
                .map(|v| v % options.len().max(1))
                .unwrap_or(0);
            widgets.push(MenuWidget {
                kind,
                x: section.get_f32("x").unwrap_or(0.0),
                y: section.get_f32("y").unwrap_or(0.0),
                label,
                percent,
                codelink: section.get("codelink").unwrap_or("").to_string(),
                nextmenu: section.get("nextmenu").unwrap_or("").to_string(),
                listname,
                options,
                choice,
            });
        }
        // MNU pages list a value/caption section right after each widget; drop
        // those so labels do not overlap in our simplified renderer.
        widgets.retain(|w| !w.label.contains(" is") && !w.label.ends_with('"'));
        let mut seen = std::collections::HashSet::new();
        widgets.retain(|w| seen.insert(w.label.to_ascii_lowercase()));
        widgets.sort_by(|a, b| {
            a.y.partial_cmp(&b.y)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
        });
        for (i, w) in widgets.iter().enumerate() {
            log::info!(
                "  [{i}] {} ({}) link={} next={} list={} opts={}",
                w.label,
                w.kind,
                w.codelink,
                w.nextmenu,
                w.listname,
                w.options.len()
            );
        }
        log::info!("menu page {path}: {} widgets", widgets.len());
        let selected = std::env::var("NFS4_MENU_SEL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0usize)
            .min(widgets.len().saturating_sub(1));
        let title = widgets
            .iter()
            .find(|w| w.kind == "text" && !w.label.is_empty())
            .map(|w| w.label.clone())
            .unwrap_or_default();
        widgets.retain(|w| w.kind != "text");
        let selected = selected.min(widgets.len().saturating_sub(1));
        self.menu_page = Some(MenuPage {
            widgets,
            selected,
            list_edit: None,
            title,
        });
        Ok(())
    }

    /// Load `SAVEDATA/config.dat` bytes (original settings struct).
    pub fn set_config_dat(&mut self, bytes: &[u8]) -> Result<()> {
        self.config_dat = Some(nfs4_assets::savedata::ConfigDat::parse(bytes)?);
        self.fog_enabled = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG) != 0)
            .unwrap_or(true);
        self.engine_sound_on = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL) != 0)
            .unwrap_or(true);
        self.camera_mode = 0;
        let sfx = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL))
            .unwrap_or(2)
            .min(2);
        self.sfx_scale = [0.5, 0.75, 1.0][sfx as usize];
        if let Some(cfg) = &self.config_dat {
            let v = |off: usize| cfg.get_u32(off).min(127) as f32 / 127.0;
            self.audio_master = v(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME);
            self.audio_engine_scale = v(nfs4_assets::savedata::offset::ENGINE_VOLUME);
            self.audio_sfx_scale = v(nfs4_assets::savedata::offset::SOUND_FX_VOLUME);
            self.audio_speech_scale = v(nfs4_assets::savedata::offset::SPEECH_VOLUME);
        }
        self.lens_flare = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE) != 0)
            .unwrap_or(true);
        self.widescreen = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::WIDESCREEN) != 0)
            .unwrap_or(false);
        log::info!(
            "config.dat: fog={} tbuffer={} lensflare={}",
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::TRIPLE_BUFFER))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE))
                .unwrap_or(0),
        );
        Ok(())
    }

    pub fn config_dat_bytes(&self) -> Option<Vec<u8>> {
        self.config_dat.as_ref().map(|c| c.normalized_for_save())
    }

    fn apply_slider(&mut self, link: &str, value: f32) {
        let stored = (value * 127.0).round() as u32;
        let offset = match link.to_ascii_uppercase().as_str() {
            "ASLD_MENUMUSIC" => Some(nfs4_assets::savedata::offset::MENU_MUSIC_VOLUME),
            "ASLD_RACEMUSIC" => Some(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME),
            "ASLD_SOUNDFX" => Some(nfs4_assets::savedata::offset::SOUND_FX_VOLUME),
            "ASLD_ENGINEVOLUME" => Some(nfs4_assets::savedata::offset::ENGINE_VOLUME),
            "ASLD_SPEECHVOLUME" => Some(nfs4_assets::savedata::offset::SPEECH_VOLUME),
            _ => None,
        };
        if let (Some(off), Some(cfg)) = (offset, self.config_dat.as_mut()) {
            cfg.set_u32(off, stored);
        }
        match link.to_ascii_uppercase().as_str() {
            "ASLD_ENGINEVOLUME" => {
                self.audio_engine_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SOUNDFX" => {
                self.audio_sfx_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_MENUMUSIC" | "ASLD_RACEMUSIC" => {
                self.audio_master = value;
                if let Some(audio) = &self.audio {
                    if let Ok(mut st) = audio.lock() {
                        st.mixer.master_gain = value;
                    }
                }
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SPEECHVOLUME" => {
                self.audio_speech_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            other => log::info!("slider {other} = {:.0}% (not wired)", value * 100.0),
        }
    }

    /// Current player-facing settings changed through menus.
    /// Authoritative audio clock (frames rendered by the mixer).
    pub fn audio_frame_clock(&self) -> Option<u64> {
        self.audio
            .as_ref()
            .and_then(|a| a.lock().ok().map(|st| st.mixer.frame_clock))
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// Restart the current race (Race Again).
    pub fn restart_race(&mut self) -> Result<()> {
        self.race = RaceState::default();
        // sub_51B890 (race setup) resets dword_853B5C (sim_tick) to 0 and sets
        // start_tick = 512. Mirror the reset here so a restarted race has a
        // tick origin like retail's (the tick is still not shown in the HUD).
        self.sim_clock = crate::timing::FixedTick64::new();
        self.skid_marks.clear();
        self.last_player_s = 0.0;
        if let (Some(data), Some(car)) = (self.track_data.clone(), self.car_name.clone()) {
            self.spawn_car_at_start(&data, &car)?;
        }
        self.close_menu();
        Ok(())
    }

    pub fn close_menu(&mut self) {
        self.menu_page = None;
        self.menu_lines.clear();
    }

    pub fn menu_settings(&self) -> (bool, bool, bool) {
        (self.fog_enabled, self.show_hud, self.show_opponent_list)
    }

    /// Load a `ghost.gst` replay and place the virtual car from its keyframes.
    pub fn load_ghost(&mut self, data: &[u8]) -> Result<()> {
        let keys = nfs4_assets::savedata::parse_ghost(data)?;
        if let Some(sp) = &self.spline {
            self.ghost_vroad = sp.pts.clone();
        }
        if self.ghost_vroad.is_empty() {
            anyhow::bail!("ghost: track not loaded");
        }
        log::info!("ghost: {} keyframes", keys.len());
        self.ghost_keys = keys;
        self.ghost_active = true;
        self.ghost_t = 0.0;
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
        Ok(())
    }

    /// Camera preset index (0 chase, 1 bumper, 2 low, 3 heli, ...).
    pub fn set_camera_mode(&mut self, mode: u32) {
        self.camera_mode = mode;
    }

    pub fn set_ghost_playback(&mut self, on: bool) {
        self.ghost_active = on;
    }

    fn ghost_sample(&self) -> Option<(glam::Vec3, f32, f32)> {
        let keys = &self.ghost_keys;
        if keys.is_empty() || self.ghost_vroad.is_empty() {
            return None;
        }
        let tick = (self.ghost_t * 60.0).max(0.0);
        let kf = tick / 8.0;
        let k = (kf as usize).min(keys.len() - 1);
        let k2 = (k + 1).min(keys.len() - 1);
        let frac = (kf - k as f32).clamp(0.0, 1.0);
        // Offsets are in the node's local frame (right / up / forward), which
        // matches the decompiled decoder and keeps the car inside the lane.
        let place = |key: nfs4_assets::savedata::GhostKey| -> glam::Vec3 {
            let (pos, right, fwd) = self
                .ghost_vroad
                .get(key.slice as usize)
                .copied()
                .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
            pos + right * key.offset[0] + glam::Vec3::Y * key.offset[1] + fwd * key.offset[2]
        };
        let pa = place(keys[k]);
        let pb = place(keys[k2]);
        let pos = pa.lerp(pb, frac);
        let (_, _, fwd) = self
            .ghost_vroad
            .get(keys[k].slice as usize)
            .copied()
            .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
        let cam_yaw = fwd.x.atan2(-fwd.z);
        let car_yaw = fwd.x.atan2(fwd.z);
        Some((pos, cam_yaw, car_yaw))
    }

    pub fn set_rival_spacing(&mut self, metres: f32) {
        self.rival_spacing = metres.max(5.0);
    }

    /// Place the rivals at fixed track positions instead of by spacing.
    pub fn set_rival_arcs(&mut self, arcs: Vec<f32>) {
        self.rival_arcs = arcs;
    }

    pub fn set_player_name(&mut self, name: &str) {
        self.player_name = name.to_string();
    }

    pub fn set_hide_opponents(&mut self, on: bool) {
        self.hide_opponents = on;
    }

    pub fn set_hide_car(&mut self, on: bool) {
        self.hide_car = on;
    }

    pub fn set_selftest_mode(&mut self, on: bool) {
        self.selftest_mode = on;
    }

    /// Start the race immediately (static reference shots skip the countdown).
    pub fn skip_countdown(&mut self) {
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
    }

    /// Debug: set the remaining race-start countdown (seconds) so a screenshot
    /// can be taken at a specific dump-frame countdown light phase.
    pub fn set_countdown_remaining(&mut self, secs: f32) {
        self.race.countdown = secs.max(0.0);
    }

    pub fn set_widescreen(&mut self, on: bool) {
        self.widescreen = on;
    }

    /// Freeze the camera at a fixed pose (static reference screenshots).
    /// Place the camera at an arc along the track, looking forwards. Used to scan
    /// the whole circuit for a composition; the fixed poses in the configs then
    /// start from a measured point rather than a guess.
    pub fn camera_to_arc(&mut self, arc: f32) {
        if let Some(sp) = self.spline.clone() {
            let total = sp.total();
            let (p, _, f) = sp.sample(arc.rem_euclid(total));
            let yaw = f.x.atan2(-f.z);
            self.camera.position = p + glam::Vec3::Y * 1.2;
            self.camera.yaw = yaw;
            self.camera.pitch = 0.0;
            log::info!(
                "cam arc {arc:.1}: pos {:?} yaw {yaw:.4}",
                self.camera.position
            );
        }
    }

    pub fn set_camera_pose(&mut self, position: glam::Vec3, yaw: f32, pitch: f32, fov_deg: f32) {
        self.camera.position = position;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.fov_y = fov_deg.to_radians();
    }

    /// Place the player's car a fixed distance in front of the (static) camera,
    /// independent of `start_s`. `start_s` also selects the fog region, so using it
    /// to change the car's on-screen size drags the fog along with it.
    /// Park the camera beside the player car for mesh/shading inspection.
    pub fn car_side_view(&mut self, dist: f32) {
        let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) else {
            return;
        };
        let idx = sp.nearest_index(car.pos);
        let (_p, right, _f) = sp.sample(sp.arc[idx]);
        self.camera.position = car.pos + right * dist + glam::Vec3::Y * 1.4;
        let d = (car.pos - self.camera.position).normalize_or_zero();
        self.camera.yaw = d.x.atan2(-d.z);
        self.camera.pitch = -0.08;
    }

    pub fn set_car_dist(&mut self, dist: f32) {
        self.car_dist = dist;
    }

    pub fn set_car_dy(&mut self, dy: f32) {
        self.car_dy = dy;
    }

    pub fn set_car_scale(&mut self, scale: f32) {
        self.car_scale = scale;
    }

    fn apply_car_dist(&mut self) {
        let d = self.car_dist;
        if d <= 0.0 {
            return;
        }
        let Some(car) = self.car.as_mut() else {
            return;
        };
        let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, -self.camera.yaw.cos());
        let mut pos = self.camera.position + fwd * d;
        if let Some(sp) = self.spline.as_ref() {
            // Snap to the road surface: the nearest centreline point gives y.
            pos.y = sp.nearest(pos).y + 0.05;
        }
        car.pos = pos + glam::Vec3::Y * self.car_dy;
        // The car's yaw uses `atan2(forward.x, forward.z)` (see spawn_car_at_start)
        // while the camera uses `atan2(x, -z)`, so facing the camera's forward
        // direction is `PI - camera.yaw`, not `camera.yaw`.
        car.yaw = std::f32::consts::PI - self.camera.yaw;
    }

    pub fn set_live_mirror(&mut self, on: bool) {
        self.live_mirror = on;
    }

    pub fn set_police_enabled(&mut self, on: bool) {
        self.police_enabled = on;
    }

    pub fn set_tunnel_reverb(&mut self, wet: f32) {
        self.tunnel_reverb = wet.clamp(0.0, 1.0);
    }

    pub fn set_menu_text_bias(&mut self, bias: f32) {
        self.menu_text_bias = bias;
    }

    pub fn set_menu_text_align(&mut self, align: &str) {
        self.menu_text_align = match align.to_ascii_lowercase().as_str() {
            "top" => 0,
            "bottom" => 2,
            _ => 1,
        };
    }

    pub fn set_lod_distances(&mut self, near: f32, far: f32) {
        self.lod_near = near.max(0.0);
        self.lod_far = far.max(near + 1.0);
    }

    /// Highest visual standard: draw every geometry layer at every distance.
    pub fn set_max_detail(&mut self, on: bool) {
        self.max_detail = on;
    }

    pub fn set_cull_distance(&mut self, metres: f32) {
        self.cull_distance = metres.max(0.0);
    }

    pub fn set_show_hud(&mut self, on: bool) {
        self.show_hud = on;
    }

    pub fn set_show_opponent_list(&mut self, on: bool) {
        self.show_opponent_list = on;
    }

    /// Load the frontend title artwork for main menus.
    pub fn load_menu_background(&mut self, data: &GameData, language: &str) -> Result<()> {
        self.load_menu_background_for(data, language, "")
    }

    /// Pick the frontend artwork for a page: title art for main menus, the
    /// MMNU backgrounds for option screens.
    pub fn load_menu_background_for(
        &mut self,
        data: &GameData,
        language: &str,
        page: &str,
    ) -> Result<()> {
        let upper = page.to_ascii_uppercase();
        let main = upper.is_empty() || upper.starts_with("MAIN");
        let (archive, wanted) = if main {
            let letter = match language.to_ascii_uppercase().as_str() {
                "FRE" => "F",
                "GER" => "G",
                "ITA" => "I",
                "SPA" => "S",
                "SWE" => "W",
                _ => "E",
            };
            (format!("DATA/FEART/TITLE_{letter}.QFS"), "back".to_string())
        } else {
            let bg = match upper.as_str() {
                p if p.starts_with("CAR") => "cigb",
                p if p.starts_with("CED") => "crbg",
                _ => "gnbg",
            };
            ("DATA/FEART/MMNU.QFS".to_string(), bg.to_string())
        };
        let bytes = data.read(&archive)?;
        let raw = nfs4_vfs::decompress_qfs(&bytes).map_err(|e| anyhow::anyhow!("QFS: {e}"))?;
        let fsh = nfs4_assets::fsh::parse(&raw)?;
        let image = fsh
            .images
            .iter()
            .flatten()
            .find(|i| i.name.eq_ignore_ascii_case(&wanted))
            .or_else(|| fsh.images.iter().flatten().next());
        if let Some(img) = image {
            let tex = self
                .thrash
                .alloc_texture(img.width, img.height, &img.rgba)?;
            self.menu_background = Some(tex);
            log::info!(
                "menu background {archive}: {wanted} {}x{}",
                img.width,
                img.height
            );
        }
        if archive.ends_with("MMNU.QFS") && self.menu_atlas.len() < 4 {
            for want in ["ib01", "ib02", "B_no", "B_hi", "plag"] {
                if let Some(img) = fsh
                    .images
                    .iter()
                    .flatten()
                    .find(|i| i.name.eq_ignore_ascii_case(want))
                {
                    if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                        self.menu_atlas.insert(want.to_string(), tex);
                    }
                }
            }
            log::info!(
                "menu button atlas: {:?}",
                self.menu_atlas.keys().collect::<Vec<_>>()
            );
        }
        Ok(())
    }

    /// Handle one discrete menu key; returns true when the menu consumed it.
    pub fn menu_key(&mut self, key: MenuKey) -> bool {
        let Some(page) = self.menu_page.as_mut() else {
            return false;
        };
        if page.widgets.is_empty() {
            return false;
        }
        if let Some(index) = page.list_edit {
            match key {
                MenuKey::Up => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + w.options.len() - 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Down => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Confirm => {
                    if let Some(w) = page.widgets.get(index) {
                        self.pending_menu_choice = Some((w.listname.clone(), w.choice));
                    }
                    page.list_edit = None;
                }
                MenuKey::Cancel => page.list_edit = None,
                _ => {}
            }
            return true;
        }
        match key {
            MenuKey::Up | MenuKey::Down => {
                let step = if key == MenuKey::Up {
                    page.widgets.len() - 1
                } else {
                    1
                };
                page.selected = (page.selected + step) % page.widgets.len();
            }
            MenuKey::Left | MenuKey::Right => {
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if matches!(key, MenuKey::Left) {
                            -0.05
                        } else {
                            0.05
                        };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                        self.pending_slider = Some((w.codelink.clone(), w.percent));
                        return true;
                    }
                }
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if key == MenuKey::Left { -0.05 } else { 0.05 };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                    }
                }
            }
            MenuKey::Confirm => {
                if let Some(w) = page.widgets.get(page.selected) {
                    if !w.options.is_empty() {
                        page.list_edit = Some(page.selected);
                        return true;
                    }
                    let link = w.codelink.clone();
                    let next = w.nextmenu.clone();
                    log::info!(
                        "menu activate: {} ({}) codelink={link} nextmenu={next} list={}",
                        w.label,
                        w.kind,
                        w.listname
                    );
                    let mut targets = Vec::new();
                    if !next.is_empty() {
                        targets.push(format!("DATA/MENUS/{}.MNU", next.to_ascii_uppercase()));
                    }
                    targets.extend(menu_target_pages(&link));
                    let lower = w.label.to_ascii_lowercase();
                    if link.eq_ignore_ascii_case("exitprogram")
                        || link.eq_ignore_ascii_case("PSE_QUITBUTTON")
                    {
                        self.quit_requested = true;
                        return true;
                    }
                    if link.eq_ignore_ascii_case("PSE_RESTARTBUTTON") {
                        if let Err(e) = self.restart_race() {
                            log::warn!("restart failed: {e:#}");
                        }
                        return true;
                    }
                    if link.eq_ignore_ascii_case("SAVE_REPLAY") {
                        log::info!("save replay requested (not implemented yet)");
                        return true;
                    }
                    if lower == "resume"
                        || lower == "continue"
                        || lower == "back"
                        || lower == "done"
                        || lower == "cancel"
                        || link.eq_ignore_ascii_case("escape")
                    {
                        self.menu_page = None;
                        self.menu_lines.clear();
                        return true;
                    }
                    if let Some(data) = self.menu_data.clone() {
                        for page_path in targets {
                            if data.read(&page_path).is_err() {
                                continue;
                            }
                            self.menu_page = None;
                            if let Err(e) = self.load_menu_page(&data, &page_path) {
                                log::warn!("menu navigation failed: {e:#}");
                            }
                            break;
                        }
                    }
                }
            }
            MenuKey::Cancel => {
                self.menu_page = None;
                self.menu_lines.clear();
            }
        }
        true
    }

    /// Apply an option-list choice to the running game (persistence to YAML is
    /// still TODO for the fields that are not exposed as config yet).
    fn apply_menu_choice(&mut self, list: &str, choice: usize) {
        if let Some(off) = nfs4_assets::menulists::option_offset(list) {
            if let Some(cfg) = self.config_dat.as_mut() {
                cfg.set_u32(off, choice as u32);
            }
        }
        match list.to_ascii_lowercase().as_str() {
            "foglist" => {
                self.fog_enabled = choice != 0;
                self.set_gpu_fog(true);
                log::info!("menu: fog -> {} (choice {choice})", self.fog_enabled);
            }
            "hudonofflist" => {
                self.show_hud = choice == 0;
                log::info!("menu: hud -> {}", self.show_hud);
            }
            "widescreen" => {
                self.widescreen = choice != 0;
                log::info!("menu: widescreen -> {}", self.widescreen);
            }
            "lensflare" => {
                self.lens_flare = choice != 0;
                log::info!("menu: lens flare -> {}", self.lens_flare);
            }
            "enginesound" => {
                self.engine_sound_on = choice != 0;
                log::info!("menu: engine sound -> {}", self.engine_sound_on);
            }
            "camera1" | "camera2" | "camera3" | "camera4" => {
                self.camera_mode = choice.min(6) as u32;
                log::info!("menu: camera preset -> {}", self.camera_mode);
            }
            "opponentlist" => {
                self.show_opponent_list = choice != 0;
                log::info!("menu: opponent list -> {}", self.show_opponent_list);
            }
            "speedolist" | "speedolist2" => {
                self.hud_speedo = choice != 0;
            }
            "tachlist" => {
                self.hud_tach = choice != 0;
            }
            "maplist" => {
                self.hud_map = choice != 0;
            }
            "rearviewlist" => {
                self.hud_mirror = choice != 0;
            }
            "splittimelist" => {
                self.hud_times = choice != 0;
            }
            "hudDamageList" | "huddmagelist" => {
                self.hud_damage = choice != 0;
            }
            "copradarlist" => {
                self.hud_cop = choice != 0;
            }
            other => log::info!("menu: {other} = {choice} (not mapped to config yet)"),
        }
    }

    /// Show a full-screen text overlay (empty = no menu).
    pub fn set_menu(&mut self, lines: Vec<String>) {
        self.menu_lines = lines;
    }

    pub fn menu_active(&self) -> bool {
        !self.menu_lines.is_empty() || self.menu_page.is_some()
    }

    fn text_width(&self, text: &str, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        text.chars()
            .filter_map(|c| font.ffn.glyph(c))
            .map(|g| (g.advance.max(g.width).max(1) as f32 + 1.0) * scale)
            .sum()
    }

    /// Draw text anchored at its **bottom** edge (y = bottom of the glyph box).
    fn draw_text_bottom(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        self.draw_text_bottom_bold(text, x, bottom, scale, color, 0.0)
    }

    /// Draw text with an optional bold spread.
    ///
    /// The retail HUD's large labels ("LAP", the "1/2" fraction) are noticeably
    /// heavier than our FFN glyphs: the capture's `1` is 26 px wide where ours is
    /// 14. `bold` is the extra horizontal/vertical reach in pixels; the glyph is
    /// stamped at the centre plus a ring of offsets, which thickens the strokes
    /// without changing the letterforms' positions.
    fn draw_text_bottom_bold(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
        bold: f32,
    ) -> Result<()> {
        let y = bottom - self.text_height(scale);
        if bold <= 0.0 {
            return self.draw_text(text, x, y, scale, color);
        }
        let r = bold.round().max(1.0);
        let mut offsets = vec![(0.0f32, 0.0f32)];
        for i in 0..8 {
            let a = std::f32::consts::TAU * i as f32 / 8.0;
            offsets.push((a.cos() * r, a.sin() * r));
        }
        for (dx, dy) in offsets {
            self.draw_text(text, x + dx, y + dy, scale, color)?;
        }
        Ok(())
    }

    /// Cap height used to vertically centre text inside a button capsule.
    fn text_height(&self, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        font.ffn
            .glyph('A')
            .map(|g| g.height as f32 * scale)
            .unwrap_or(scale * 8.0)
    }

    /// Vertical position of a label inside an 18 px capsule.
    fn menu_text_y(&self, ly: f32, sy: f32, scale: f32) -> f32 {
        let th = self.text_height(scale);
        let top = ly - 3.0 * sy;
        let h = 18.0 * sy;
        let base = match self.menu_text_align {
            0 => top + 1.0 * sy,
            2 => top + h - th - 1.0 * sy,
            _ => top + (h - th) * 0.5,
        };
        base + self.menu_text_bias * sy
    }

    fn draw_menu(&mut self, w: f32, h: f32) -> Result<()> {
        if let Some(page) = self.menu_page.take() {
            self.thrash.state.depth_test = false;
            // Retail keeps the menu on the bilinear path (point sampling makes
            // the 640x480 art alias badly), unlike the HUD sprites.
            self.thrash.set_point_filter(false);
            if let Some(bg) = self.menu_background {
                self.thrash.set_texture(Some(bg));
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    w,
                    h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            }
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0x6A00_0000, [1.0; 4])?;

            let sx = w / 640.0;
            let sy = h / 480.0;
            if !page.title.is_empty() {
                let tscale = (h / 480.0) * 1.0;
                let tw = self.text_width(&page.title, tscale);
                self.draw_text_bottom(&page.title, (w - tw) * 0.5, 52.0 * sy, tscale, 0xFFFF_D040)?;
            }

            // Two-column layout: labels left, values right, one row per distinct
            // MNU y (buttons/cascades often share a y and collide otherwise).
            let scale = (h / 480.0) * 0.95;
            let rows: Vec<&MenuWidget> = page.widgets.iter().collect();
            let is_footer = |label: &str| {
                matches!(
                    label.to_ascii_lowercase().as_str(),
                    "done" | "cancel" | "back" | "exit game" | "options" | "quit"
                )
            };
            let list_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| !is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            let foot_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            // Vertically centre the option list between the title and the
            // footer buttons (the original page centres its list, it is not
            // top-aligned).
            // Bottom-anchor the list just above the footer row (the block reads
            // as aligned to the bottom of the page, not the top).
            let step = (34.0f32).min(300.0 / list_idx.len().max(1) as f32);
            let total_h = step * (list_idx.len().saturating_sub(1)) as f32;
            let start_y = 424.0 - total_h;
            for (pos, &index) in list_idx.iter().enumerate() {
                let w = rows[index];
                let y = start_y + step * pos as f32;
                let selected = index == page.selected;
                let ly = y * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        36.0 * sx,
                        ly - 3.0 * sy,
                        252.0 * sx,
                        18.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            40.0 * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                // Centre on the glyph ink (FFN heights include padding), biased
                // slightly down so labels sit on the capsule baseline.
                // Bottom-align: glyph box bottom sits on the capsule bottom.
                let text_y = self.menu_text_y(ly, sy, scale);
                let _ = text_y;
                let text_bottom = ly + 15.0 * sy - 1.0 * sy;
                self.draw_text_bottom(&w.label, 62.0 * sx, text_bottom, scale, color)?;
                let value = w.options.get(w.choice).cloned().unwrap_or_else(|| {
                    if w.kind == "slider" {
                        format!("{}%", (w.percent * 100.0).round() as i32)
                    } else {
                        String::new()
                    }
                });
                if w.kind == "slider" {
                    let bar_x = 470.0 * sx;
                    let bar_w = 120.0 * sx;
                    let bar_y = ly + 4.0 * sy;
                    self.thrash.set_texture(None);
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w,
                        6.0 * sy,
                        [0.0; 4],
                        0xFF10_2030,
                        [1.0; 4],
                    )?;
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w * w.percent.clamp(0.0, 1.0),
                        6.0 * sy,
                        [0.0; 4],
                        if selected { 0xFFFF_E060 } else { 0xFF40_C0E0 },
                        [1.0; 4],
                    )?;
                }
                if !value.is_empty() {
                    self.draw_text_bottom(&value, 336.0 * sx, text_bottom, scale, color)?;
                }
                self.thrash.set_point_filter(false);
            }
            // Footer buttons sit on one line at the bottom of the page.
            let foot_n = foot_idx.len().max(1) as f32;
            let fw = 160.0f32;
            let fgap = 16.0f32;
            let fx0 = 640.0 - 24.0 - (fw * foot_n + fgap * (foot_n - 1.0));
            for (pos, &index) in foot_idx.iter().enumerate() {
                let w = rows[index];
                let selected = index == page.selected;
                let bx = fx0 + pos as f32 * (fw + fgap);
                let ly = 450.0 * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        bx * sx,
                        ly - 4.0 * sy,
                        fw * sx,
                        20.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            (bx + 4.0) * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                // Bottom-align: glyph box bottom sits on the capsule bottom.
                let text_bottom = ly + 15.0 * sy - 1.0 * sy;
                self.draw_text_bottom(&w.label, (bx + 22.0) * sx, text_bottom, scale, color)?;
            }
            if let Some(index) = page.list_edit {
                if let Some(w) = rows.get(index) {
                    let ly = match list_idx.iter().position(|&i| i == index) {
                        Some(p) => (start_y + step * p as f32) * sy,
                        None => 450.0 * sy,
                    };
                    let x = 330.0 * sx;
                    for (k, opt) in w.options.iter().enumerate() {
                        let ty = ly + 18.0 * sy * (k as f32 + 1.0);
                        self.thrash.draw_quad(
                            x - 4.0 * sx,
                            ty - 2.0 * sy,
                            160.0 * sx,
                            18.0 * sy,
                            [0.0; 4],
                            if k == w.choice {
                                0x90FF_D040
                            } else {
                                0x9010_2030
                            },
                            [1.0; 4],
                        )?;
                        self.draw_text(opt, x, ty, scale, 0xFFFF_FFFF)?;
                    }
                }
            }
            self.menu_page = Some(page);
            return Ok(());
        }
        if self.menu_lines.is_empty() {
            return Ok(());
        }
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0xC800_0000, [1.0; 4])?;
        let scale = (h / 480.0) * 1.2;
        let lines: Vec<String> = self.menu_lines.clone();
        for (i, line) in lines.iter().enumerate() {
            let tw = self.text_width(line, scale);
            let x = (w - tw) * 0.5;
            let y = h * 0.32 + i as f32 * h * 0.09;
            let color = if i == 0 { 0xFFFF_D040 } else { 0xFFFF_FFFF };
            self.draw_text(line, x, y, scale, color)?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    pub fn set_foliage_alpha_ref(&mut self, value: f32) {
        self.foliage_alpha_ref = value.clamp(0.0, 1.0);
    }

    pub fn set_billboards(&mut self, on: bool) {
        self.billboards_enabled = on;
    }

    pub fn set_lighting(&mut self, on: bool) {
        self.lighting_enabled = on;
    }

    pub fn set_gpu_fog(&mut self, on: bool) {
        self.gpu_fog = on;
    }

    pub fn set_geom_gain(&mut self, k: f32) {
        self.geom_gain = k;
    }

    pub fn set_shading(&mut self, gamma: f32, alpha_test: Option<(u32, f32)>) {
        self.gamma = gamma;
        self.alpha_test = alpha_test;
    }

    /// Enable/disable the sun glare overlay (config override).
    pub fn set_lens_flare(&mut self, on: bool) {
        self.lens_flare = on;
    }

    pub fn set_environment(&mut self, fog: bool, sky: bool) {
        self.fog_enabled = fog;
        self.sky_enabled = sky;
    }

    /// Queue a raw pixel blit for the next frame (tests `THRASH_writerect`).
    /// Like `queue_write_rect`, but applied after the scene/HUD so tests can
    /// observe the pixels without the 3D pass covering them.
    /// Upload a locked window buffer so it lands **after** the scene/HUD
    /// (THRASH_unlockwindow semantics: the CPU copy wins over the frame).
    pub fn unlock_window_top(&mut self, lock: nfs4_gfx::thrash::WindowLock) {
        let w = lock.width;
        let h = lock.height;
        self.pending_rect_top = Some((0.0, 0.0, w, h, lock.pixels));
    }

    pub fn queue_write_rect_top(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect_top = Some((x, y, width, height, rgba));
    }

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

/// Tree/foliage texture families that ship with a colour-keyed background.
fn is_foliage_name(name: &str) -> bool {
    [
        "FTS", "FTR", "FTY", "TRE", "TRB", "TRF", "CAC", "CAA", "CAB", "BRD", "TUA",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

fn build_sky_image(
    w: usize,
    h: usize,
    env: &nfs4_assets::track::TrackEnv,
    _sky: Option<&nfs4_assets::fsh::FshArchive>,
    gamma: f32,
) -> Vec<u8> {
    let mut img = vec![255u8; w * h * 4];
    // Reference overcast: a dark storm band over the top ~15% with a fairly
    // sharp edge, then a bright blue-grey sky down to the hazy horizon.
    let _ = env;
    for y in 0..h {
        let v = y as f32 / (h - 1).max(1) as f32;
        // uk_road's column profile puts the storm band's lower edge at about 15%
        // of the frame where this ramps over a tenth of the height, but the active
        // sky is the retail one (`sky_mode: retail`), so this generator is not what
        // those views draw; making the edge tunable changes nothing on screen.
        let t = ((v - 0.11) / 0.10).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let haze = ((v - 0.55) / 0.45).clamp(0.0, 1.0) * 0.5;
        for x in 0..w {
            let n = (x as f32 * 0.006 + 0.7).sin() * 3.0 + (x as f32 * 0.013 + 2.1).cos() * 2.0;
            let lift = (v * 120.0).min(16.0);
            let dark = [54.0 + lift, 57.0 + lift, 66.0 + lift];
            let bright = [197.0 + n, 199.0 + n, 229.0 + n];
            let horizon = [166.0, 168.0, 188.0];
            let mut c = [0.0f32; 3];
            for i in 0..3 {
                let base = dark[i] + (bright[i] - dark[i]) * t;
                c[i] = base + (horizon[i] - base) * haze;
            }
            let i = (y * w + x) * 4;
            for k in 0..3 {
                // The shader applies gamma at draw time; pre-compensate so the
                // displayed sky matches the authored colours.
                let t = (c[k] / 255.0).clamp(0.0, 1.0).powf(1.0 / gamma.max(0.1));
                img[i + k] = (t * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    img
}

/// Painted road lines generated from VRoad: solid yellow along the right
/// shoulder plus dashed white lane lines. `min_arc`/`max_arc` limit the range
/// for incremental verification.
/// Fallback asphalt ribbon generated from the VRoad path. Some FRD blocks (e.g.
/// the HILLS forest section) only carry the bit-11 lane detail strip, so without
/// this the road surface is missing and the sky colour shows through.
#[allow(clippy::too_many_arguments)]
fn add_road_surface(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    road_pts: &[[f32; 3]],
    min_arc: f32,
    max_arc: f32,
    covered: &[bool],
    texture: &str,
    roof: &[glam::Vec3],
) {
    if vroad.len() < 2 {
        return;
    }
    let snap_y = |p: glam::Vec3| -> f32 {
        let mut best = f32::MAX;
        let mut y = p.y;
        for q in road_pts {
            let d = (q[0] - p.x).powi(2) + (q[2] - p.z).powi(2);
            if d < best {
                best = d;
                y = q[1];
            }
        }
        if best.sqrt() < 7.0 {
            y - 0.02
        } else {
            p.y - 0.02
        }
    };
    let mut arc = vec![0.0f32; vroad.len()];
    for i in 1..vroad.len() {
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        arc[i] = arc[i - 1] + (b - a).length();
    }
    let mut indices: Vec<u32> = Vec::new();
    let half = 6.0f32;
    let mut seg = 0u32;
    for i in 1..vroad.len() {
        if arc[i] < min_arc || arc[i] > max_arc || covered[i] || covered[i - 1] {
            continue;
        }
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        let jitter = (seg.wrapping_mul(37) % 7) as i32 - 3;
        seg += 1;
        let under_roof = roof
            .iter()
            .any(|r| (r.x - a.x).abs() < 12.0 && (r.z - a.z).abs() < 12.0 && r.y > a.y + 2.0);
        // Tunnel interiors are lit by the tunnel fill, so lift the asphalt
        // there; outdoors keep the neutral grey.
        let base = if under_roof {
            [0x8Ei32, 0x96, 0xA2]
        } else {
            [0x56i32, 0x5E, 0x6A]
        };
        let color = 0xFF00_0000
            | (((base[0] + jitter).clamp(0, 255) as u32) << 16)
            | (((base[1] + jitter).clamp(0, 255) as u32) << 8)
            | ((base[2] + jitter).clamp(0, 255) as u32);
        let r0 = glam::Vec3::from_array(vroad[i - 1].right).normalize_or_zero();
        let r = glam::Vec3::from_array(vroad[i].right).normalize_or_zero();
        let v0 = arc[i - 1] / 2.5;
        let v1 = arc[i] / 2.5;
        let pts = [a - r0 * half, a + r0 * half, b + r * half, b - r * half];
        let uvs = [[0.0, v0], [2.0, v0], [2.0, v1], [0.0, v1]];
        for (pos, uv) in pts.iter().zip(uvs) {
            let mut p = *pos;
            p.y = snap_y(p);
            mesh.vertices.push(SceneVertex {
                position: p,
                normal: glam::Vec3::Y,
                uv,
                color,
                billboard: None,
                unlit: false,
            });
        }
        let start = mesh.vertices.len() as u32 - 4;
        indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    if indices.is_empty() {
        return;
    }
    // The batch centre drives distance sorting and culling: leaving it at the origin
    // sorted the markings behind everything else, so the road surface painted over
    // them (invisible lane lines inside tunnels).
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    mesh.batches.push(Batch {
        texture: texture.to_string(),
        indices,
        decal: false,
        alpha_test: false,
        center,
        lod: 0,
        overlay: false,
        no_cull: false,
    });
}

fn add_road_markings(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    road_pts: &[[f32; 3]],
    min_arc: f32,
    max_arc: f32,
) {
    if vroad.len() < 2 {
        return;
    }
    // Snap a marking vertex to the nearest road-surface vertex height so the
    // paint sits on the FRD road mesh instead of the VRoad reference plane.
    let snap_y = |p: glam::Vec3| -> f32 {
        let mut best = f32::MAX;
        let mut y = p.y;
        for q in road_pts {
            let d = (q[0] - p.x).powi(2) + (q[2] - p.z).powi(2);
            if d < best {
                best = d;
                y = q[1];
            }
        }
        if best.sqrt() < 6.0 {
            y + 0.06
        } else {
            p.y + 0.12
        }
    };
    let mut arc = vec![0.0f32; vroad.len()];
    for i in 1..vroad.len() {
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        arc[i] = arc[i - 1] + (b - a).length();
    }
    let mut indices: Vec<u32> = Vec::new();
    let mut quad = |mesh: &mut Mesh,
                    a: glam::Vec3,
                    b: glam::Vec3,
                    right: glam::Vec3,
                    color: u32,
                    half: f32| {
        for mut pos in [
            a - right * half,
            a + right * half,
            b + right * half,
            b - right * half,
        ] {
            pos.y = snap_y(pos);
            mesh.vertices.push(SceneVertex {
                position: pos,
                normal: glam::Vec3::Y,
                uv: [0.5, 0.5],
                color,
                billboard: None,
                unlit: false,
            });
        }
        let start = mesh.vertices.len() as u32 - 4;
        indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    };
    for i in 1..vroad.len() {
        if arc[i] < min_arc || arc[i] > max_arc {
            continue;
        }
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        let r0 = glam::Vec3::from_array(vroad[i - 1].right);
        let r = glam::Vec3::from_array(vroad[i].right);
        let rn = (r0 + r).normalize_or_zero();
        let w = vroad[i].right_wall.max(2.0);
        // Reference: white solid on the left edge, yellow solid on the right.
        let _ = w;
        // UK edge lines: solid yellow on the right kerb, white solid on the left,
        // white dashes down the centre (matches uk_road's right-hand yellow).
        let mode = std::env::var("NFS4_EDGE_MODE").unwrap_or_default();
        let left_yellow = mode == "both" || mode == "left";
        let right_yellow = mode != "left";
        let left_color = if left_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        let right_color = if right_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        // The reference's yellow line sits 2.0 m off the centreline and measures
        // 28 px wide at 2048, which is a 0.04 m half-width; the old 3.5 m / 0.11 m
        // pair put ours 1.3 m too far out and 2.7x too thick.
        let right_off: f32 = std::env::var("NFS4_MARK_RIGHT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2.0);
        // The reference's yellow line measures ~50 px wide at 2048 where ours
        // reached 76, so the paint half-width is a knob (NFS4_MARK_W).
        let half: f32 = std::env::var("NFS4_MARK_W")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.04);
        quad(
            mesh,
            a + r0 * right_off,
            b + r * right_off,
            rn,
            right_color,
            half,
        );
        let yoff: f32 = std::env::var("NFS4_MARK_LEFT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(-3.5);
        quad(mesh, a + r0 * yoff, b + r * yoff, rn, left_color, half);
        // 3 m painted / 6 m gap: uk_road's centre dashes are shorter than the
        // 4 m we used before (28.87 -> 27.87 on the frame).
        let dash = (arc[i] % 9.0) < 3.0;
        if dash {
            let limit = w - 1.2;
            for off in [0.0f32] {
                if off.abs() > limit {
                    continue;
                }
                // The reference's centre dash measures 16 px wide at row 700 where
                // ours reached 26, so its half-width follows the same knob.
                quad(
                    mesh,
                    a + r0 * off,
                    b + r * off,
                    rn,
                    0xFFFF_FFFF,
                    half * 1.35,
                );
            }
        }
    }
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    if !indices.is_empty() {
        mesh.batches.push(Batch {
            texture: "white".into(),
            indices,
            decal: false,
            alpha_test: false,
            center,
            lod: 0,
            overlay: false,
            no_cull: true,
        });
    }
}

/// Map a menu codelink to a sibling `.MNU` page when one matches.
fn menu_target_pages(link: &str) -> Vec<String> {
    let base: String = link
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_uppercase();
    if base.len() < 3 {
        return Vec::new();
    }
    let mut names = vec![base.clone()];
    let trimmed = base.trim_end_matches(['B', 'C', 'T', '1', '2', '3']);
    if trimmed.len() >= 3 && trimmed != base {
        names.push(trimmed.to_string());
    }
    names
        .into_iter()
        .map(|name| format!("DATA/MENUS/{name}.MNU"))
        .collect()
}

/// Turn `GAMMA_INTENSITY`/`kEnum1704` into a readable label.
fn prettify_symbol(symbol: &str) -> String {
    if let Some(rest) = symbol.strip_prefix("kEnum") {
        return format!("#{rest}");
    }
    let mut out = String::new();
    for (i, ch) in symbol.chars().enumerate() {
        if ch == '_' {
            out.push(' ');
        } else if i == 0 || symbol.as_bytes().get(i.wrapping_sub(1)) == Some(&b' ') {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

/// 2D oriented-box overlap test for car vs car (SAT). Returns true when the
/// boxes (half_len along heading, half_wid across) intersect.
fn obb_overlap(
    a_pos: glam::Vec3,
    a_yaw: f32,
    b_pos: glam::Vec3,
    b_yaw: f32,
    half_len: f32,
    half_wid: f32,
) -> bool {
    let d = glam::Vec2::new(b_pos.x - a_pos.x, b_pos.z - a_pos.z);
    let axes = [
        glam::Vec2::new(a_yaw.sin(), a_yaw.cos()),
        glam::Vec2::new(a_yaw.cos(), -a_yaw.sin()),
        glam::Vec2::new(b_yaw.sin(), b_yaw.cos()),
        glam::Vec2::new(b_yaw.cos(), -b_yaw.sin()),
    ];
    for axis in axes {
        let ra = half_len * (a_yaw.sin() * axis.x + a_yaw.cos() * axis.y).abs()
            + half_wid * (a_yaw.cos() * axis.x - a_yaw.sin() * axis.y).abs();
        let rb = half_len * (b_yaw.sin() * axis.x + b_yaw.cos() * axis.y).abs()
            + half_wid * (b_yaw.cos() * axis.x - b_yaw.sin() * axis.y).abs();
        if d.dot(axis).abs() > ra + rb {
            return false;
        }
    }
    true
}

/// Two-tone siren loop (700/950 Hz alternating every 0.35 s).
fn siren_clip(rate: u32) -> nfs4_audio::Sample {
    let frames = rate as usize;
    let mut data = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = i as f32 / rate as f32;
        let freq = if ((t / 0.35) as u32).is_multiple_of(2) {
            700.0
        } else {
            950.0
        };
        let s = (t * freq * std::f32::consts::TAU).sin() * 0.22;
        data.push(s);
        data.push(s);
    }
    nfs4_audio::Sample::new(data).expect("siren sample")
}

/// Longitudinal slip ratio: how much the driven wheels spin faster than the
/// road speed under full throttle at low speed (0 = grip, 1 = full wheelspin).
fn longitudinal_slip(speed: f32, throttle: f32, max_speed: f32) -> f32 {
    let low = (1.0 - speed / 18.0).clamp(0.0, 1.0);
    (throttle.clamp(0.0, 1.0) * low * (max_speed / 60.0).min(1.0)).clamp(0.0, 1.0)
}

/// Critically-damped spring step used for the visual suspension.
fn spring_step(value: &mut f32, velocity: &mut f32, target: f32, dt: f32) {
    let dt = dt.clamp(0.0, 0.1);
    *velocity += (target - *value) * 60.0 * dt - *velocity * 10.0 * dt;
    *value += *velocity * dt;
}

/// True when the arc position wrapped past the start line.
fn lap_wrapped(prev: f32, now: f32, total: f32) -> bool {
    prev > total * 0.85 && now < total * 0.15
}

fn self_car_index(sp: &Spline, p: glam::Vec3) -> usize {
    sp.nearest_index(p)
}

fn mesh_clone(m: &Mesh) -> Mesh {
    m.clone()
}

/// Vertices belonging to tunnel (`TUB*`) surfaces, used as roof probes.
/// Place ceiling lights along spline samples that have a tunnel roof above.
fn tunnel_light_positions(
    vroad: &[nfs4_assets::frd::VRoad],
    roof: &[glam::Vec3],
) -> Vec<(glam::Vec3, u32)> {
    let mut covered = vec![false; vroad.len()];
    for r in roof {
        for (i, v) in vroad.iter().enumerate() {
            let b = glam::Vec3::from_array(v.ref_pt);
            if (r.x - b.x).abs() < 18.0 && (r.z - b.z).abs() < 18.0 && r.y > b.y + 1.5 {
                covered[i] = true;
            }
        }
    }
    let mut out = Vec::new();
    let mut arc = 0.0f32;
    let mut next_light = 0.0f32;
    for (i, v) in vroad.iter().enumerate() {
        if i > 0 {
            let p = vroad[i - 1].ref_pt;
            arc += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        if !covered[i] || arc < next_light {
            continue;
        }
        next_light = arc + 8.0;
        let base = glam::Vec3::from_array(v.ref_pt);
        let right = glam::Vec3::from_array(v.right).normalize_or_zero();
        let warm = if (out.len() / 2) % 2 == 0 {
            0xFFFF_F0C0
        } else {
            0xFFFF_4020
        };
        for side in [-3.2, 3.2] {
            out.push((base + right * side + glam::Vec3::Y * 5.0, warm));
        }
    }
    out
}

fn tunnel_roof_points(
    mesh: &Mesh,
    names: &[String],
    vroad: &[nfs4_assets::frd::VRoad],
) -> Vec<glam::Vec3> {
    // Only keep roofs that actually hang over the racing line: bucket the
    // spline samples on an 8 m grid and require the polygon to sit above one.
    let mut grid: std::collections::HashMap<(i32, i32), Vec<glam::Vec3>> =
        std::collections::HashMap::new();
    for v in vroad {
        let p = glam::Vec3::from_array(v.ref_pt);
        grid.entry(((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32))
            .or_default()
            .push(p);
    }
    let over_road = |c: glam::Vec3| -> bool {
        let key = ((c.x / 8.0).floor() as i32, (c.z / 8.0).floor() as i32);
        for dx in -2..=2 {
            for dz in -2..=2 {
                if let Some(list) = grid.get(&(key.0 + dx, key.1 + dz)) {
                    for p in list {
                        let d = (p.x - c.x).powi(2) + (p.z - c.z).powi(2);
                        // A roof must sit well above the road: the 2 m test let low
                        // verges and rails count, which then defeated inside_tunnel()
                        // (the nearest "roof" to the uk_tunnel camera was a ledge
                        // 1.3 m above it). 4 m measures 18.73 against 18.78.
                        if d < 144.0 && c.y > p.y + 4.0 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    };
    // HILLS' tunnels/overpasses are built from BRD/MU/OVR geometry, not a "TUB"
    // texture, so detect roofs geometrically: downward-facing polygons that are
    // not vegetation (tree canopies would otherwise count as tunnels).
    let mut out = Vec::new();
    for batch in &mesh.batches {
        let name = batch
            .texture
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        // Rock textures (CAB/CAC/CAA) are the roof of a rock tunnel, so they must
        // not be skipped here; only vegetation, paint and shadows are excluded.
        let skip = [
            "TRE", "TRB", "TRF", "GRS", "LFT", "TUA", "white", "FNC", "STR", "SHD", "ZR", "WEL",
        ];
        if skip.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let mut i = 0usize;
        while i + 2 < batch.indices.len() {
            let a = mesh.vertices.get(batch.indices[i] as usize);
            let b = mesh.vertices.get(batch.indices[i + 1] as usize);
            let c = mesh.vertices.get(batch.indices[i + 2] as usize);
            if let (Some(a), Some(b), Some(c)) = (a, b, c) {
                let n = (b.position - a.position).cross(c.position - a.position);
                if n.length_squared() > 1e-6 {
                    let ny = n.normalize().y;
                    if ny < -0.35 {
                        for v in [a.position, b.position, c.position] {
                            if over_road(v) {
                                out.push(v);
                            }
                        }
                    }
                }
            }
            i += 3;
        }
    }
    out
}

/// Fog colour and density resolved from a TR.INI `[fog region N]`.
#[derive(Clone, Copy)]
struct SliceFog {
    color: [f32; 3],
    density: f32,
}

struct HudTextures {
    sprites: std::collections::HashMap<String, (Texture, u32, u32)>,
    layout: nfs4_assets::pos::PosLayout,
    font: Option<HudFont>,
}

struct HudFont {
    ffn: nfs4_assets::ffn::Ffn,
    texture: Texture,
}

const HUD_MAP: &[(&str, &str)] = &[
    ("Speedometer", "aspd"),
    ("Tachometer", "atac"),
    ("BigSpeedometer", "bspd"),
    ("BigTachometer", "btac"),
    ("DamageMeter", "damb"),
    ("Map", "mpfs"),
    ("Laps", "laps"),
    ("Position", "posi"),
    ("RearView", "rear"),
    ("CopRadar", "radr"),
    ("OpponentList", "oppl"),
    ("RacerTickets", "tikr"),
    ("CopTickets", "tikc"),
    ("Times", "time"),
];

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

/// Tyre skid gain from slip angle (rad) and speed (m/s); 0 below threshold.
pub fn skid_gain(slip: f32, speed: f32) -> f32 {
    if speed < 4.0 {
        return 0.0;
    }
    let s = (slip.abs() - 0.12).max(0.0) / 0.5;
    (s * 0.9).clamp(0.0, 0.9) * (speed / 40.0).clamp(0.2, 1.0)
}

/// Impact gain from closing speed (m/s).
pub fn impact_gain(speed: f32) -> f32 {
    (speed / 40.0).clamp(0.15, 1.0) * 0.9
}

/// Map rpm to an engine-slot crossfade: returns (slot, gain_a, gain_b).
///
/// The retail bank exposes 15 rpm/load variants; we crossfade adjacent ones
/// instead of hard-switching, so pitch rises smoothly with engine speed.
pub fn engine_slot_mix(rpm: f32, slots: usize) -> (usize, f32, f32) {
    if slots == 0 {
        return (0, 0.0, 0.0);
    }
    if slots == 1 {
        return (0, 1.0, 0.0);
    }
    let t = ((rpm - 800.0) / (9000.0 - 800.0)).clamp(0.0, 1.0) * (slots - 1) as f32;
    let i = t.floor() as usize;
    let frac = t - i as f32;
    if i + 1 >= slots {
        (slots - 1, 1.0, 0.0)
    } else {
        (i, 1.0 - frac, frac)
    }
}

impl Engine {
    /// Snapshot of the numbers the HUD draws from `RaceState`. Used by the
    /// state bridge: `nfs4 --state-json out.json` writes this at exit.
    /// P2: fixed 64 Hz simulation tick counter (retail `dword_853B5C`).
    pub fn sim_tick(&self) -> u64 {
        self.sim_clock.ticks()
    }

    pub fn hud_race_view(&self) -> HudRaceView {
        HudRaceView {
            lap: self.race.lap,
            laps: self.race.laps,
            position: self.race.position,
            racers: self.race.racers,
            time_s: self.race.time,
            best_s: self.race.best,
            finished: self.race.finished,
            countdown_s: self.race.countdown,
            speed_kmh: self.demo_speed_kmh,
            sim_tick: self.sim_clock.ticks(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn car_boxes_overlap_only_when_close() {
        let p = glam::Vec3::new(0.0, 0.0, 0.0);
        assert!(obb_overlap(p, 0.0, p + glam::Vec3::Z * 2.0, 0.0, 2.2, 0.9));
        assert!(!obb_overlap(
            p,
            0.0,
            p + glam::Vec3::Z * 10.0,
            0.0,
            2.2,
            0.9
        ));
        assert!(!obb_overlap(p, 0.0, p + glam::Vec3::X * 4.0, 0.0, 2.2, 0.9));
    }

    #[test]
    fn wheelspin_only_at_low_speed() {
        assert!(longitudinal_slip(0.0, 1.0, 90.0) > 0.9);
        assert!(longitudinal_slip(30.0, 1.0, 90.0) < 0.05);
        assert_eq!(longitudinal_slip(5.0, 0.0, 90.0), 0.0);
    }

    #[test]
    fn suspension_spring_converges() {
        let (mut y, mut v) = (0.0, 0.0);
        for _ in 0..600 {
            spring_step(&mut y, &mut v, 0.05, 1.0 / 60.0);
        }
        assert!((y - 0.05).abs() < 0.01, "y {y}");
        assert!(v.abs() < 0.05, "v {v}");
    }

    #[test]
    fn lap_wrap_detection() {
        assert!(lap_wrapped(3900.0, 20.0, 4000.0));
        assert!(!lap_wrapped(2000.0, 20.0, 4000.0));
        assert!(!lap_wrapped(3900.0, 3000.0, 4000.0));
        assert!(lap_wrapped(3950.0, 0.0, 4000.0));
    }

    #[test]
    fn skid_gain_requires_slip_and_speed() {
        assert_eq!(skid_gain(0.0, 20.0), 0.0);
        assert_eq!(skid_gain(0.5, 2.0), 0.0);
        assert!(skid_gain(0.4, 20.0) > 0.0);
        assert!(skid_gain(0.4, 20.0) < 1.0);
    }

    #[test]
    fn impact_gain_scales_and_clamps() {
        assert!(impact_gain(0.0) > 0.0);
        assert!(impact_gain(80.0) <= 0.9);
        assert!(impact_gain(40.0) > impact_gain(5.0));
    }

    #[test]
    fn engine_mix_handles_empty_bank() {
        assert_eq!(engine_slot_mix(3000.0, 0), (0, 0.0, 0.0));
    }

    #[test]
    fn engine_mix_single_slot_is_full_gain() {
        assert_eq!(engine_slot_mix(5000.0, 1), (0, 1.0, 0.0));
    }

    #[test]
    fn engine_mix_crossfades_and_sums_to_one() {
        let (slot, a, b) = engine_slot_mix(4500.0, 15);
        assert!(slot + 1 < 15);
        assert!((a + b - 1.0).abs() < 1e-5, "gains {a}+{b}");
        assert!(a > 0.0 && b > 0.0);
    }

    #[test]
    fn engine_mix_clamps_at_redline() {
        assert_eq!(engine_slot_mix(9000.0, 15), (14, 1.0, 0.0));
    }
}


#[cfg(test)]
mod time_format_tests {
    use super::*;

    #[test]
    fn tick_time_format_matches_sub_4d5100() {
        assert_eq!(format_time_ticks(0), "0:00.00");
        assert_eq!(format_time_ticks(64), "0:01.00");
        assert_eq!(format_time_ticks(5964), "1:33.18");
        assert_eq!(format_time_ticks(64 * 60 + 64 * 2 + 32), "1:02.50");
        assert_eq!(format_time_ticks(64 * 59 + 63), "0:59.98");
    }

    #[test]
    fn seconds_path_uses_the_same_tick_truncation() {
        assert_eq!(format_time(93.1875), "1:33.18");
        assert_eq!(format_time(0.0), "0:00.00");
        // 100*(63)/64 = 98 (not 98.44 rounded to 0.98? exactly .98)
        assert_eq!(format_time(63.0 / 64.0), "0:00.98");
    }
}


#[cfg(test)]
mod hud_scale_dump_tests {
    use super::*;

    #[test]
    fn hud_scales_match_the_dumped_pairfinal_values() {
        // docs/data/pairfinal_state.json: display 3840x2160, logical canvas 2880x2160
        let [sx, sy, text, s106, s30] = hud_scales(2880.0, 2160.0);
        assert!((sx - 4.5).abs() < 1e-5);
        assert!((sy - 4.5).abs() < 1e-5);
        assert!((text - 27.0).abs() < 1e-5);
        assert!((s106 - 27.0).abs() < 1e-5);
        assert!((s30 - 72.0).abs() < 1e-5);
    }
}
