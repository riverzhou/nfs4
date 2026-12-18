//! NFS4 (High Stakes) — Rust engine + Vulkan THRASH driver.
//!
//! Stage 0 of the rebuild: a native window (SDL3) with the Vulkan THRASH
//! driver rendering the engine's test scene. The same binary will grow the
//! track/car loader, menus and race simulation without changing the platform
//! or driver layers.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use clap::Parser;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;

use nfs4_engine::camera::Camera;
use nfs4_engine::config::Config;
use nfs4_engine::{Engine, Input};

use nfs4_vfs::GameData;

#[derive(Parser, Debug)]
#[command(
    name = "nfs4",
    version,
    about = "Need for Speed 4: High Stakes — Rust rebuild with a Vulkan THRASH driver"
)]
struct Args {
    /// Path to the original game installation (contains DATA/).
    #[arg(long, short = 'g')]
    game: Option<String>,
    /// Track to load (DIR name under DATA/TRACKS, e.g. AQUATICA).
    #[arg(long, short = 't')]
    track: Option<String>,
    /// Car to spawn on the start line (DIR name under DATA/CARS, e.g. B911).
    #[arg(long)]
    car: Option<String>,
    /// Do not spawn a car.
    #[arg(long, default_value_t = false)]
    no_car: bool,
    /// Window width (overrides YAML).
    #[arg(long)]
    width: Option<u32>,
    /// Window height (overrides YAML).
    #[arg(long)]
    height: Option<u32>,
    /// Start fullscreen.
    #[arg(long, default_value_t = false)]
    fullscreen: bool,
    /// Disable the crosshair/simple HUD.
    #[arg(long, default_value_t = false)]
    no_hud: bool,
    /// Exit after N presented frames (used by CI and smoke tests).
    #[arg(long)]
    frames: Option<u64>,
    /// Write the last presented frame to this PNG path.
    #[arg(long)]
    screenshot: Option<String>,
    /// Play a `ghost.gst` replay: the camera follows the recorded car without
    /// any driving input (e.g. E:/NFS4/SAVEDATA/ghost.gst).
    #[arg(long)]
    replay: Option<String>,
    /// Drive the car with W/S/A/D and a chase camera (P2 preview).
    #[arg(long, default_value_t = false)]
    drive: bool,
    /// Show the title/menu overlay (P4 preview).
    #[arg(long, default_value_t = false)]
    menu: bool,
    /// Debug: place the camera beside the spawned car.
    #[arg(long, default_value_t = false)]
    car_view: bool,
    /// Run the THRASH readback self-test (writerect -> readrect) and exit.
    #[arg(long, default_value_t = false)]
    selftest: bool,
    /// YAML configuration file (default: nfs4.yaml next to the executable/CWD).
    #[arg(long)]
    config: Option<String>,
    /// Write the engine's HUD-visible race numbers (lap/position/racers/time/
    /// speed) as JSON at exit. This is the engine-side oracle for
    /// `nfs4-tools --bin state_bridge`; numbers only, no game data.
    #[arg(long)]
    state_json: Option<String>,
}

/// Apply `NFS4_MENU_SIM` (e.g. "confirm,down,confirm") to the current menu.
fn simulate_menu(engine: &mut Engine) {
    let Ok(script) = std::env::var("NFS4_MENU_SIM") else {
        return;
    };
    for step in script.split(',').map(str::trim) {
        let key = match step.to_ascii_lowercase().as_str() {
            "up" => Some(nfs4_engine::MenuKey::Up),
            "down" => Some(nfs4_engine::MenuKey::Down),
            "left" => Some(nfs4_engine::MenuKey::Left),
            "right" => Some(nfs4_engine::MenuKey::Right),
            "confirm" => Some(nfs4_engine::MenuKey::Confirm),
            "cancel" => Some(nfs4_engine::MenuKey::Cancel),
            _ => None,
        };
        if let Some(k) = key {
            engine.menu_key(k);
        }
    }
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,nfs4_gfx=debug"),
    )
    .init();
    let args = Args::parse();
    let cfg = match &args.config {
        Some(path) => Config::load(std::path::Path::new(path))?,
        None => Config::discover()
            .map(|(path, cfg)| {
                log::info!("config: {}", path.display());
                cfg
            })
            .unwrap_or_default(),
    };
    let game = args.game.clone().or(cfg.game.clone());
    let track = args.track.clone().or(cfg.track.clone());
    let car = args
        .car
        .clone()
        .or(cfg.car.clone())
        .unwrap_or_else(|| "LDIA".into());
    let width = args.width.unwrap_or(cfg.window.width);
    let height = args.height.unwrap_or(cfg.window.height);
    let fullscreen = args.fullscreen || cfg.window.fullscreen;
    let hud = !args.no_hud && cfg.render.hud;
    let mut frame_limit = args.frames.or(cfg.debug.frames);
    if args.selftest {
        // Readback may lag a frame with triple buffering; give the self-test
        // enough frames to retry (see the retry loop below).
        frame_limit = Some(frame_limit.unwrap_or(14).max(14));
    }
    let screenshot = args.screenshot.clone().or(cfg.debug.screenshot.clone());
    let selftest = args.selftest || cfg.debug.selftest;

    let data = resolve_game_data(game.as_deref());
    match &data {
        Some(d) => {
            log::info!(
                "game data: {} (DATA present: {})",
                d.root().display(),
                d.exists("DATA")
            );
            if let Some(track) = &track {
                log::info!(
                    "track requested: {track} (files present: {})",
                    d.exists(&format!("DATA/TRACKS/{track}/TR0.QFS"))
                );
            }
        }
        None => log::warn!(
            "no NFS4 installation found; running with generated demo content. Use --game <path>."
        ),
    }

    let sdl = sdl3::init().map_err(|e| anyhow::anyhow!("SDL_Init: {e}"))?;
    let audio_engine = if cfg.audio.enabled {
        match nfs4_audio::device::AudioEngine::start(&sdl, cfg.audio.sample_rate) {
            Ok(engine) => {
                if cfg.audio.demo_tone {
                    let clip = nfs4_audio::device::sine_clip(220.0, 1.0, cfg.audio.sample_rate)?;
                    engine.add_clip("tone", Arc::new(clip));
                    engine.push(nfs4_audio::AudioEvent {
                        at_frame: 0,
                        command: nfs4_audio::AudioCommand::Play {
                            name: "tone".into(),
                            gain: 0.5,
                            pan: 0.0,
                            looping: true,
                        },
                    });
                }
                log::info!("audio engine ready ({} Hz)", engine.rate);

                Some(engine)
            }
            Err(err) => {
                log::warn!("audio disabled: {err}");
                None
            }
        }
    } else {
        None
    };
    let video = sdl
        .video()
        .map_err(|e| anyhow::anyhow!("SDL_VideoInit: {e}"))?;
    video
        .vulkan_load_library_default()
        .map_err(|e| anyhow::anyhow!("SDL_Vulkan_LoadLibrary: {e}"))?;

    // Automated runs create the window hidden from the start: creating it visible
    // flashes it on the desktop (and can steal focus) before `hide()` lands.
    let automated_window = args.frames.is_some() || args.screenshot.is_some();
    let mut builder = video.window("NFS4 Vulkan THRASH", width, height);
    builder.vulkan().resizable();
    if automated_window {
        builder.hidden();
    }
    let mut window = builder.build().context("create SDL3 Vulkan window")?;
    if fullscreen {
        window.set_fullscreen(true)?;
    }
    if automated_window {
        window.hide();
    }

    let (pw, ph) = window.size_in_pixels();
    let mut engine = Engine::new(&window, pw, ph)?;
    if let Some(audio) = &audio_engine {
        engine.attach_audio(audio.state.clone());
    }
    engine.set_audio_rate(cfg.audio.sample_rate);
    engine.show_hud = hud;
    // Applied again after SAVEDATA/config.dat is loaded (below), otherwise the
    // player's saved settings would override the YAML for captures.
    engine.set_environment(cfg.render.fog, cfg.render.sky);
    engine.set_hud_layout(cfg.render.hud_layout.clone());
    engine.set_menu_language(cfg.render.menu_language.clone());
    if let Some(a) = cfg.render.cloud_alpha {
        unsafe { std::env::set_var("NFS4_CLOUD_ALPHA", format!("{a}")) };
    }
    if cfg.render.cloud_proc == Some(true) {
        unsafe { std::env::set_var("NFS4_CLOUD_PROC", "1") };
    }
    if cfg.render.markings == Some(false) {
        unsafe { std::env::set_var("NFS4_NO_MARKINGS", "1") };
    }
    if let Some(g) = &cfg.render.road_gain {
        let text = match g {
            serde_yaml::Value::Number(n) => n.to_string(),
            serde_yaml::Value::String(s) => s.clone(),
            _ => String::new(),
        };
        if !text.is_empty() {
            unsafe { std::env::set_var("NFS4_TEX_GAIN", text) };
        }
    }
    if let Some(g) = &cfg.render.rock_gain {
        let text = match g {
            serde_yaml::Value::Number(n) => n.to_string(),
            serde_yaml::Value::String(s) => s.clone(),
            _ => String::new(),
        };
        if !text.is_empty() {
            unsafe {
                std::env::set_var("NFS4_TEX_GAIN", text);
                std::env::set_var("NFS4_TEX_GAIN_PREFIXES", "CA");
            }
        }
    }
    if let Some(t) = &cfg.render.fog_tint {
        unsafe { std::env::set_var("NFS4_FOG_TINT", t) };
    }
    if let Some(v) = cfg.render.sky_top.clone() {
        unsafe { std::env::set_var("NFS4_SKY_TOP", format!("FF{v}")) };
    }
    if let Some(v) = cfg.render.sky_2.clone() {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("FF{v}")) };
    }
    if let Some(a) = cfg.render.map_bg_alpha {
        unsafe { std::env::set_var("NFS4_MAP_ALPHA", format!("{a}")) };
    }
    if let Some(bg) = &cfg.render.map_bg {
        unsafe { std::env::set_var("NFS4_MAP_BG", bg) };
    }
    if let Some(spec) = &cfg.render.trees_at {
        unsafe { std::env::set_var("NFS4_TREES_AT", spec) };
    }
    if let Some(step) = cfg.render.trees {
        unsafe { std::env::set_var("NFS4_TREES", format!("{step}")) };
    }
    if cfg.render.tickets_panel == Some(true) {
        unsafe { std::env::set_var("NFS4_TICKETS_PANEL", "1") };
    }
    if cfg.render.mirror_noflip == Some(true) {
        unsafe { std::env::set_var("NFS4_MIRROR_NOFLIP", "1") };
    }
    if let Some(f) = cfg.render.mirror_fov {
        unsafe { std::env::set_var("NFS4_MIRROR_FOV", format!("{f}")) };
    }
    if let Some(k) = cfg.render.hud_list_scale {
        unsafe { std::env::set_var("NFS4_LIST_TS", format!("{k}")) };
    }
    if let Some(g) = cfg.render.hud_gamma {
        unsafe { std::env::set_var("NFS4_HUD_GAMMA", format!("{g}")) };
    }
    if let Some(k) = cfg.render.texture_contrast {
        unsafe { std::env::set_var("NFS4_TEX_CONTRAST", format!("{k}")) };
    }
    if let Some(sh) = cfg.render.dial_sheet.as_ref() {
        unsafe { std::env::set_var("NFS4_DIAL_SHEET", sh) };
    }
    if let Some(d) = cfg.render.mirror_dist {
        unsafe { std::env::set_var("NFS4_MIRROR_DIST", format!("{d}")) };
    }
    if let Some(t) = cfg.render.hud_alpha_test {
        unsafe { std::env::set_var("NFS4_HUD_ALPHA_TEST", format!("{t}")) };
    }
    if cfg.render.sky_precompensate == Some(true) {
        unsafe { std::env::set_var("NFS4_SKY_PRECOMP", "1") };
    }
    if let Some(v) = cfg.render.panorama.as_ref() {
        unsafe { std::env::set_var("NFS4_PANORAMA", v) };
    }
    if let Some(v) = cfg.render.ambient {
        unsafe { std::env::set_var("NFS4_AMBIENT", format!("{v}")) };
    }
    if let Some(v) = cfg.render.car_scale {
        unsafe { std::env::set_var("NFS4_CAR_SCALE", format!("{v}")) };
    }
    if let Some(v) = cfg.render.sky_top_end {
        unsafe { std::env::set_var("NFS4_SKY_TOP_END", v.to_string()) };
    }
    if let Some(v) = cfg.render.sky_span {
        unsafe { std::env::set_var("NFS4_SKY_SPAN", format!("{v}")) };
    }
    if let Some(m) = &cfg.render.sky_mode {
        unsafe { std::env::set_var("NFS4_SKY_MODE", m) };
    }
    if let Some(v) = &cfg.render.env_variant {
        unsafe { std::env::set_var("NFS4_ENV_VARIANT", v) };
    }
    engine.set_cull_distance(cfg.render.cull_distance);
    engine.set_lod_distances(cfg.render.lod_near, cfg.render.lod_far);
    engine.set_menu_text_bias(cfg.render.menu_text_bias);
    engine.set_tunnel_reverb(cfg.audio.tunnel_reverb);
    engine.set_police_enabled(cfg.race.police);
    engine.set_live_mirror(cfg.render.live_mirror && !selftest);
    if let Some(wide) = cfg.render.widescreen {
        engine.set_widescreen(wide);
    }
    if let Some(lf) = cfg.render.lens_flare {
        engine.set_lens_flare(lf);
    }
    if let Some(t) = cfg.render.ambient_tint {
        unsafe { std::env::set_var("NFS4_AMB_TINT", format!("{t}")) };
    }
    // Drive mode is the sensible default for an interactive launch; automated runs
    // (screenshot/frames) and fixed cameras must stay static so the reference
    // camera positions keep matching.
    let automated_run = args.frames.is_some() || args.screenshot.is_some();
    let interactive_run = (!automated_run || std::env::var("NFS4_FORCE_INTERACTIVE").is_ok())
        && cfg.debug.static_cam.is_none();
    let want_drive = args.drive || interactive_run;
    log::info!(
        "drive mode: {} (automated={automated_run} static_cam={})",
        want_drive,
        cfg.debug.static_cam.is_some()
    );
    if cfg.debug.static_cam.is_some() || cfg.debug.skip_countdown {
        engine.skip_countdown();
    }
    if let Some(secs) = cfg.debug.countdown_s {
        engine.set_countdown_remaining(secs);
    }
    if let Some(cam) = cfg.debug.static_cam {
        engine.set_camera_pose(
            glam::Vec3::new(cam[0], cam[1], cam[2]),
            cam[3],
            cam[4],
            cam[5],
        );
    }
    if let Ok(Ok(d)) = std::env::var("NFS4_CAR_SIDE").map(|v| v.parse::<f32>()) {
        engine.car_side_view(d);
    }
    // Applied after static_cam so a scan can override a configured pose.
    if let Ok(Ok(arc)) = std::env::var("NFS4_CAM_ARC").map(|v| v.parse::<f32>()) {
        engine.camera_to_arc(arc);
    }
    engine.set_selftest_mode(selftest);
    engine.set_hide_car(cfg.debug.hide_car);
    engine.set_hide_opponents(cfg.debug.hide_opponents);
    let player_name = if cfg.debug.player_name.is_empty() {
        "RIVER".to_string()
    } else {
        cfg.debug.player_name.clone()
    };
    engine.set_player_name(&player_name);
    if cfg.debug.flip_car {
        engine.flip_car_heading();
    }
    engine.set_best_lap(cfg.debug.best_lap_s);
    engine.set_time_alpha(cfg.debug.time_alpha);
    engine.set_race_time(cfg.debug.race_time_s);
    engine.set_clock_frozen(cfg.debug.static_cam.is_some());
    if let Some(k) = cfg.render.sun_scale {
        engine.set_sun_scale(k);
    }
    if let Some(spec) = cfg.render.tex_gain_map.clone() {
        engine.set_tex_gain_map(Some(spec));
    }
    if let Some(k) = cfg.render.uv_scale {
        unsafe { std::env::set_var("NFS4_UV_SCALE", format!("{k}")) };
    }
    if let Some(k) = cfg.render.tree_scale {
        unsafe { std::env::set_var("NFS4_TREE_SCALE", format!("{k}")) };
    }
    if let Some(dx) = cfg.render.hud_time_dx {
        engine.set_hud_time_dx(dx);
    }
    if let Some(c) = cfg.render.sky_band2 {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("0x{c:08X}")) };
    }
    if let Some((top, bottom)) = cfg.render.letterbox {
        unsafe { std::env::set_var("NFS4_LETTERBOX", format!("{top},{bottom}")) };
    }
    if cfg.render.hud_43 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_43", "1") };
    }
    if cfg.render.hud_16x9 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_16X9", "1") };
    }
    if let Some((u, v)) = cfg.render.road_uv {
        // The track mesh bakes its UVs at load time, so hand the scales over
        // through the environment before the track is built.
        unsafe {
            std::env::set_var("NFS4_ROAD_U", u.to_string());
            std::env::set_var("NFS4_ROAD_V", v.to_string());
        }
    }
    engine.set_camera_mode(match cfg.debug.camera.as_str() {
        "bumper" => 1,
        "low" => 2,
        "heli" => 3,
        "far" => 4,
        _ => 0,
    });
    log::info!("camera preset: {:?}", cfg.debug.camera);
    engine.set_rival_spacing(if cfg.debug.rival_spacing > 0.0 {
        cfg.debug.rival_spacing
    } else {
        30.0
    });
    if !cfg.debug.rival_arcs.is_empty() {
        engine.set_rival_arcs(cfg.debug.rival_arcs.clone());
    }
    engine.set_menu_text_align(&cfg.render.menu_text_align);
    engine.set_max_detail(cfg.render.max_detail);
    engine.set_fog(cfg.render.fog_mode, cfg.render.fog_density);
    engine.set_fog_range(cfg.render.fog_start, cfg.render.fog_end);
    engine.set_gpu_fog(cfg.render.gpu_fog);
    engine.set_lighting(cfg.render.lighting);
    engine.set_billboards(cfg.render.billboards);
    engine.set_foliage_alpha_ref(cfg.render.foliage_alpha_ref);
    engine.set_geom_gain(cfg.render.geom_gain);
    engine.set_shading(
        cfg.render.gamma,
        cfg.render.alpha_test.map(|a| (a.func, a.reference)),
    );
    engine.demo_speed_kmh = cfg.debug.demo_speed_kmh;
    if cfg.debug.demo_speed_kmh > 0.0 {
        unsafe { std::env::set_var("NFS4_DEMO_SPEED", cfg.debug.demo_speed_kmh.to_string()) };
    }
    if cfg.debug.demo_rpm > 0.0 {
        unsafe { std::env::set_var("NFS4_DEMO_RPM", cfg.debug.demo_rpm.to_string()) };
    }
    if !cfg.debug.demo_gear.is_empty() {
        unsafe { std::env::set_var("NFS4_DEMO_GEAR", &cfg.debug.demo_gear) };
    }
    engine.autodrive = cfg.debug.autodrive;
    engine.start_s = cfg.debug.start_s;
    unsafe { std::env::set_var("NFS4_SKY_CURVE", format!("{}", cfg.render.sky_curve)) };
    if let Some(rows) = &cfg.debug.list_rows {
        unsafe { std::env::set_var("NFS4_LIST_ROWS", rows.join(";")) };
    }
    engine.set_car_dist(cfg.debug.car_dist);
    engine.set_car_dy(cfg.debug.car_dy);
    if let Some(t) = &cfg.render.car_tint {
        unsafe { std::env::set_var("NFS4_CAR_TINT", t) };
    }
    if let Some(f) = cfg.render.car_fill {
        unsafe { std::env::set_var("NFS4_CAR_FILL", f.to_string()) };
    }
    if let Some(t) = &cfg.render.car_tex_tint {
        unsafe { std::env::set_var("NFS4_CAR_TEX_TINT", t) };
    }
    engine.steer_bias = cfg.debug.steer_bias;
    engine.lateral_offset = cfg.debug.lateral_offset;
    engine.camera = Camera::default();

    if cfg.audio.enabled {
        if let (Some(data), Some(music)) = (&data, cfg.audio.music.as_ref()) {
            if let Err(e) = engine.start_music(data, music) {
                log::warn!("music {music} not started: {e:#}");
            }
        }
    }

    let save_dir = cfg
        .save_dir
        .clone()
        .unwrap_or_else(|| "cache/savedata".to_string());
    let saved_config = std::path::Path::new(&save_dir).join("config.dat");
    let config_bytes = std::fs::read(&saved_config).ok().or_else(|| {
        data.as_ref()
            .and_then(|d| d.read("SAVEDATA/config.dat").ok())
    });
    match config_bytes {
        Some(bytes) => {
            if let Err(e) = engine.set_config_dat(&bytes) {
                log::warn!("config.dat parse failed: {e:#}");
            }
        }
        None => log::info!("config.dat not loaded"),
    }
    // The saved settings carry their own fog/HUD/widescreen flags; YAML wins for
    // captures so a reference config is reproducible regardless of the player's save.
    engine.set_environment(cfg.render.fog, cfg.render.sky);
    if let Some(wide) = cfg.render.widescreen {
        engine.set_widescreen(wide);
    }
    if let Some(lf) = cfg.render.lens_flare {
        engine.set_lens_flare(lf);
    }

    if std::env::var("NFS4_PAUSE_TEST").is_ok() {
        if let Some(data) = &data {
            let _ = engine.load_menu_background_for(data, &cfg.render.menu_language, "PAUSE");
            if let Err(e) = engine.load_menu_page(data, "DATA/MENUS/PAUSE.MNU") {
                log::warn!("pause menu failed: {e:#}");
            }
            simulate_menu(&mut engine);
        }
    }

    if args.menu {
        if let Some(data) = &data {
            let page = std::env::var("NFS4_MENU_PAGE").unwrap_or_else(|_| "ADVGRPH".into());
            let path = format!("DATA/MENUS/{page}.MNU");
            if let Err(e) = engine.load_menu_background_for(data, &cfg.render.menu_language, &page)
            {
                log::warn!("menu background failed: {e:#}");
            }
            match engine.load_menu_page(data, &path) {
                Ok(()) => {
                    if std::env::var("NFS4_MENU_CONFIRM").is_ok() {
                        engine.menu_key(nfs4_engine::MenuKey::Confirm);
                    }
                    simulate_menu(&mut engine);
                }
                Err(e) => log::warn!("menu page failed: {e:#}"),
            }
        }
        engine.set_menu(vec![
            "HIGH STAKES".to_string(),
            "PRESS ENTER TO RACE".to_string(),
            format!("{} / {}", track.clone().unwrap_or_default(), car),
        ]);
    }

    if let (Some(data), Some(track)) = (&data, &track) {
        match engine.load_track(data, track) {
            Ok(()) => {
                log::info!("loaded track {track}");
                if !args.no_car || cfg.debug.hide_car {
                    match engine.spawn_car_at_start(data, &car) {
                        Ok(()) => {
                            log::info!("spawned car {car}");
                            if args.car_view {
                                engine.view_car_side();
                            }
                            if want_drive {
                                engine.set_drive_mode(true);
                            }
                        }
                        Err(e) => log::warn!("car {car} not spawned: {e:#}"),
                    }
                }
            }
            Err(e) => log::error!("track {track} failed to load: {e:#}"),
        }
    }

    if let Some(replay) = args.replay.as_deref() {
        match std::fs::read(replay) {
            Ok(data) => match engine.load_ghost(&data) {
                Ok(()) => log::info!("replay: {replay}"),
                Err(e) => log::warn!("replay load failed: {e:#}"),
            },
            Err(e) => log::warn!("replay read failed: {e:#}"),
        }
    }

    // Static reference shots: apply the pose *after* spawning (spawn sets a
    // chase camera) and start the race immediately.
    if cfg.debug.flip_car {
        engine.flip_car_heading();
    }
    engine.set_best_lap(cfg.debug.best_lap_s);
    engine.set_race_time(cfg.debug.race_time_s);
    if let Some(k) = cfg.render.sun_scale {
        engine.set_sun_scale(k);
    }
    if let Some(spec) = cfg.render.tex_gain_map.clone() {
        engine.set_tex_gain_map(Some(spec));
    }
    if let Some(dx) = cfg.render.hud_time_dx {
        engine.set_hud_time_dx(dx);
    }
    if let Some(c) = cfg.render.sky_band2 {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("0x{c:08X}")) };
    }
    if let Some((top, bottom)) = cfg.render.letterbox {
        unsafe { std::env::set_var("NFS4_LETTERBOX", format!("{top},{bottom}")) };
    }
    if cfg.render.hud_43 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_43", "1") };
    }
    if cfg.render.hud_16x9 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_16X9", "1") };
    }
    if let Some((u, v)) = cfg.render.road_uv {
        // The track mesh bakes its UVs at load time, so hand the scales over
        // through the environment before the track is built.
        unsafe {
            std::env::set_var("NFS4_ROAD_U", u.to_string());
            std::env::set_var("NFS4_ROAD_V", v.to_string());
        }
    }
    engine.set_camera_mode(match cfg.debug.camera.as_str() {
        "bumper" => 1,
        "low" => 2,
        "heli" => 3,
        "far" => 4,
        _ => 0,
    });
    if let Some(cam) = cfg.debug.static_cam {
        engine.skip_countdown();
        engine.set_camera_pose(
            glam::Vec3::new(cam[0], cam[1], cam[2]),
            cam[3],
            cam[4],
            cam[5],
        );
    }

    if std::env::var("NFS4_FINISH_TEST").is_ok() {
        engine.race.laps = 1;
        engine.race.finished = true;
    }

    if selftest {
        engine.thrash.enable_readback(true);
        // Exercise the THRASH state register + stage masking.
        engine
            .thrash
            .set_state(nfs4_gfx::thrash::state::GUARD_BAND, 0x1234);
        engine
            .thrash
            .set_state((3 << 16) | nfs4_gfx::thrash::state::CULL, 1);
        let states_ok = engine.thrash.get_state(nfs4_gfx::thrash::state::GUARD_BAND) == 0x1234
            && engine.thrash.get_state(nfs4_gfx::thrash::state::CULL) == 1;
        if !states_ok {
            anyhow::bail!("selftest: THRASH state register mismatch");
        }
        log::info!("selftest: readback enabled, state register OK");
    }

    let mouse = sdl.mouse();
    // Only capture the cursor for interactive play; automated frame-limited or
    // screenshot runs must leave the desktop usable.
    let automated = args.frames.is_some() || args.screenshot.is_some();
    if args.drive && !automated {
        mouse.set_relative_mouse_mode(&window, true);
    }

    let mut pump = sdl
        .event_pump()
        .map_err(|e| anyhow::anyhow!("SDL event pump: {e}"))?;
    let mut keys: HashSet<Keycode> = HashSet::new();
    let mut input = Input::default();
    let mut last = Instant::now();
    let mut pacer = nfs4_engine::timing::FramePacer::new(cfg.sync.mode, cfg.sync.fixed_hz);
    let mut frames = 0u64;
    let av_start = Instant::now();
    let mut av_max_drift_ms = 0.0f32;
    let mut av_base: Option<(f32, f32)> = None;
    let mut log_timer = Instant::now();

    let mut audio_wall = 0.0f64;
    let mut audio_base: Option<(f64, u64)> = None;
    'run: loop {
        for event in pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'run,
                Event::KeyDown {
                    keycode: Some(key),
                    repeat,
                    ..
                } => {
                    if key == Keycode::Escape {
                        if engine.menu_active() {
                            engine.menu_key(nfs4_engine::MenuKey::Cancel);
                        } else if let Some(data) = &data {
                            let _ = engine.load_menu_background_for(
                                data,
                                &cfg.render.menu_language,
                                "PAUSE",
                            );
                            if let Err(e) = engine.load_menu_page(data, "DATA/MENUS/PAUSE.MNU") {
                                log::warn!("pause menu failed: {e:#}");
                            }
                        } else {
                            break 'run;
                        }
                    }
                    if engine.menu_active() && !repeat {
                        let menu_key = match key {
                            Keycode::Up => Some(nfs4_engine::MenuKey::Up),
                            Keycode::Down => Some(nfs4_engine::MenuKey::Down),
                            Keycode::Left => Some(nfs4_engine::MenuKey::Left),
                            Keycode::Right => Some(nfs4_engine::MenuKey::Right),
                            Keycode::Return => Some(nfs4_engine::MenuKey::Confirm),
                            _ => None,
                        };
                        if let Some(k) = menu_key {
                            engine.menu_key(k);
                        }
                    }
                    let _ = repeat;
                    if key == Keycode::F11 && !repeat {
                        let fullscreen =
                            window.fullscreen_state() == sdl3::video::FullscreenType::Off;
                        window.set_fullscreen(fullscreen)?;
                    }
                    if !repeat {
                        keys.insert(key);
                    }
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    keys.remove(&key);
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    input.yaw += xrel * 0.0025;
                    input.pitch -= yrel * 0.0025;
                }
                _ => {}
            }
        }

        let now = Instant::now();
        let raw_dt = (now - last).as_secs_f32();
        let dt = pacer.next_dt(raw_dt);
        last = now;

        input.forward = axis(&keys, Keycode::W, Keycode::S);
        input.strafe = axis(&keys, Keycode::D, Keycode::A);
        input.up = axis(&keys, Keycode::Space, Keycode::LShift);
        input.boost = keys.contains(&Keycode::LShift) || keys.contains(&Keycode::RShift);
        engine.update(dt, &input);
        audio_wall += dt as f64;
        if let Some(frames) = engine.audio_frame_clock() {
            let base = *audio_base.get_or_insert((audio_wall, frames));
            if engine.frames_presented % 120 == 0 && engine.frames_presented > 0 {
                let rate = cfg.audio.sample_rate as f64;
                let drift_ms =
                    ((audio_wall - base.0) * rate - (frames - base.1) as f64) / rate * 1000.0;
                log::info!(
                    "audio drift: {drift_ms:.1} ms (frame {})",
                    engine.frames_presented
                );
            }
        }
        if engine.quit_requested() {
            log::info!("quit requested from menu");
            break 'run;
        }
        input.yaw = 0.0;
        input.pitch = 0.0;

        if let Some(limit) = frame_limit {
            if engine.frames_presented >= limit {
                log::info!("frame limit ({limit}) reached");
                break 'run;
            }
        }

        if selftest && engine.frames_presented < 8 {
            let mut pixels = vec![0u8; 32 * 32 * 4];
            for px in pixels.as_chunks_mut::<4>().0 {
                px.copy_from_slice(&[255, 0, 255, 255]);
            }
            engine.queue_write_rect(100.0, 100.0, 32, 32, pixels);
        }

        if selftest && engine.frames_presented < 8 {
            let mut lock = engine.thrash.lock_window();
            for px in lock.pixels.as_chunks_mut::<4>().0 {
                px.copy_from_slice(&[0, 0, 0, 0]);
            }
            let offset = 5 * lock.stride + 5 * 4;
            lock.pixels[offset..offset + 4].copy_from_slice(&[0, 255, 0, 255]);
            // Lock buffers may be window-sized (letterboxed) or logical-sized;
            // write the marker at the logical origin too so both layouts pass.
            let (ox, oy) = engine.logical_offset();
            let w = lock.pixels.len() / 4 / lock.stride;
            if (ox as usize) + 5 < w && (oy as usize) + 5 < lock.pixels.len() / lock.stride {
                let off = ((oy as usize) + 5) * lock.stride + ((ox as usize) + 5) * 4;
                if off + 4 <= lock.pixels.len() {
                    lock.pixels[off..off + 4].copy_from_slice(&[0, 255, 0, 255]);
                }
            }
            engine.unlock_window_top(lock);
        }

        let (pw, ph) = window.size_in_pixels();
        engine.thrash.request_resize(pw, ph);
        if let Some(path) = &screenshot {
            let due = match frame_limit {
                Some(limit) => engine.frames_presented + 1 >= limit,
                None => engine.frames_presented == 30,
            };
            if due {
                engine.request_capture(path);
            }
        }
        engine.render()?;
        if let Some(audio) = &audio_engine {
            let audio_s = audio.frame_clock() as f32 / audio.rate as f32;
            let video_s = av_start.elapsed().as_secs_f32();
            // Compare deltas from the first sample so device warm-up latency
            // (audio started before the loop) is not counted as drift.
            let base = *av_base.get_or_insert((video_s, audio_s));
            let drift_ms = (((video_s - base.0) - (audio_s - base.1)).abs()) * 1000.0;
            av_max_drift_ms = av_max_drift_ms.max(drift_ms);
        }

        if selftest && engine.frames_presented >= 6 {
            let (ox, oy) = engine.logical_offset();
            let magenta = engine
                .thrash
                .read_rect(ox + 110, oy + 110, 1, 1)
                .map(|p| p[0] & 0x00FF_FFFF == 0x00FF_00FF)
                .unwrap_or(false);
            // The lockwindow buffer may be logical- or window-sized, so accept the
            // marker at either origin.
            let green = [(ox + 5, oy + 5), (5, 5)].iter().any(|&(x, y)| {
                engine
                    .thrash
                    .read_rect(x, y, 1, 1)
                    .map(|p| p[0] & 0x00FF_FFFF == 0x0000_FF00)
                    .unwrap_or(false)
            });
            let magenta_px = engine
                .thrash
                .read_rect(ox + 110, oy + 110, 1, 1)
                .unwrap_or_default();
            let green_px = engine
                .thrash
                .read_rect(ox + 5, oy + 5, 1, 1)
                .unwrap_or_default();
            log::info!(
                "selftest pixels: magenta {:08X} green {:08X}",
                magenta_px.first().copied().unwrap_or(0),
                green_px.first().copied().unwrap_or(0)
            );
            let ok = magenta && green;
            if ok {
                log::info!("selftest PASS: writerect/readrect + lockwindow/unlockwindow roundtrip");
                break 'run;
            }
            // Triple-buffered readback can hand back an image one frame behind,
            // so retry until frame 12 before declaring failure.
            if engine.frames_presented >= 12 {
                log::error!("selftest FAIL: readrect did not see the written rect");
                return Err(anyhow::anyhow!("selftest failed"));
            }
            log::debug!("selftest: retry on frame {}", engine.frames_presented);
        }

        frames += 1;
        if log_timer.elapsed().as_secs_f32() >= 2.0 {
            log::debug!("{} frames presented", frames);
            frames = 0;
            log_timer = Instant::now();
        }
    }

    if let Some(audio) = &audio_engine {
        log::info!(
            "audio: {} frames mixed, latency {:.1} ms, max A/V drift {:.1} ms",
            audio.frame_clock(),
            audio.latency_ms(),
            av_max_drift_ms
        );
        if av_max_drift_ms > cfg.sync.max_drift_ms {
            log::warn!(
                "A/V drift {:.1} ms exceeds sync.max_drift_ms ({:.1})",
                av_max_drift_ms,
                cfg.sync.max_drift_ms
            );
        }
    }
    if let Some(path) = &args.state_json {
        let view = engine.hud_race_view();
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
        }
        let mut text = serde_json::to_string_pretty(&view)?;
        text.push('\n');
        std::fs::write(path, text).with_context(|| format!("writing engine state to {path}"))?;
        log::info!(
            "engine state: lap {}/{} position {}/{} time {:.2}s countdown {:.2}s speed {:.1} km/h -> {}",
            view.lap,
            view.laps,
            view.position,
            view.racers,
            view.time_s,
            view.countdown_s,
            view.speed_kmh,
            path
        );
    }
    if let Some(bytes) = engine.config_dat_bytes() {
        if std::fs::create_dir_all(&save_dir).is_ok() {
            let path = std::path::Path::new(&save_dir).join("config.dat");
            match std::fs::write(&path, &bytes) {
                Ok(()) => log::info!("config.dat saved to {}", path.display()),
                Err(e) => log::warn!("config.dat save failed: {e}"),
            }
        }
    }
    log::info!("shutting down");
    Ok(())
}

fn axis(keys: &HashSet<Keycode>, positive: Keycode, negative: Keycode) -> f32 {
    let mut v = 0.0;
    if keys.contains(&positive) {
        v += 1.0;
    }
    if keys.contains(&negative) {
        v -= 1.0;
    }
    v
}

fn resolve_game_data(explicit: Option<&str>) -> Option<GameData> {
    if let Some(path) = explicit {
        return Some(GameData::new(path));
    }
    for candidate in ["E:\\NFS4", "C:\\NFS4", "D:\\NFS4", ".", ".."] {
        if let Some(d) = GameData::auto_detect(candidate) {
            return Some(d);
        }
    }
    None
}
