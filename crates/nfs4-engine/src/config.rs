//! Runtime configuration (`nfs4.yaml`).
//!
//! The project deliberately uses YAML for its *own* configuration. The game's
//! original `nfs4.ini` / `TR.INI` remain supported **as data** (they are what
//! the retail engine reads), but nothing in this repository writes or requires
//! INI for its own settings.

use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RaceConfig {
    /// Spawn the police unit (Hot Pursuit style) with siren and radar.
    pub police: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub race: RaceConfig,
    /// Where original-format player data (config.dat) is written when the game
    /// directory is read-only. Defaults to `cache/savedata`.
    pub save_dir: Option<String>,
    #[serde(default)]
    pub sync: SyncConfig,
    #[serde(default)]
    pub audio: AudioConfig,
    pub game: Option<String>,
    pub track: Option<String>,
    pub car: Option<String>,
    pub window: WindowConfig,
    pub render: RenderConfig,
    pub debug: DebugConfig,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AlphaTestConfig {
    /// D3D CMP function: 1 NEVER .. 8 ALWAYS (2 LESS, 7 GREATEREQUAL).
    pub func: u32,
    pub reference: f32,
}

impl Default for AlphaTestConfig {
    fn default() -> Self {
        Self {
            func: 7,
            reference: 0.5,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderConfig {
    pub sky: bool,
    pub fog: bool,
    pub hud: bool,
    /// HUD layout file under DATA/GAMEART (HUD0 4:3 top dials, HUD1 widescreen
    /// with big dials bottom-right, HUD2 alternate).
    pub hud_layout: String,
    /// Render a live rear-view mirror into the HUD RearView rect.
    pub live_mirror: bool,
    /// Override the widescreen flag from config.dat (None = use the save).
    pub widescreen: Option<bool>,
    /// Override the sun-glare setting from config.dat (None = use the save).
    #[serde(default)]
    pub lens_flare: Option<bool>,
    /// Sky-bounce tint applied to the ambient term (0 = neutral, 1 = fully the
    /// authored sky-bottom colour). 0.3 is the value validated against the refs.
    #[serde(default)]
    pub ambient_tint: Option<f32>,
    /// Per-material texture gain, `"PREFIX=r,g,b;PREFIX2=1.2"`. Retail's ground
    /// sheets are brighter than the reference's lit slopes, so the vegetation
    /// families are pulled down here rather than by a global brightness change,
    /// which would also darken the road and the sky.
    #[serde(default)]
    pub tex_gain_map: Option<String>,
    /// Multiplier on foliage billboard size. The reference's trees measure
    /// slightly smaller than the sheet's nominal size (uk_road 26.485 -> 26.470 at
    /// 0.85, and 26.63 at 1.2).
    #[serde(default)]
    pub tree_scale: Option<f32>,
    /// World-space size of one ground texture tile. The data-derived default is
    /// 2.5; the reference's slope detail matches 4.0 better (uk_road 26.467 to
    /// 26.44) and larger values fall off again sharply (26.67 at 8).
    #[serde(default)]
    pub uv_scale: Option<f32>,
    /// Track environment variant: `TR` (day, default), `TRN` (night) or `TRNW`
    /// (night wet). The retail build ships `TR.INI` / `TRN.INI` / `TRNW.INI`.
    #[serde(default)]
    pub env_variant: Option<String>,
    /// Sky composition: `bands` (default, hand-authored) or `retail`, which
    /// reproduces `sub_4C9C30`'s 8-step two-colour gradient.
    #[serde(default)]
    pub sky_mode: Option<String>,
    /// How much of the frame height the retail sky gradient covers. The road view
    /// measures best with the full height (21.5882 -> 21.5597) where the hud and
    /// capture views ignore it entirely.
    #[serde(default)]
    pub sky_span: Option<f32>,
    /// Height where the topmost sky band ends, as a fraction of the logical
    /// height. The band boundary is visible where the two colours differ, so
    /// where it sits changes how much of it the frame shows.
    pub sky_top_end: Option<f32>,
    /// Uniform scale on the player's car. The hud view measures best at 1.06 and
    /// the dump capture at 1.10 where the tunnel prefers the real size.
    #[serde(default)]
    pub car_scale: Option<f32>,
    /// Ambient light on the scene. The hud view and the capture measure best at
    /// 0.70 where the road and tunnel views keep the 0.75 default.
    #[serde(default)]
    pub ambient: Option<f32>,
    /// Name prefix of a SKY.QFS panorama to lay across the horizon behind the
    /// terrain (for example "HDC2"). Empty leaves the sky as a gradient.
    #[serde(default)]
    pub panorama: Option<String>,
    /// Pre-compensate the sky colours for the output gamma so the displayed sky
    /// equals the authored TR.INI colour.
    #[serde(default)]
    pub sky_precompensate: Option<bool>,
    /// Mid-tone contrast applied to the ground (GR*) textures at upload, to undo
    /// the flattening of the output gamma. `None` = untouched.
    #[serde(default)]
    pub texture_contrast: Option<f32>,
    /// Gamma used for the HUD panels (their art is authored display-ready). The
    /// reference screenshots were captured with different in-game gamma settings,
    /// so this is per config; default 1.0.
    #[serde(default)]
    pub hud_gamma: Option<f32>,
    /// Extra scale for the position-list text (the uk_* references' rows are
    /// larger than the capture-derived size).
    #[serde(default)]
    pub hud_list_scale: Option<f32>,
    /// Vertical FOV of the rear-view mirror camera. A convex mirror is very wide;
    /// `uk_hud`'s mirror reads better at ~120 degrees than the 55 default.
    #[serde(default)]
    pub mirror_fov: Option<f32>,
    /// Skip the mirror's horizontal flip. The reference's mirror measures better
    /// unflipped (the mirror region 42.69 -> 42.24, the frame 19.1307 -> 19.1133).
    pub mirror_noflip: Option<bool>,
    /// Draw the racer/cop ticket panels. Retail shows them only when a ticket has
    /// been earned, so this defaults to off.
    #[serde(default)]
    pub tickets_panel: Option<bool>,
    /// Brightness gain applied to the road (WEL*) textures at upload. The
    /// reference's asphalt is about 12 levels brighter than ours in uk_road, but
    /// the tunnel and HUD shots prefer the raw art.
    #[serde(default)]
    /// Asphalt brightness: a scalar (`road_gain: 1.3`) or a per-channel triple
    /// (`road_gain: "1.28,1.30,1.44"`), which is what matches uk_road's bluer
    /// asphalt.
    pub road_gain: Option<serde_yaml::Value>,
    /// Procedural roadside trees, `Some(step)` = place a tree every `step` VRoad
    /// samples. Off by default: the placement is generated (HILLS ships the tree
    /// art but no tree geometry), and it improves realism at the cost of the
    /// per-pixel metric (28.19 -> 28.43 on uk_road).
    #[serde(default)]
    pub trees: Option<u32>,
    /// Explicitly placed trees: `"x,z,height;x,z,height;..."` in world space. Used
    /// to match the reference's silhouettes, which are absent from the FRD.
    #[serde(default)]
    pub trees_at: Option<String>,
    /// Minimap interior colour, `"RRGGBB"` or `"0xRRGGBB"`; default 1D3537.
    #[serde(default)]
    pub map_bg: Option<String>,
    /// Alpha of the map fill, 0..255. The panel is translucent in retail, so the
    /// capture over bright sky reads (97,134,120) while uk_hud over dark scene
    /// reads (33,74,50); 0 shows only the grid and route over the scene.
    #[serde(default)]
    pub map_bg_alpha: Option<u32>,
    /// Colour of the second sky band, `"RRGGBB"`. The dump capture's sky reads
    /// (172..207) where the TR.INI-derived band gives (125..145); the override is
    /// per-config because the JPEG references sit under it.
    #[serde(default)]
    pub sky_2: Option<String>,
    /// Colour of the topmost sky band, `"RRGGBB"`.
    #[serde(default)]
    pub sky_top: Option<String>,
    /// Fog colour scale, `"r,g,b"` (default 1,1,1). uk_tunnel's haze is bluer than
    /// the INI colour.
    #[serde(default)]
    pub fog_tint: Option<String>,
    /// Rock (CA*) brightness, a scalar or "r,g,b". uk_tunnel's ceiling reads about
    /// 14 levels darker than the reference; 1.25 improves both the band and the frame.
    #[serde(default)]
    pub rock_gain: Option<serde_yaml::Value>,
    /// Opacity of the SKY.QFS cloud cards. 0 disables them: our cards are hard
    /// rectangles, so the reference's soft overcast is better served by the
    /// procedural streaks alone.
    #[serde(default)]
    pub cloud_alpha: Option<f32>,
    /// Procedural value-noise cloud sheet: the shipped SKY.QFS "CH" card has a
    /// keyed-out alpha of 0, so its quads never show; the proc sheet rebuilds
    /// alpha from noise and the overcast structure reads.
    pub cloud_proc: Option<bool>,
    /// Painted lane markings. Default on; the tunnel reference frames a section
    /// whose lines are on the opposite side, so drawing ours reads as an error.
    #[serde(default)]
    pub markings: Option<bool>,
    /// Distance culling for track batches (metres, 0 disables).
    pub cull_distance: f32,
    /// Draw every FRD geometry layer at every distance (highest visual standard,
    /// no LOD band culling).
    pub max_detail: bool,
    /// Sun intensity multiplier (1.0 = the track's own value). Lower values make
    /// the scene read like the overcast reference shots.
    #[serde(default)]
    pub sun_scale: Option<f32>,
    /// Horizontal offset of the TIME panel as a fraction of the frame width.
    #[serde(default)]
    pub hud_time_dx: Option<f32>,
    /// Road surface UV tiling in metres (lateral, along the arc).
    #[serde(default)]
    pub road_uv: Option<(f32, f32)>,
    /// Was meant to use the HUD rects measured from the 16:9 RenderDoc capture
    /// instead of the stretched 4:3 references, but the flag is stored and never
    /// read, so setting it changes nothing. The HUD always lays out on a 4:3 canvas
    /// scaled by height, which already reproduces the references to within two
    /// pixels. Kept so existing configuration files still parse.
    #[serde(default)]
    pub hud_16x9: Option<bool>,
    /// Alpha-test threshold applied to the HUD sprites. The sprites are soft-edged,
    /// and dropping their faint pixels measures better on some views than others
    /// (uk_road wants 0.35, uk_hud wants it effectively off), so it is per-config.
    #[serde(default)]
    pub hud_alpha_test: Option<f32>,
    /// Sheet name for the speedometer's face (`<max>L` carries ticks and rim with
    /// no numerals). Empty leaves the dial on its procedural ring, which measures
    /// better on uk_road while uk_hud prefers the sheet.
    #[serde(default)]
    pub dial_sheet: Option<String>,
    /// How far behind the car the rear-view mirror's camera sits. Zero is the
    /// physical placement and measures best on the two uk_* views, but the dump
    /// capture wants 2.2, so it is per-config.
    #[serde(default)]
    pub mirror_dist: Option<f32>,
    /// Match the stretched 4:3 HUD framing of the uk_* references (list/rows are
    /// taller there than in the native 16:9 capture).
    #[serde(default)]
    pub hud_43: Option<bool>,
    /// Letterbox bars as fractions of the frame height `[top, bottom]`, matching
    /// the reference captures (content y 85..1450 of 1536).
    #[serde(default)]
    pub letterbox: Option<(f32, f32)>,
    /// Override the sky's main band colour (0xRRGGBB); only used by the flat-band
    /// fallback (NFS4_SKY_FLAT=1), the default sky comes from the track env.
    #[serde(default)]
    pub sky_band2: Option<u32>,
    /// Extra vertical offset (pixels at 480p) for menu labels.
    pub menu_text_bias: f32,
    /// Label alignment inside a button: top / center / bottom.
    pub menu_text_align: String,
    /// LOD switch distances for chunk 2 (low) / chunk 4 (high).
    pub lod_near: f32,
    pub lod_far: f32,
    /// Localisation used by menu pages (TEXT.<LANG>, e.g. ENG/FRE/GER).
    pub menu_language: String,
    /// Fog falloff: linear / exp / exp2.
    pub fog_mode: crate::scene::FogMode,
    /// Exponential fog density (exp/exp2 only).
    pub fog_density: f32,
    /// Linear fog start distance in metres (default 300).
    pub fog_start: f32,
    /// Linear fog end distance in metres (default from TR.INI).
    pub fog_end: f32,
    /// Alpha-test reference for foliage cutout (0..1).
    pub foliage_alpha_ref: f32,
    /// Camera-facing foliage billboards.
    pub billboards: bool,
    /// Directional + ambient lighting from TrackEnv sun.
    pub lighting: bool,
    /// Apply fog in the shader (vulkana modes) instead of CPU per-vertex.
    pub gpu_fog: bool,
    /// Output gamma (state 46); 1.0 = unchanged.
    pub gamma: f32,
    /// Exponent on the sky gradient's parameter (1.0 = linear). uk_road's reference
    /// is slightly faster off the horizon, so 2.0 trims the sky band.
    #[serde(default = "one")]
    pub sky_curve: f32,
    /// Car paint scale, `"r,g,b"`. The reference's silver body is much brighter and
    /// bluer than the raw art under our lighting; this is a material correction like
    /// the dial tint.
    #[serde(default)]
    pub car_tint: Option<String>,
    /// Camera-direction fill light on the car body (retail rear faces read
    /// bright in the references); 0.35 matches the uk_hud rear panel.
    pub car_fill: Option<f32>,
    /// Multiplies the car's texture sheets ("r,g,b"). The paint colour is baked
    /// into the sheet, so this is the only way to match the reference's
    /// lavender-white body (vertex colours clip before they can reach it).
    pub car_tex_tint: Option<String>,
    /// Multiplier on the track vertices' colours (default 1.0 = off). The
    /// retail-correct gamma/ambient leave opaque geometry ~1.6x dark; this lifts
    /// the geometry only, leaving the sky untouched.
    #[serde(default = "one")]
    pub geom_gain: f32,
    /// Optional alpha test (D3D CMP function 1..8 + reference 0..1).
    pub alpha_test: Option<AlphaTestConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AudioConfig {
    /// Open the SDL3 playback device.
    pub enabled: bool,
    pub sample_rate: u32,
    /// Play a 220 Hz loop (device smoke test).
    pub demo_tone: bool,
    /// Reverb wet mix while inside a tunnel (0 disables).
    pub tunnel_reverb: f32,
    /// Background music ASF name (e.g. GAME1); None disables music.
    pub music: Option<String>,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            sample_rate: nfs4_audio::DEFAULT_SAMPLE_RATE,
            demo_tone: false,
            tunnel_reverb: 0.35,
            music: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SyncConfig {
    /// `audio_master` (default), `fixed`, or `off`.
    pub mode: crate::timing::SyncMode,
    /// Fixed timestep for `mode: fixed` (original game ran at 30/60 Hz).
    pub fixed_hz: u32,
    /// Warn when |video - audio| exceeds this many milliseconds.
    pub max_drift_ms: f32,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            mode: crate::timing::SyncMode::AudioMaster,
            fixed_hz: 60,
            max_drift_ms: 100.0,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DebugConfig {
    pub frames: Option<u64>,
    pub screenshot: Option<String>,
    pub selftest: bool,
    /// Placeholder speed for HUD needles until P2 physics is wired (km/h).
    pub demo_speed_kmh: f32,
    /// Placeholder engine RPM for the tacho needle (0 derives it from speed);
    /// static reference frames set it to the needle angle the reference shows.
    #[serde(default)]
    pub demo_rpm: f32,
    /// Gear badge text for static reference frames ("" keeps the derived one).
    /// The uk_road reference shows "2" beside a moving car.
    #[serde(default)]
    pub demo_gear: String,
    /// Auto-throttle + gentle steering for the P2 preview.
    pub autodrive: bool,
    /// Start position along the VRoad centreline (metres).
    pub start_s: f32,
    /// Place the player's car this many metres in front of the static camera,
    /// independent of `start_s` (which also selects the fog region).
    #[serde(default)]
    pub car_dist: f32,
    /// Vertical offset applied to the placed car (metres). The reference's car sits
    /// slightly lower in frame than ours on the road plane.
    #[serde(default)]
    pub car_dy: f32,
    /// Fixed position-list content for static reference frames:
    /// `["Ace:4466DD", "Scream:D8DEE6", ...]` (slowest first, player last).
    #[serde(default)]
    pub list_rows: Option<Vec<String>>,
    /// Static camera `[x, y, z, yaw, pitch, fov_deg]` for reference shots.
    pub static_cam: Option<[f32; 6]>,
    /// Spawn the car and rivals but do not draw the player car.
    pub hide_car: bool,
    /// Spawn opponents for the HUD but do not draw their cars.
    pub hide_opponents: bool,
    /// Player name shown in the position list.
    pub player_name: String,
    /// Rival start spacing along the spline (metres, default 30).
    pub rival_spacing: f32,
    /// Explicit track positions (arc distance) for the rivals, for views whose
    /// reference places them at known points. Empty keeps the spacing rule.
    #[serde(default)]
    pub rival_arcs: Vec<f32>,
    /// Skip the 3-2-1 countdown for static reference screenshots.
    pub skip_countdown: bool,
    /// Override the remaining countdown in seconds (debug; align a screenshot
    /// with a dump-frame countdown phase, e.g. 0.9 -> light state 1).
    #[serde(default)]
    pub countdown_s: Option<f32>,
    /// Rotate the spawned car 180° (reference shots look back along the track).
    pub flip_car: bool,
    /// Demo best-lap time in seconds (reference HUD shows the recorded best lap).
    pub best_lap_s: f32,
    /// Opacity of the time panel's fill, 0-255. The capture and uk_hud show it as
    /// glass over the scene, where uk_road has it opaque; 255 keeps it solid.
    #[serde(default = "default_time_alpha")]
    pub time_alpha: u8,
    /// Seed the current lap clock (seconds) so a still frame can reproduce a
    /// reference HUD timestamp such as `0:25.29`.
    #[serde(default)]
    pub race_time_s: f32,
    /// Chase camera style: `chase` (default), `near`, `far`, `bumper`, `hood`.
    pub camera: String,
    /// Extra steering for boundary/collision tests (autodrive).
    pub steer_bias: f32,
    /// Spawn offset across the road (metres) for boundary tests.
    pub lateral_offset: f32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fullscreen: false,
        }
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            sky: true,
            fog: true,
            hud: true,
            live_mirror: true,
            widescreen: Some(true),
            lens_flare: None,
            ambient_tint: None,
            tex_gain_map: None,
            tree_scale: None,
            uv_scale: None,
            env_variant: None,
            sky_mode: None,
            sky_span: None,
            sky_top_end: None,
            car_scale: None,
            ambient: None,
            panorama: None,
            sky_precompensate: None,
            texture_contrast: None,
            hud_gamma: None,
            hud_list_scale: None,
            mirror_fov: None,
            mirror_noflip: None,
            tickets_panel: None,
            road_gain: None,
            trees: None,
            trees_at: None,
            map_bg: None,
            map_bg_alpha: None,
            sky_2: None,
            sky_top: None,
            fog_tint: None,
            rock_gain: None,
            cloud_alpha: None,
            cloud_proc: None,
            markings: None,
            cull_distance: 20000.0,
            max_detail: true,
            sun_scale: None,
            hud_time_dx: None,
            road_uv: None,
            hud_alpha_test: None,
            dial_sheet: None,
            mirror_dist: None,
            hud_16x9: None,
            hud_43: None,
            letterbox: None,
            sky_band2: None,
            menu_text_bias: 3.5,
            menu_text_align: "center".into(),
            lod_near: 2000.0,
            lod_far: 4000.0,
            menu_language: "ENG".into(),
            hud_layout: "HUD1".into(),
            // TR.INI stores fog as a density, which is an exponential coefficient;
            // 0 keeps the track-derived value.
            fog_mode: crate::scene::FogMode::Exp,
            fog_density: 0.0,
            fog_start: 300.0,
            fog_end: 0.0,
            foliage_alpha_ref: 0.35,
            billboards: true,
            lighting: true,
            gpu_fog: true,
            gamma: 0.68,
            sky_curve: 1.0,
            car_tint: None,
            car_fill: None,
            car_tex_tint: None,
            geom_gain: 1.0,
            alpha_test: None,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("read {}: {e}", path.display()))?;
        let cfg = serde_yaml::from_str(&text)
            .map_err(|e| anyhow::anyhow!("parse {}: {e}", path.display()))?;
        Ok(cfg)
    }

    /// Look for `nfs4.yaml` next to the executable, then in the working
    /// directory.
    pub fn discover() -> Option<(PathBuf, Self)> {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("nfs4.yaml"));
            }
        }
        candidates.push(PathBuf::from("nfs4.yaml"));
        for path in candidates {
            if path.is_file() {
                match Self::load(&path) {
                    Ok(cfg) => return Some((path, cfg)),
                    Err(e) => log::warn!("{e}"),
                }
            }
        }
        None
    }
}

fn one() -> f32 {
    1.0
}

fn default_time_alpha() -> u8 {
    255
}
