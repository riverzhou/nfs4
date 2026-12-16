//! GPU THRASH backend for the retail driver.
//!
//! The retail driver is a Vulkan renderer (see `docs/VULKANA_SOURCE_REPORT.md`).
//! This module routes the THRASH API to the ash-based GPU renderer in
//! `nfs4-gfx` instead of the old CPU shadow rasterizer.  The swapchain is the
//! game's window client area; the engine canvas (video mode) is mapped into it
//! with a centered aspect-fit viewport, so 4:3 menus are pillarboxed and 16:9
//! race modes fill the window.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use nfs4_gfx::{Rvx, Texture, ThrashDriver};

#[derive(Clone, Copy)]
struct TexInfo {
    tex: Texture,
    width: u32,
    height: u32,
    format: u32,
}

struct Gpu {
    /// Draws issued in the current frame (used to paint the load card once).
    frame_draws: u32,
    /// Leaked on purpose: destroying the Vulkan device from a thread-local
    /// destructor during process exit races the game's own shutdown and
    /// segfaults.  The OS reclaims everything when the process dies.
    driver: std::mem::ManuallyDrop<ThrashDriver>,
    hwnd: isize,
    mode_w: u32,
    mode_h: u32,
    sx: f32,
    sy: f32,
    frame_active: bool,
    material: u32,
    textures: HashMap<u32, TexInfo>,
    next_handle: u32,
    current_handle: u32,
    tex_log: u32,
    movie_tex: Option<nfs4_gfx::TextureId>,
    movie_size: (u32, u32),
}

use std::sync::{Mutex, OnceLock};

/// The game issues THRASH calls from more than one thread (the loader and the
/// front-end message pump); a thread-local renderer would create a second
/// Vulkan swapchain on the same window and the last presenter would win.  One
/// global, mutex-guarded renderer keeps a single swapchain.
struct GpuCell(Mutex<RefCell<Option<Gpu>>>);

// SAFETY: every access goes through the mutex, so the renderer is only ever
// touched by one thread at a time even though its handles are raw pointers.
unsafe impl Send for GpuCell {}
unsafe impl Sync for GpuCell {}

static GPU_SLOT: OnceLock<GpuCell> = OnceLock::new();

struct GpuHandle;

impl GpuHandle {
    fn with<R>(&self, f: impl FnOnce(&RefCell<Option<Gpu>>) -> R) -> R {
        let cell = GPU_SLOT.get_or_init(|| GpuCell(Mutex::new(RefCell::new(None))));
        let guard = cell.0.lock().unwrap_or_else(|e| e.into_inner());
        f(&guard)
    }
}

static GPU: GpuHandle = GpuHandle;

thread_local! {
    static MODE: Cell<(u32, u32)> = const { Cell::new((640, 480)) };
    static GPU_FAILED: Cell<bool> = const { Cell::new(false) };
}

pub fn menu_mode() -> bool {
    MODE.with(|m| {
        let (w, h) = m.get();
        w <= 1024 && h <= 768
    })
}

/// Retail gates every mouse remap behind the race-widescreen flag
/// (`byte_11095B26` / `dword_110CF2F4`, set by THRASH_setvideomode).  Until the
/// race coordinate port lands this is false, so the front end — and every menu
/// — runs the pure pass-through path exactly like retail.
pub fn race_mouse_mapping() -> bool {
    static RACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *RACE.get_or_init(|| false)
}

pub fn mode_size() -> (u32, u32) {
    MODE.with(|m| m.get())
}

pub fn set_mode(width: u32, height: u32) {
    MODE.with(|m| m.set((width, height)));
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.update_layout();
        }
    });
}

pub fn is_active() -> bool {
    GPU.with(|g| g.borrow().is_some())
}

fn fit(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (u32, u32, u32, u32) {
    let sa = src_w as f32 / src_h as f32;
    let da = dst_w as f32 / dst_h as f32;
    if sa > da {
        let dw = dst_w;
        let dh = (dst_w as f32 / sa).round().max(1.0) as u32;
        (0, (dst_h.saturating_sub(dh)) / 2, dw, dh)
    } else {
        let dh = dst_h;
        let dw = (dst_h as f32 * sa).round().max(1.0) as u32;
        ((dst_w.saturating_sub(dw)) / 2, 0, dw, dh)
    }
}

fn fit_rect(sw: u32, sh: u32, mode_w: u32, mode_h: u32) -> (u32, u32, u32, u32) {
    let (x, y, w, h) = fit(mode_w.max(1), mode_h.max(1), sw.max(1), sh.max(1));
    (x, y, w, h)
}

/// `[Display] FrontEndStretch`: retail stretches the front end (its 640x480
/// canvas) to the whole screen instead of keeping the 4:3 pillarbox.
static FRONTEND_STRETCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Retail `[Display] Widescreen`: when on, the HUD/2D layer is fitted into a 4:3
/// area so the widescreen view expands the world instead of stretching the UI.
static HUD_FIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Mirror the game's stage markers into the graphics layer.
pub fn sync_stage_hint() {
    let stage = if !crate::patches::stage_markers_active() {
        None
    } else {
        Some(crate::patches::stage_is_ui())
    };
    nfs4_gfx::set_ui_stage_hint(stage);
}

/// Retail HUD reflow: patch the game's 1/640 layout constant on wide targets.
static HUD_REFLOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_hud_reflow_enabled(enabled: bool) {
    HUD_REFLOW.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub fn update_hud_reflow(width: u32, height: u32) {
    if !HUD_REFLOW.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let (w, h) = (width.max(1) as f64, height.max(1) as f64);
    let ratio = if w * 3.0 > h * 4.0 {
        (h * 4.0) / (w * 3.0)
    } else {
        1.0
    };
    crate::patches::set_hud_reflow(ratio as f32);
}

pub fn set_hud_fit(enabled: bool) {
    HUD_FIT.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_frontend_stretch(enabled: bool) {
    FRONTEND_STRETCH.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

fn layout(driver: &ThrashDriver, mode_w: u32, mode_h: u32) -> (u32, u32, u32, u32, f32, f32) {
    let (dw, dh) = driver.extent();
    let stretch = FRONTEND_STRETCH.load(std::sync::atomic::Ordering::Relaxed)
        && mode_w <= 800
        && mode_h <= 600;
    let (x, y, w, h) = if stretch {
        (0, 0, dw.max(1), dh.max(1))
    } else {
        fit(mode_w.max(1), mode_h.max(1), dw.max(1), dh.max(1))
    };
    (
        x,
        y,
        w,
        h,
        w as f32 / mode_w.max(1) as f32,
        h as f32 / mode_h.max(1) as f32,
    )
}

fn ensure() -> bool {
    if GPU.with(|g| g.borrow().is_some()) {
        return true;
    }
    if GPU_FAILED.with(|f| f.get()) {
        return false;
    }
    let Some(hwnd) = crate::win32::game_hwnd() else {
        return false;
    };
    let Some((cw, ch)) = crate::win32::client_size() else {
        return false;
    };
    let (mode_w, mode_h) = MODE.with(|m| m.get());
    match ThrashDriver::new_win32(hwnd, cw, ch) {
        Ok(driver) => {
            let (x, y, w, h, sx, sy) = layout(&driver, mode_w, mode_h);
            let mut gpu = Gpu {
                frame_draws: 0,
                driver: std::mem::ManuallyDrop::new(driver),
                hwnd,
                mode_w,
                mode_h,
                sx,
                sy,
                frame_active: false,
                material: 0,
                textures: HashMap::new(),
                next_handle: 4096,
                current_handle: 0,
                tex_log: 0,
                movie_tex: None,
                movie_size: (0, 0),
            };
            gpu.driver.set_logical_rect(x, y, w, h);
            gpu.driver
                .set_hud_fit(HUD_FIT.load(std::sync::atomic::Ordering::Relaxed));
            gpu.driver.set_clear_color(0);
            crate::win32::enable_alt_tab(hwnd);
            // Retail front end is a pure pass-through for input; see
            // docs/VULKANA_SOURCE_REPORT.md §5.2.  Hooks stay behind an opt-in
            // env var so the retail path is the default.
            crate::win32::install_input_hooks();
            crate::log_line(format!(
                "gpu: Vulkan renderer ready hwnd={hwnd:#x} surface={cw}x{ch} mode={mode_w}x{mode_h} viewport={x},{y} {w}x{h}"
            ));
            GPU.with(|g| *g.borrow_mut() = Some(gpu));
            true
        }
        Err(e) => {
            GPU_FAILED.with(|f| f.set(true));
            crate::log_line(format!("gpu: renderer creation failed: {e:#}"));
            false
        }
    }
}

impl Gpu {
    fn update_layout(&mut self) {
        let (mode_w, mode_h) = MODE.with(|m| m.get());
        self.mode_w = mode_w;
        self.mode_h = mode_h;
        let (x, y, w, h, sx, sy) = layout(&self.driver, mode_w, mode_h);
        self.sx = sx;
        self.sy = sy;
        self.driver.set_logical_rect(x, y, w, h);
        let (sw, sh) = self.driver.extent();
        crate::log_line(format!(
            "gpu: layout mode={mode_w}x{mode_h} surface={sw}x{sh} viewport={x},{y} {w}x{h} sx={sx:.4} sy={sy:.4}"
        ));
    }

    fn ensure_frame(&mut self) {
        crate::patches::reset_stage();
        if self.frame_active {
            return;
        }
        self.frame_draws = 0;
        self.driver.set_clear_color(self.material);
        self.driver.clear_window();
        match self.driver.begin_frame() {
            Ok(true) => self.frame_active = true,
            Ok(false) => {}
            Err(e) => crate::log_line(format!("gpu: begin_frame failed: {e:#}")),
        }
    }

    fn scaled(&self, verts: &[Rvx]) -> Vec<Rvx> {
        verts
            .iter()
            .map(|v| Rvx {
                x: v.x * self.sx,
                y: v.y * self.sy,
                ..*v
            })
            .collect()
    }

    /// Repaint the snapshotted load-slide card as the frame background.
    fn paint_load_card(&mut self) {
        let Some(tex) = self.driver.renderer().freeze_texture() else {
            return;
        };
        let (sw, sh) = self.driver.extent();
        let (_, _, w, h) = fit_rect(sw, sh, self.mode_w.max(1), self.mode_h.max(1));
        let (w, h) = (w as f32, h as f32);
        let verts = [
            Rvx {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 0.0,
                v: 0.0,
            },
            Rvx {
                x: w,
                y: 0.0,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 1.0,
                v: 0.0,
            },
            Rvx {
                x: w,
                y: h,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 1.0,
                v: 1.0,
            },
            Rvx {
                x: 0.0,
                y: h,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 0.0,
                v: 1.0,
            },
        ];
        if let Err(e) =
            self.driver
                .renderer_mut()
                .draw(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4], false)
        {
            crate::log_line(format!("gpu: load-card draw failed: {e:#}"));
        }
    }

    fn draw_mesh(&mut self, verts: &[Rvx], indices: &[u32]) {
        if std::env::var_os("THRASH_DRAW_TRACE2").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static F: AtomicU32 = AtomicU32::new(0);
            let f = F.fetch_add(1, Ordering::Relaxed);
            if (2000..2200).contains(&f) {
                let (x0, y0) = verts.first().map(|v| (v.x, v.y)).unwrap_or((0.0, 0.0));
                crate::log_line(format!(
                    "draw2 #{f}: tris={} tex={} first=({:.1},{:.1})",
                    indices.len() / 3,
                    self.current_handle,
                    x0,
                    y0
                ));
            }
        }
        if verts.is_empty() || indices.is_empty() {
            return;
        }
        self.ensure_frame();
        if !self.frame_active {
            return;
        }
        if LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed)
            && !SCENE_SEEN.load(std::sync::atomic::Ordering::Relaxed)
            && self.frame_draws == 0
            && indices.len() / 3 < 200
        {
            self.paint_load_card();
        }
        self.frame_draws += 1;
        sync_stage_hint();
        let scaled = self.scaled(verts);
        crate::bump_draw((indices.len() / 3) as u32);
        FRAME_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if indices.len() / 3 > 200 && LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed) {
            LOAD_PHASE.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        if let Err(e) = self.driver.draw_mesh(&scaled, indices, [1.0; 4]) {
            crate::log_line(format!("gpu: draw failed: {e:#}"));
        }
    }

    fn set_texture_handle(&mut self, handle: u32) {
        if std::env::var_os("THRASH_INPUT_DEBUG").is_some() {
            // The menu cursor sprite is a 32x32 texture; log whenever such a
            // texture is bound so we can tell whether the game issues the
            // cursor draw at all.
            if let Some(info) = self.textures.get(&handle) {
                if info.width == 32 && info.height == 32 {
                    let n = self.tex_log;
                    if n < 200 {
                        self.tex_log += 1;
                        crate::log_line(format!("gpu: bind 32x32 texture handle={handle}"));
                    }
                }
            }
        }
        self.current_handle = handle;
        let tex = self.textures.get(&handle).map(|t| t.tex);
        self.driver.set_texture(tex);
    }

    fn talloc(&mut self, w: u32, h: u32, fmt: u32) -> u32 {
        match self.driver.alloc_texture_empty(w.max(1), h.max(1)) {
            Ok(tex) => {
                let handle = self.next_handle;
                self.next_handle += 1;
                self.textures.insert(
                    handle,
                    TexInfo {
                        tex,
                        width: w.max(1),
                        height: h.max(1),
                        format: fmt,
                    },
                );
                handle
            }
            Err(e) => {
                crate::log_line(format!("gpu: talloc failed: {e:#}"));
                0
            }
        }
    }

    fn tupdate(&mut self, handle: u32, pixels: usize, palette: usize) {
        let Some(info) = self.textures.get(&handle).cloned() else {
            return;
        };
        if pixels == 0 {
            return;
        }
        let rgba = decode_texture(
            info.format,
            info.width,
            info.height,
            pixels as *const u8,
            palette as *const u32,
        );
        if std::env::var_os("THRASH_LOAD_DEBUG").is_some() {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 6 || n % 240 == 0 || info.width >= 128 {
                let nz = rgba.iter().filter(|b| **b != 0).count();
                let head: Vec<u8> = rgba.iter().take(12).copied().collect();
                crate::log_line(format!(
                    "gpu: tupdate#{n} h={handle} fmt={} {}x{} pal={palette:#x} nz={nz}/{} head={head:02x?}",
                    info.format,
                    info.width,
                    info.height,
                    rgba.len()
                ));
            }
        }
        // Dump uploaded textures as PPM so a specific image (e.g. the minimap
        // background) can be inspected offline: THRASH_TEX_DUMP=1.
        if std::env::var_os("THRASH_TEX_DUMP").is_some() && info.width >= 64 && info.height >= 64 {
            use std::sync::atomic::{AtomicU32, Ordering};
            static D: AtomicU32 = AtomicU32::new(0);
            static SEEN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<u32>>> =
                std::sync::OnceLock::new();
            let seen = SEEN.get_or_init(|| std::sync::Mutex::new(Default::default()));
            let first = {
                let mut guard = match seen.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                guard.insert(handle)
            };
            let n = D.fetch_add(1, Ordering::Relaxed);
            if first && n < 400 {
                let _ = std::fs::create_dir_all("build/recon/texdump");
                let path = format!(
                    "build/recon/texdump/{handle}_{w}x{h}_fmt{fmt}.ppm",
                    w = info.width,
                    h = info.height,
                    fmt = info.format
                );
                let mut out = format!(
                    "P6
{} {}
255
",
                    info.width, info.height
                )
                .into_bytes();
                for px in rgba.as_chunks::<4>().0 {
                    out.extend_from_slice(&px[..3]);
                }
                if std::fs::write(&path, out).is_ok() {
                    crate::log_line(format!("texdump #{n}: {path}"));
                }
            }
        }
        if let Err(e) = self
            .driver
            .update_texture(info.tex, info.width, info.height, &rgba)
        {
            crate::log_line(format!("gpu: tupdate failed: {e:#}"));
        }
    }

    fn clear(&mut self) {
        self.update_layout();
        self.ensure_frame();
    }

    fn present(&mut self) {
        if !self.frame_active {
            return;
        }
        if let Err(e) = self.driver.end_frame() {
            crate::log_line(format!("gpu: end_frame failed: {e:#}"));
        }
        self.frame_active = false;
    }
}

fn read_vertices(ptr: usize, count: usize) -> Vec<Rvx> {
    if ptr == 0 || count == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const Rvx, count).to_vec() }
}

fn read_indices(ptr: usize, count: usize) -> Vec<u32> {
    if ptr == 0 || count == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const u32, count).to_vec() }
}

fn indices_for_indexed(ptr: usize, count: usize, verts: usize) -> Option<(Vec<Rvx>, Vec<u32>)> {
    let idx = read_indices(ptr, count);
    if idx.is_empty() {
        return None;
    }
    let max = idx.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return None;
    }
    Some((read_vertices(verts, max + 1), idx))
}

pub fn window(_index: u32) -> u32 {
    ensure();
    1
}

/// `THRASH_clearwindow` for the load-slide call sites: the game draws only the
/// progress bar and expects the previous frame (the frozen 3D cutscene) to stay
/// on screen, exactly like retail which detects those call sites by their
/// return address.
/// Capture a load-slide frame from the renderer itself (bypasses window
/// capture) when THRASH_CAPTURE_LOAD is set.
pub fn capture_load_frame() {
    if std::env::var_os("THRASH_CAPTURE_LOAD").is_none() {
        return;
    }
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n != 5 {
        return;
    }
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.driver
                    .renderer_mut()
                    .request_capture("D:/GitHub/nfs4/build/recon/load_frame.png");
            }
        }
    });
}

/// `THRASH_clearwindow` for the load-slide call sites: retail detects them by
/// return address and returns without clearing, so the card drawn by the first
/// frames stays on screen while only the progress bar is redrawn.
/// Set once the game enters its load slide; every clearwindow until the race
/// starts must preserve the card, no matter which helper thread issued it.

pub fn enter_load_phase() {
    LOAD_PHASE.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn in_load_phase() -> bool {
    LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn in_load_phase_public() -> bool {
    in_load_phase()
}

/// Present the current load frame and open the next one with the card backdrop
/// already painted, mirroring retail's per-frame `[LOAD_SLIDE][PAGEFLIP_*]`
/// (retail presents ~60 times per second during the load slide and composites
/// its "persistent backdrop" every frame).
pub fn load_frame_present() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        let Ok(mut guard) = g.try_borrow_mut() else {
            return false;
        };
        let Some(gpu) = guard.as_mut() else {
            return false;
        };
        if gpu.frame_active {
            gpu.present();
        }
        gpu.clear();
        gpu.paint_load_card();
        true
    });
    true
}

pub fn clearwindow_keep() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        let Ok(mut guard) = g.try_borrow_mut() else {
            return false;
        };
        let Some(gpu) = guard.as_mut() else {
            return false;
        };
        // The game calls clearwindow twice per load-slide iteration; starting a
        // second frame would throw away the card the first call drew, leaving a
        // black frame with only the progress bar.
        if gpu.frame_active {
            return true;
        }
        let freeze = gpu.driver.renderer().freeze_texture();
        if freeze.is_none() {
            // No card captured yet: snapshot this frame (the game draws the
            // card here) and use it as the background of the following frames.
            gpu.driver.renderer_mut().request_freeze();
        }
        gpu.clear();
        if let Some(tex) = freeze {
            let (sw, sh) = gpu.driver.extent();
            let (_, _, w, h) = fit_rect(sw, sh, gpu.mode_w.max(1), gpu.mode_h.max(1));
            let (w, h) = (w as f32, h as f32);
            let verts = [
                Rvx {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    rhw: 1.0,
                    color: 0xffff_ffff,
                    specular: 0xffff_ffff,
                    u: 0.0,
                    v: 0.0,
                },
                Rvx {
                    x: w,
                    y: 0.0,
                    z: 0.0,
                    rhw: 1.0,
                    color: 0xffff_ffff,
                    specular: 0xffff_ffff,
                    u: 1.0,
                    v: 0.0,
                },
                Rvx {
                    x: w,
                    y: h,
                    z: 0.0,
                    rhw: 1.0,
                    color: 0xffff_ffff,
                    specular: 0xffff_ffff,
                    u: 1.0,
                    v: 1.0,
                },
                Rvx {
                    x: 0.0,
                    y: h,
                    z: 0.0,
                    rhw: 1.0,
                    color: 0xffff_ffff,
                    specular: 0xffff_ffff,
                    u: 0.0,
                    v: 1.0,
                },
            ];
            if let Err(e) =
                gpu.driver
                    .renderer_mut()
                    .draw(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4], false)
            {
                crate::log_line(format!("gpu: load-card draw failed: {e:#}"));
            }
        }
        true
    })
}

pub fn clearwindow() -> bool {
    if !ensure() {
        return false;
    }
    if in_load_phase() {
        return clearwindow_keep();
    }
    // Cheap idempotent re-patch (no DirectInput calls), done outside the GPU
    // borrow so a message pump triggered by the game cannot re-enter it.
    crate::win32::install_input_hooks();
    crate::win32::sample_native_cursor();
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.clear();
            }
        }
    });
    true
}

static FRAME_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static PRESENT_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Frame-time statistics for stutter diagnosis (THRASH_FRAME_STATS=1).
fn record_frame_time() {
    use std::sync::{Mutex, OnceLock};
    static LAST: OnceLock<Mutex<std::time::Instant>> = OnceLock::new();
    static SAMPLES: OnceLock<Mutex<Vec<u32>>> = OnceLock::new();
    let last = LAST.get_or_init(|| Mutex::new(std::time::Instant::now()));
    let samples = SAMPLES.get_or_init(|| Mutex::new(Vec::with_capacity(256)));
    let mut last = match last.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let now = std::time::Instant::now();
    let dt_us = now.duration_since(*last).as_micros() as u32;
    *last = now;
    drop(last);
    let mut buf = match samples.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if dt_us < 1_000_000 {
        buf.push(dt_us);
    }
    if buf.len() >= 240 {
        let mut v = buf.clone();
        buf.clear();
        drop(buf);
        v.sort_unstable();
        let pct = |p: f64| v[((v.len() as f64 - 1.0) * p) as usize];
        let avg = v.iter().map(|x| *x as u64).sum::<u64>() / v.len() as u64;
        let late = v.iter().filter(|x| **x > 20_000).count();
        let very_late = v.iter().filter(|x| **x > 33_000).count();
        crate::log_line(format!(
            "stats: frames={} avg={:.2}ms p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms late20={} late33={}",
            v.len(),
            avg as f64 / 1000.0,
            pct(0.5) as f64 / 1000.0,
            pct(0.95) as f64 / 1000.0,
            pct(0.99) as f64 / 1000.0,
            v[v.len() - 1] as f64 / 1000.0,
            late,
            very_late
        ));
    }
}

pub fn pageflip() -> bool {
    if !ensure() {
        return false;
    }
    if std::env::var_os("THRASH_FRAME_STATS").is_some() {
        record_frame_time();
    }
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                let draws = FRAME_N.swap(0, std::sync::atomic::Ordering::Relaxed);
                // The load slide draws a single progress-bar primitive per
                // frame; a sustained run of content-rich frames means the race
                // has started (the card frame itself is only a short burst).
                if LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed) {
                    static BIG_RUN: std::sync::atomic::AtomicU32 =
                        std::sync::atomic::AtomicU32::new(0);
                    let run = if draws > 120 {
                        BIG_RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
                    } else {
                        BIG_RUN.store(0, std::sync::atomic::Ordering::Relaxed);
                        0
                    };
                    if run > 8 {
                        LOAD_PHASE.store(false, std::sync::atomic::Ordering::Relaxed);
                        SCENE_SEEN.store(true, std::sync::atomic::Ordering::Relaxed);
                        gpu.driver.renderer_mut().set_freeze_auto(false);
                        crate::log_line("gpu: load phase end (scene)");
                    }
                }
                let active = gpu.frame_active;
                let n = PRESENT_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if std::env::var_os("THRASH_LOAD_DEBUG").is_some()
                    && (n < 8 || n % 60 == 0 || draws == 0)
                {
                    crate::log_line(format!(
                        "gpu: present #{n} draws={draws} frame_active={active}"
                    ));
                }
                gpu.present();
            }
        }
    });
    true
}

/// Present a CPU surface (movie frame) through the GPU path.
///
/// This deliberately talks to the renderer directly instead of going through
/// the THRASH state machine: movies are presented from the middle of the game's
/// frame, and mutating global THRASH state (depth/blend/alpha/scissor/viewport)
/// there leaked into the following race frames (cars turned transparent).  With
/// the renderer API the movie path touches no game-visible state.
pub fn present_cpu_surface(width: u32, height: u32, bgra: &[u8]) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        // try_borrow: a panic here would unwind across the FFI boundary and
        // abort the game, so bail out instead of asserting.
        let Ok(mut guard) = g.try_borrow_mut() else {
            return false;
        };
        let Some(gpu) = guard.as_mut() else {
            return false;
        };
        if width == 0 || height == 0 || bgra.len() < (width * height * 4) as usize {
            return false;
        }
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for px in bgra.chunks_exact(4) {
            rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
        }
        // Renderer-level present: no THRASH state is touched at all, so the
        // game's blend/depth/alpha settings for the following frames (race
        // cars turning transparent) can never be affected by movie playback.
        let renderer = gpu.driver.renderer_mut();
        if gpu.movie_size != (width, height) {
            gpu.movie_tex = None;
        }
        if gpu.movie_tex.is_none() {
            match renderer.create_texture(width, height, &rgba) {
                Ok(t) => {
                    gpu.movie_tex = Some(t);
                    gpu.movie_size = (width, height);
                }
                Err(e) => {
                    crate::log_line(format!("gpu: movie texture alloc failed: {e:#}"));
                    return false;
                }
            }
        }
        let Some(tex) = gpu.movie_tex else {
            return false;
        };
        if let Err(e) = renderer.update_texture(tex, width, height, &rgba) {
            crate::log_line(format!("gpu: movie texture update failed: {e:#}"));
            gpu.movie_tex = None;
            return false;
        }
        let ok = match renderer.begin_frame() {
            Ok(v) => v,
            Err(e) => {
                crate::log_line(format!("gpu: movie begin_frame failed: {e:#}"));
                return false;
            }
        };
        if !ok {
            return false;
        }
        // Vertex space == the logical viewport extent (the shader divides by
        // it), so draw a quad of exactly that size inside the 4:3 viewport.
        let (vw_all, vh_all) = (renderer.extent().width, renderer.extent().height);
        let (vx, vy, vw, vh) = fit_rect(vw_all, vh_all, gpu.mode_w.max(1), gpu.mode_h.max(1));
        renderer.set_logical_rect(vx, vy, vw.max(1), vh.max(1));
        let (dw, dh) = (vw as f32, vh as f32);
        let (dx, dy) = (0.0f32, 0.0f32);
        let verts = [
            Rvx {
                x: dx,
                y: dy,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 0.0,
                v: 0.0,
            },
            Rvx {
                x: dx + dw,
                y: dy,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 1.0,
                v: 0.0,
            },
            Rvx {
                x: dx + dw,
                y: dy + dh,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 1.0,
                v: 1.0,
            },
            Rvx {
                x: dx,
                y: dy + dh,
                z: 0.0,
                rhw: 1.0,
                color: 0xffff_ffff,
                specular: 0xffff_ffff,
                u: 0.0,
                v: 1.0,
            },
        ];
        if let Err(e) = renderer.draw(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4], false) {
            crate::log_line(format!("gpu: movie draw failed: {e:#}"));
        }
        if let Err(e) = renderer.end_frame() {
            crate::log_line(format!("gpu: movie end_frame failed: {e:#}"));
        }
        true
    })
}

/// Load slide: the card the game draws before the load loop must stay visible
/// while only the progress bar is redrawn.  We snapshot that frame and repaint
/// it as the background of every load frame until a real scene is presented.
static LOAD_PHASE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SCENE_SEEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_videomode(w: u32, h: u32) {
    if w * h > 640 * 480 {
        crate::log_line(format!("gpu: load phase begin ({w}x{h})"));
        LOAD_PHASE.store(true, std::sync::atomic::Ordering::Relaxed);
        SCENE_SEEN.store(false, std::sync::atomic::Ordering::Relaxed);
        GPU.with(|g| {
            if let Ok(mut guard) = g.try_borrow_mut() {
                if let Some(gpu) = guard.as_mut() {
                    gpu.driver.renderer_mut().set_freeze_auto(true);
                }
            }
        });
    }
    set_mode(w, h);
    if !is_active() {
        ensure();
    }
}

pub fn setstate(key: u32, value: u32) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if key == 3 {
                gpu.material = value;
                gpu.driver.set_clear_color(value);
            }
            if key == 1 {
                gpu.set_texture_handle(value);
            }
            gpu.driver.set_state(key, value);
        }
    });
    true
}

pub fn getstate(key: u32) -> Option<u32> {
    if !is_active() {
        return None;
    }
    GPU.with(|g| g.borrow().as_ref().map(|gpu| gpu.driver.get_state(key)))
}

pub fn settexture(handle: u32) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.set_texture_handle(handle);
        }
    });
    true
}

pub fn talloc(w: u32, h: u32, fmt: u32) -> Option<u32> {
    if !ensure() {
        return None;
    }
    GPU.with(|g| g.borrow_mut().as_mut().map(|gpu| gpu.talloc(w, h, fmt)))
}

pub fn tupdate(handle: u32, pixels: usize, palette: usize) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.tupdate(handle, pixels, palette);
            true
        } else {
            false
        }
    })
}

pub fn treset() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.driver.reset_textures();
            gpu.driver.set_texture(None);
            gpu.textures.clear();
            gpu.next_handle = 4096;
            gpu.current_handle = 0;
        }
    });
    true
}

pub fn tfree(handle: u32) -> bool {
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.textures.remove(&handle);
            if gpu.current_handle == handle {
                gpu.driver.set_texture(None);
                gpu.current_handle = 0;
            }
        }
    });
    true
}

pub fn draw_quad(a: usize, b: usize, c: usize, d: usize) -> bool {
    if !ensure() {
        return false;
    }
    let mut v = Vec::with_capacity(4);
    for p in [a, b, c, d] {
        let s = read_vertices(p, 1);
        if s.is_empty() {
            return false;
        }
        v.push(s[0]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if std::env::var_os("THRASH_LOAD_DEBUG").is_some() {
                static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n < 12 || n % 300 == 0 {
                    let pts: Vec<(f32, f32, f32, f32)> =
                        v.iter().map(|p| (p.x, p.y, p.z, p.rhw)).collect();
                    crate::log_line(format!(
                        "gpu: quad#{n} tex={} mode={}x{} pts={pts:?}",
                        gpu.current_handle, gpu.mode_w, gpu.mode_h
                    ));
                }
            }
            gpu.draw_mesh(&v, &[0, 1, 2, 0, 2, 3]);
        }
    });
    true
}

pub fn draw_tri(a: usize, b: usize, c: usize) -> bool {
    if !ensure() {
        return false;
    }
    let mut v = Vec::with_capacity(3);
    for p in [a, b, c] {
        let s = read_vertices(p, 1);
        if s.is_empty() {
            return false;
        }
        v.push(s[0]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &[0, 1, 2]);
        }
    });
    true
}

pub fn draw_trimesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let Some((v, idx)) = indices_for_indexed(indices, count as usize * 3, verts) else {
        return false;
    };
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_quadmesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let raw = read_indices(indices, count as usize * 4);
    if raw.is_empty() {
        return false;
    }
    let max = raw.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return false;
    }
    let v = read_vertices(verts, max + 1);
    let mut tri = Vec::with_capacity(count as usize * 6);
    for q in raw.chunks_exact(4) {
        tri.extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &tri);
        }
    });
    true
}

pub fn draw_trifan(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    let mut idx = Vec::with_capacity(count as usize * 3);
    for i in 1..=count {
        idx.extend_from_slice(&[0, i, i + 1]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_tristrip(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    let mut idx = Vec::with_capacity(count as usize * 3);
    for i in 0..count {
        if i % 2 == 0 {
            idx.extend_from_slice(&[i, i + 1, i + 2]);
        } else {
            idx.extend_from_slice(&[i, i + 2, i + 1]);
        }
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_line(a: usize, b: usize) -> bool {
    if !ensure() {
        return false;
    }
    let va = read_vertices(a, 1);
    let vb = read_vertices(b, 1);
    if va.is_empty() || vb.is_empty() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                let _ = gpu.driver.draw_line(
                    va[0].x,
                    va[0].y,
                    vb[0].x,
                    vb[0].y,
                    1.0,
                    va[0].color,
                    [1.0; 4],
                );
            }
        }
    });
    true
}

pub fn draw_linestrip(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                for i in 0..count as usize {
                    if i + 1 < v.len() {
                        let _ = gpu.driver.draw_line(
                            v[i].x,
                            v[i].y,
                            v[i + 1].x,
                            v[i + 1].y,
                            1.0,
                            v[i].color,
                            [1.0; 4],
                        );
                    }
                }
            }
        }
    });
    true
}

pub fn draw_linemesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let raw = read_indices(indices, count as usize * 2);
    if raw.is_empty() {
        return false;
    }
    let max = raw.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return false;
    }
    let v = read_vertices(verts, max + 1);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                for pair in raw.chunks_exact(2) {
                    let a = pair[0] as usize;
                    let b = pair[1] as usize;
                    if a < v.len() && b < v.len() {
                        let _ = gpu
                            .driver
                            .draw_line(v[a].x, v[a].y, v[b].x, v[b].y, 1.0, v[a].color, [1.0; 4]);
                    }
                }
            }
        }
    });
    true
}

// ---------------------------------------------------------------- textures

fn rd16(p: *const u8, i: usize) -> u16 {
    unsafe { u16::from_le_bytes([*p.add(i * 2), *p.add(i * 2 + 1)]) }
}

fn expand5(x: u16) -> u8 {
    ((x as u32 * 255 + 15) / 31) as u8
}

fn expand6(x: u16) -> u8 {
    ((x as u32 * 255 + 31) / 63) as u8
}

fn expand4(x: u16) -> u8 {
    (x as u8) * 17
}

fn decode_texture(fmt: u32, w: u32, h: u32, pixels: *const u8, palette: *const u32) -> Vec<u8> {
    let n = w as usize * h as usize;
    let mut out = vec![0u8; n * 4];
    match fmt {
        2 => {
            for i in 0..n {
                let idx = unsafe { *pixels.add(i) } as usize;
                let c = if palette.is_null() {
                    0xFF00_0000 | (idx as u32) * 0x0001_0101
                } else {
                    unsafe { *palette.add(idx) }
                };
                out[i * 4] = ((c >> 16) & 0xFF) as u8;
                out[i * 4 + 1] = ((c >> 8) & 0xFF) as u8;
                out[i * 4 + 2] = (c & 0xFF) as u8;
                out[i * 4 + 3] = ((c >> 24) & 0xFF) as u8;
            }
        }
        3 | 4 | 7 | 11 => {
            for i in 0..n {
                let v = rd16(pixels, i);
                let (r, g, b, a) = match fmt {
                    3 => {
                        let (r, g, b) = ((v >> 10) & 31, (v >> 5) & 31, v & 31);
                        let a = if v & 0x8000 != 0 { 255 } else { 0 };
                        (expand5(r), expand5(g), expand5(b), a)
                    }
                    4 => {
                        let (r, g, b) = ((v >> 11) & 31, (v >> 5) & 63, v & 31);
                        (expand5(r), expand6(g), expand5(b), 255)
                    }
                    7 => {
                        // Retail upload path for format 7 replicates the high
                        // nibble into alpha (A4R4G4B4); the 32x32 menu glow
                        // strip is an alpha mask.
                        let a = (v >> 12) & 15;
                        let (r, g, b) = ((v >> 8) & 15, (v >> 4) & 15, v & 15);
                        (expand4(r), expand4(g), expand4(b), expand4(a))
                    }
                    _ => {
                        let a = if v & 0x8000 != 0 { 255 } else { 0 };
                        let (r, g, b) = ((v >> 10) & 31, (v >> 5) & 31, v & 31);
                        (expand5(r), expand5(g), expand5(b), a)
                    }
                };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = a;
            }
        }
        5 => {
            for i in 0..n {
                let b = unsafe { *pixels.add(i * 3) };
                let g = unsafe { *pixels.add(i * 3 + 1) };
                let r = unsafe { *pixels.add(i * 3 + 2) };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = 255;
            }
        }
        6 => {
            for i in 0..n {
                let b = unsafe { *pixels.add(i * 4) };
                let g = unsafe { *pixels.add(i * 4 + 1) };
                let r = unsafe { *pixels.add(i * 4 + 2) };
                let a = unsafe { *pixels.add(i * 4 + 3) };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = a;
            }
        }
        8 => {
            for i in 0..n {
                let v = unsafe { *pixels.add(i) };
                let a = (v >> 4) * 17;
                let l = (v & 15) * 17;
                out[i * 4] = l;
                out[i * 4 + 1] = l;
                out[i * 4 + 2] = l;
                out[i * 4 + 3] = a;
            }
        }
        _ => {
            for i in 0..n {
                out[i * 4 + 3] = 255;
            }
        }
    }
    out
}
