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
    /// Retail 0x10037AB0 2x2 compatibility readback: four BGRA pixels cached
    /// from the previous frame (xmmword_11097118) and a pending capture
    /// request serviced at the next present (0x1002B880).
    readrect_2x2_cache: Option<[u8; 16]>,
    readrect_2x2_pending: Option<(u32, u32)>,
    textures: HashMap<u32, TexInfo>,
    next_handle: u32,
    current_handle: u32,
    tex_log: u32,
    movie_tex: Option<nfs4_gfx::TextureId>,
    movie_size: (u32, u32),
    overlay_state: crate::overlay::OverlayState,
    overlay_frame: u64,
    movie_canvas: bool,
    /// Reused output buffer for `Gpu::draw_mesh`'s scaled vertices: the race
    /// issues ~15k drawtri calls per frame, so a fresh Vec per draw is costly.
    scaled_scratch: Vec<Rvx>,
    /// HUD vertex-fit area for overlay layer-2 draws (same geometry as the
    /// retail vkCmdSetViewport(480,0,2880,2160) from 0x10029E80/0x10029DA0,
    /// applied on the CPU vertex x/y because the layer-2 dynamic viewport did
    /// not take effect on the observed Radeon driver).
    hud_fit: Option<(u32, u32, u32, u32)>,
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
/// Lock-free fast path for the per-draw `ensure()`/`is_active()` checks.
static GPU_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

thread_local! {
    static GPU_FAILED: Cell<bool> = const { Cell::new(false) };
}

/// Current logical THRASH mode.  This used to be a thread-local Cell, but the
/// game can call THRASH_setvideomode on a different thread than the one that
/// runs the camera/HUD hooks; the FOV/camera/widescreen gates then read a
/// stale 640x480 mode and disabled the whole widescreen patch.  Keep it
/// process-global like the retail dword_1008BB3C/38 globals.
static MODE: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(((640u64) << 32) | 480u64);

/// Retail 0x10007A70: when FPSLimit is zero, the front-end (mode index 1,
/// MenuFramePacing forced on) is paced at 64 Hz; loading/pending frames skip
/// pacing.  These settings are populated by about/setvideomode.
static FPS_LIMIT_CONFIG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static MODE_INDEX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// [Display] Widescreen (retail 0x100042B0 byte_11098281/byte_11098331).
static WIDESCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Retail dword_110CF2F4: race-widescreen latch updated by THRASH_setvideomode.
static RACE_WIDESCREEN_LATCH: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// Retail byte_11095B24: HUD stage request set by 0x1002A930 and cleared by
/// 0x1002A860 / 0x10020D20 / 0x10005E30.
static HUD_REQUEST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Retail pending flags used by the mode1 64Hz pacer (0x10007A00):
/// dword_110990F8 (load slide), dword_110B3894 (load/mode transition).
static PENDING_LOAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static PENDING_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Retail dword_11098320 set by the pre-context hook (0x10019CC0) when
/// mode==1 && MEMORY[0x828FE8]==0, cleared by pageflip after presenting.
static PENDING_PRECONTEXT: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static PRECONTEXT_HOOK_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// Retail byte_110984B6 set by 0x10019D50 in the pre-context hook to
/// sub_10004420() (race widescreen); checked together with sub_10004420() by
/// the camera FOV post-helper 0x100068D0.
static CAMERA_FOV_RACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn clearwindow_pending_flags(load_slide: bool) {
    if load_slide {
        PENDING_LOAD.store(true, std::sync::atomic::Ordering::Relaxed);
        PENDING_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
    } else if PENDING_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        PENDING_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// sub_1001DFF0: scan 0..=0x30 dwords at the captured stack for a load-slide
/// return address in 0x4E79B0..0x4E7AC7 or 0x4F73B0..0x4F7719.
pub fn load_slide_stack(stack: usize) -> bool {
    if stack == 0 {
        return false;
    }
    // Validate the captured stack pointer against the TEB stack bounds before
    // scanning up to 0xC4 bytes (a stale/foreign stack pointer must not fault).
    #[cfg(all(windows, target_arch = "x86"))]
    {
        let low: usize;
        let high: usize;
        unsafe {
            core::arch::asm!("mov {}, fs:[8]", out(reg) low);
            core::arch::asm!("mov {}, fs:[4]", out(reg) high);
        }
        if stack < low || stack >= high || high.wrapping_sub(stack) < 0xC4 {
            return false;
        }
    }
    (0..=0x30usize).any(|i| {
        let v = unsafe { *((stack + i * 4) as *const u32) };
        (0x4E79B0..=0x4E7AC7).contains(&v) || v.wrapping_sub(0x4F73B0) <= 0x369
    })
}

/// Retail 0x10021320 (sync(0)): set dword_110B3894 when
/// sub_1001E0A0() != 0.  Without a captured stack (64-bit host) fall back to
/// the previous heuristic.
pub fn sync0_pending_mode(caller: Option<(usize, usize)>) {
    let load_slide = if let Some((_ret, stack)) = caller {
        load_slide_stack(stack)
    } else {
        LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed)
            || PENDING_LOAD.load(std::sync::atomic::Ordering::Relaxed)
            || PENDING_MODE.load(std::sync::atomic::Ordering::Relaxed)
    };
    if load_slide {
        PENDING_MODE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn clear_pending_flags() {
    PENDING_LOAD.store(false, std::sync::atomic::Ordering::Relaxed);
    PENDING_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// Retail pageflip clears dword_11098320 and dword_110990F8 after
/// sub_1003D590; dword_110B3894 is left for clearwindow/setstate/setvideomode.
pub fn clear_pageflip_pending() {
    PENDING_PRECONTEXT.store(false, std::sync::atomic::Ordering::Relaxed);
    PENDING_LOAD.store(false, std::sync::atomic::Ordering::Relaxed);
}

pub fn mark_precontext_hook_active() {
    PRECONTEXT_HOOK_ACTIVE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Retail sub_10019CC0 (called at the start of the pre-context hook):
/// if dword_1008CF64(mode)==1 && MEMORY[0x828FE8]==0, clear
/// dword_110B3894 and set dword_11098320.
pub fn pre_context_observe() {
    // Retail 0x10019D60 pre order: 19C30 (camera transition; no-op when
    // UncappedFPS=0), then 19CC0 (pending flags), then 2A860 (viewport
    // reset), then 19D50 (FOV race flag).
    crate::pose_runtime::on_pre_context(pre_context_value());
    #[cfg(all(windows, target_arch = "x86"))]
    {
        if MODE_INDEX.load(std::sync::atomic::Ordering::Relaxed) == 1
            && crate::patches::game_global_u32(0x828FE8) == Some(0)
        {
            PENDING_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
            PENDING_PRECONTEXT.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    // Retail 0x1002A860 resets byte_11095A67 whenever RaceWidescreen,
    // sub_10004420() or FrontEndStretch itself is active.
    let had_stretch = FRONTEND_STRETCH_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
    if race_mouse_mapping() || had_stretch {
        HUD_REQUEST.store(false, std::sync::atomic::Ordering::Relaxed);
        FRONTEND_STRETCH_ACTIVE.store(false, std::sync::atomic::Ordering::Relaxed);
        if had_stretch {
            // Retail 0x1002A860 rebuilds the WORLD viewport in the same
            // pre-context hook when renderer is active.
            refresh_layout();
        }
    } else {
        // 0x10005E30 clears byte_11095B24 when the race-widescreen flag is 0.
        HUD_REQUEST.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    // Retail 0x10019D50 (pre-context): byte_110984B6 = sub_10004420().
    CAMERA_FOV_RACE.store(race_mouse_mapping(), std::sync::atomic::Ordering::Relaxed);
}

/// Retail THRASH_setstate (0x10020490) clears dword_110B3894 (our
/// PENDING_MODE) when state 4 or 7 is set and the game is no longer in the
/// load-slide phase (sub_1001E0A0()==0).
pub fn maybe_clear_pending_mode_on_state(key: u32, caller: Option<(usize, usize)>) {
    if key != 4 && key != 7 {
        return;
    }
    if !PENDING_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let load_slide = match caller {
        Some((_ret, stack)) => load_slide_stack(stack),
        None => LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed),
    };
    if !load_slide {
        PENDING_MODE.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}
/// Retail _THRASH_window@4 passes the game HWND; remember it for
/// ensure()/0x10024890-style surface replacement.
static TARGET_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
/// HWND change requested while a render pass was active; applied at the next
/// ensure_frame boundary instead of mid-recording.
static PENDING_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

pub fn set_widescreen(enabled: bool) {
    WIDESCREEN.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub fn widescreen_enabled() -> bool {
    WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_fps_limit_config(fps: u32) {
    FPS_LIMIT_CONFIG.store(fps, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_mode_index(index: u32) {
    MODE_INDEX.store(index, std::sync::atomic::Ordering::Relaxed);
}

fn effective_frame_limit(fps_limit: u32, mode_index: u32, loading: bool) -> u32 {
    if fps_limit > 0 {
        fps_limit
    } else if mode_index == 1 && !loading {
        64
    } else {
        0
    }
}

fn precontext_pending() -> bool {
    if PENDING_PRECONTEXT.load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    // Fallback only when the pre-context hook could not be installed (e.g.
    // host mode or unexpected game bytes).
    if PRECONTEXT_HOOK_ACTIVE.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    #[cfg(all(windows, target_arch = "x86"))]
    {
        if WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed)
            && MODE_INDEX.load(std::sync::atomic::Ordering::Relaxed) == 1
            && crate::patches::game_global_u32(0x828FE8) == Some(0)
        {
            return true;
        }
    }
    false
}

fn current_frame_limit() -> u32 {
    let pending = LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed)
        || PENDING_LOAD.load(std::sync::atomic::Ordering::Relaxed)
        || PENDING_MODE.load(std::sync::atomic::Ordering::Relaxed)
        || precontext_pending();
    effective_frame_limit(
        FPS_LIMIT_CONFIG.load(std::sync::atomic::Ordering::Relaxed),
        MODE_INDEX.load(std::sync::atomic::Ordering::Relaxed),
        pending,
    )
}

pub fn menu_mode() -> bool {
    let (w, h) = mode_size();
    w <= 1024 && h <= 768
}

/// Retail gates every mouse remap behind the race-widescreen flag
/// (`byte_11095B26` / `dword_110CF2F4`, set by THRASH_setvideomode).  Until the
/// race coordinate port lands this is false, so the front end — and every menu
/// — runs the pure pass-through path exactly like retail.
pub fn race_mouse_mapping() -> bool {
    let (mw, mh) = mode_size();
    WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed)
        && RACE_WIDESCREEN_LATCH.load(std::sync::atomic::Ordering::Relaxed)
        && mw != 0
        && mh != 0
        && 3u64 * mw as u64 > 4u64 * mh as u64
}

pub fn camera_fov_race() -> bool {
    CAMERA_FOV_RACE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Retail 0x10014210 post-context camera pose writeback (the ABI slot is
/// installed now; the UncappedFPS pose path fills it in the F89/F93 stage).
pub fn post_context_pose(context: usize) {
    crate::pose_runtime::on_post_context(context);
}

fn pre_context_value() -> usize {
    #[cfg(all(windows, target_arch = "x86"))]
    {
        crate::patches::game_global_u32(0x828FE8).unwrap_or(0) as usize
    }
    #[cfg(not(all(windows, target_arch = "x86")))]
    {
        0
    }
}

/// Retail 0x1002A930 entry: called from the 0x5114DE HUD-stage wrapper.
/// Currently records byte_11095B24; the split render-pass switch itself is
/// wired once the overlay renderer API is available (F39/F91 continues).
pub fn hud_stage() {
    if !race_mouse_mapping() {
        return;
    }
    HUD_REQUEST.store(true, std::sync::atomic::Ordering::Relaxed);
    if no_overlay_env() {
        return;
    }
    let (mw, mh) = mode_size();
    if mw == 0 || mh == 0 || 3u64 * mw as u64 <= 4u64 * mh as u64 {
        return;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            let (sw, sh) = gpu.driver.extent();
            let area = crate::overlay::race_hud_fit_area(sw, sh, mw, mh);
            gpu.hud_fit = area;
            // Retail 0x10029DA0: layer-2 viewport/scissor = the centred 4:3
            // HUD area (480,0,2880,2160 at 3840).  The shader screenSize is
            // changed to the area dims (see renderer's data[0..8]) so the
            // transform is a pure +480 x offset, not another 0.75 scale.
            gpu.driver.renderer_mut().set_hud_fit_area(area);
            nfs4_gfx::memjournal::record(nfs4_gfx::memjournal::Event::SetHudFitArea(
                area.map(|(x, y, w, h)| nfs4_gfx::memjournal::RectI {
                    x: x as i32,
                    y: y as i32,
                    w,
                    h,
                }),
            ));
            // The layer-2 dynamic viewport (retail 0x10029DA0) did not visibly
            // apply on the test device, so Gpu::draw_mesh applies the same fit
            // transform to overlay layer-2 vertices below.  Do not also set
            // the renderer rect (would double-squeeze if a driver honours it).
            if gpu.frame_active && gpu.driver.renderer().overlay_ready() {
                if !gpu.driver.overlay_active() || gpu.driver.current_overlay_layer() != 2 {
                    // 0x1002A930: entering layer 2 from layer 1 clears the
                    // label cache and overlay center list.
                    if gpu.driver.overlay_active() && gpu.driver.current_overlay_layer() == 1 {
                        gpu.overlay_state.label_cache = Default::default();
                        gpu.overlay_state.overlay_centers.clear();
                    }
                    let r = gpu.driver.begin_overlay_hud(2);
                    static LOGS: std::sync::atomic::AtomicU32 =
                        std::sync::atomic::AtomicU32::new(0);
                    if LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 {
                        crate::diag_line(format!(
                            "diag: hud_stage enter layer2 ok={} area={area:?} surface={sw}x{sh} mode={mw}x{mh} frame_n={} frame_draws={}",
                            r.is_ok(),
                            FRAME_N.load(std::sync::atomic::Ordering::Relaxed),
                            gpu.frame_draws
                        ));
                    }
                }
            } else {
                static LOGN: std::sync::atomic::AtomicU32 =
                    std::sync::atomic::AtomicU32::new(0);
                if LOGN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4 {
                    crate::diag_line(format!(
                        "diag: hud_stage no overlay frame_active={} ready={} active={} layer={} area={area:?}",
                        gpu.frame_active,
                        gpu.driver.renderer().overlay_ready(),
                        gpu.driver.overlay_active(),
                        gpu.driver.current_overlay_layer()
                    ));
                }
            }
        }
    });
}

/// Retail 0x10019EC0 (scene restore wrapper): after the original restore
/// function, 0x10006B80 clears byte_110984B6 (our CAMERA_FOV_RACE) and
/// 0x10019E40 resets the race viewport when Widescreen is disabled.
pub fn scene_restore_after() {
    // 0x10014770 pose writeback queue flush + 0x10006B80 projection restore
    // (byte_110B3986 saved H/V, byte_110984B6 FOV race flag).
    crate::pose_runtime::on_scene_restore();
    CAMERA_FOV_RACE.store(false, std::sync::atomic::Ordering::Relaxed);
    // 0x10019E40 only calls sub_1002A930 when Widescreen==0, and sub_1002A930
    // itself no-ops in that case (RaceWidescreen and sub_10004420 both
    // require Widescreen), so no HUD reflow is issued here.
}

pub fn mode_size() -> (u32, u32) {
    let packed = MODE.load(std::sync::atomic::Ordering::Relaxed);
    ((packed >> 32) as u32, (packed & 0xFFFF_FFFF) as u32)
}

/// Retail 0x100373C0 / 0x10037AB0: copy the persistent frame image back and
/// sample the requested logical rectangle into the caller's 32-bit buffer.
/// Returns false when the GPU path is unavailable (caller falls back to the
/// CPU shadow).
pub fn readrect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> bool {
    if pixels == 0 || w == 0 || h == 0 {
        return false;
    }
    GPU.with(|g| {
        let mut guard = match g.try_borrow_mut() {
            Ok(v) => v,
            Err(_) => return false,
        };
        let Some(gpu) = guard.as_mut() else {
            return false;
        };
        if gpu.frame_active {
            return false;
        }
        let (mw, mh) = (gpu.mode_w, gpu.mode_h);
        if mw == 0 || mh == 0 || x >= mw || y >= mh || w > mw - x || h > mh - y {
            return false;
        }
        if w == 2 && h == 2 {
            if let Some(cache) = gpu.readrect_2x2_cache {
                unsafe {
                    std::ptr::copy_nonoverlapping(cache.as_ptr(), pixels as *mut u8, 16);
                }
                gpu.readrect_2x2_pending = Some((x, y));
                return true;
            }
            // First request: queue capture of the persistent frame image at
            // the next present and return 0 like retail byte_11095ABE==0.
            gpu.readrect_2x2_pending = Some((x, y));
            return false;
        }
        let (rx, ry, rw, rh, _, _) = layout(&gpu.driver, mw, mh);
        if rw == 0 || rh == 0 {
            return false;
        }
        let Some((frame, fw, fh)) = gpu.driver.renderer_mut().read_frame_bgra() else {
            return false;
        };
        let mut out = Vec::with_capacity((w as usize) * (h as usize) * 4);
        for row in 0..h {
            let sy = ry + ((y + row) as u64 * rh as u64 / mh as u64) as u32;
            if sy >= fh {
                return false;
            }
            for col in 0..w {
                let sx = rx + ((x + col) as u64 * rw as u64 / mw as u64) as u32;
                if sx >= fw {
                    return false;
                }
                let off = ((sy * fw + sx) * 4) as usize;
                out.extend_from_slice(&frame[off..off + 4]);
            }
        }
        unsafe {
            std::ptr::copy_nonoverlapping(out.as_ptr(), pixels as *mut u8, out.len());
        }
        true
    })
}

/// THRASH_sync(nonzero): wait until the graphics queue is idle.
pub fn sync_wait_idle() {
    if !is_active() {
        return;
    }
    GPU.with(|g| {
        if let Ok(guard) = g.try_borrow() {
            if let Some(gpu) = guard.as_ref() {
                gpu.driver.renderer().wait_idle();
            }
        }
    });
}

/// THRASH_restore: wait idle and reset pacing limiter state.
pub fn restore_reset() {
    if !is_active() {
        return;
    }
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                // Retail 0x100370C0: if a frame was already started and an
                // image acquired, finish/present it before the mode
                // transition; only an unstarted/orphaned frame is discarded.
                if gpu.frame_active {
                    crate::log_line("[VULKAN] Completing in-progress frame for safe transition.");
                    gpu.present();
                }
                gpu.driver.renderer_mut().restore_reset();
            }
        }
    });
}

pub fn set_mode(width: u32, height: u32) {
    // Retail 0x10020D20: latch race-widescreen when Widescreen is enabled and
    // either the mode is one of the designated widescreen modes (2/4/20) or
    // 3*logicalWidth > 4*logicalHeight.  Mode index 1 clears the latch (which
    // is what allows FrontEndStretch to become active again); with Widescreen
    // disabled the latch is cleared as well.
    let index = MODE_INDEX.load(std::sync::atomic::Ordering::Relaxed);
    let wide_mode = matches!(index, 2 | 4 | 20);
    let aspect_wide = width != 0 && height != 0 && 3u64 * width as u64 > 4u64 * height as u64;
    let widescreen = WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed);
    let current_latch = RACE_WIDESCREEN_LATCH.load(std::sync::atomic::Ordering::Relaxed);
    let latch = if !widescreen {
        false
    } else if wide_mode || aspect_wide {
        true
    } else if index == 1 && current_latch {
        false
    } else {
        current_latch
    };
    RACE_WIDESCREEN_LATCH.store(latch, std::sync::atomic::Ordering::Relaxed);
    // Retail 0x10020D20 computes byte_11095A67 (FrontEndStretch) after the
    // latch update: config && mode index 1 && 640x480 && latch clear.
    let stretch_active = FRONTEND_STRETCH.load(std::sync::atomic::Ordering::Relaxed)
        && index == 1
        && width == 640
        && height == 480
        && !latch;
    FRONTEND_STRETCH_ACTIVE.store(stretch_active, std::sync::atomic::Ordering::Relaxed);
    MODE.store(
        ((width as u64) << 32) | (height as u64 & 0xFFFF_FFFF),
        std::sync::atomic::Ordering::Relaxed,
    );
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.readrect_2x2_cache = None;
            gpu.readrect_2x2_pending = None;
            gpu.update_layout();
        }
    });
}

pub fn is_active() -> bool {
    GPU_READY.load(std::sync::atomic::Ordering::Relaxed)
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

/// `[Display] FrontEndStretch`: retail stretches the front end (its 640x480
/// canvas) to the whole screen instead of keeping the 4:3 pillarbox.
static FRONTEND_STRETCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Retail byte_11095A67: set by THRASH_setvideomode under the mode1/640x480/
/// latch-clear condition and cleared by the pre-context helper 0x1002A860.
static FRONTEND_STRETCH_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_frontend_stretch(enabled: bool) {
    FRONTEND_STRETCH.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Recompute the logical viewport/layout immediately after a runtime flag
/// change (retail 0x1002A860 calls sub_10029DA0 within the pre-context hook).
pub fn refresh_layout() {
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.update_layout();
            }
        }
    });
}

fn layout(driver: &ThrashDriver, mode_w: u32, mode_h: u32) -> (u32, u32, u32, u32, f32, f32) {
    let (dw, dh) = driver.extent();
    let stretch = FRONTEND_STRETCH_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
    let (x, y, w, h) = layout_rect(mode_w, mode_h, dw, dh, stretch);
    (
        x,
        y,
        w,
        h,
        w as f32 / mode_w.max(1) as f32,
        h as f32 / mode_h.max(1) as f32,
    )
}

/// Retail 0x10029BB0 (RaceWidescreen=0) / 0x100299A0:
/// - FrontEndStretch (byte_11095A67) -> full surface;
/// - logical mode wider than 4:3 -> full surface (wide modes are stretched
///   to the physical client regardless of its aspect);
/// - otherwise keep a 4:3 rectangle centered in the surface.
fn layout_rect(
    mode_w: u32,
    mode_h: u32,
    surface_w: u32,
    surface_h: u32,
    frontend_stretch: bool,
) -> (u32, u32, u32, u32) {
    let (mw, mh) = (mode_w.max(1), mode_h.max(1));
    let (sw, sh) = (surface_w.max(1), surface_h.max(1));
    if frontend_stretch || 3u64 * mw as u64 > 4u64 * mh as u64 {
        (0, 0, sw, sh)
    } else {
        fit(mw, mh, sw, sh)
    }
}

fn ensure() -> bool {
    if GPU_READY.load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    if GPU.with(|g| g.borrow().is_some()) {
        return true;
    }
    if GPU_FAILED.with(|f| f.get()) {
        return false;
    }
    nfs4_gfx::memjournal::init_from_env();
    let target = TARGET_HWND.load(std::sync::atomic::Ordering::Relaxed);
    let hwnd = if target != 0 && crate::win32::is_window(target) {
        target
    } else {
        match crate::win32::game_hwnd() {
            Some(h) => h,
            None => return false,
        }
    };
    crate::win32::ensure_dpi_aware();
    crate::win32::apply_window_mode(hwnd);
    nfs4_gfx::set_fullscreen_exclusive_requested(crate::win32::window_mode() == 4);
    let Some((cw, ch)) = crate::win32::client_size() else {
        return false;
    };
    let (mode_w, mode_h) = mode_size();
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
                readrect_2x2_cache: None,
                readrect_2x2_pending: None,
                textures: HashMap::new(),
                // Retail dword_1008F87C starts at 4096 and talloc returns the
                // pre-incremented value, so the first handle is 4097.
                next_handle: 4097,
                current_handle: 0,
                tex_log: 0,
                movie_tex: None,
                movie_size: (0, 0),
                overlay_state: crate::overlay::OverlayState::default(),
                overlay_frame: 0,
                movie_canvas: false,
                scaled_scratch: Vec::new(),
                hud_fit: None,
            };
            gpu.driver.set_logical_rect(x, y, w, h);
            gpu.driver.set_clear_color(0);
            crate::win32::enable_alt_tab(hwnd);
            // Retail front end is a pure pass-through for input; see
            // docs/VULKANA_SOURCE_REPORT.md §5.2.  Hooks stay behind an opt-in
            // env var so the retail path is the default.
            crate::win32::install_input_hooks();
            crate::log_line(format!(
                "gpu: Vulkan renderer ready hwnd={hwnd:#x} surface={cw}x{ch} mode={mode_w}x{mode_h} viewport={x},{y} {w}x{h}"
            ));
            if nfs4_gfx::memjournal::enabled() {
                let baseline = gpu.driver.journal_make_baseline();
                nfs4_gfx::memjournal::set_baseline(baseline, cw, ch, 0);
            }
            GPU.with(|g| *g.borrow_mut() = Some(gpu));
            GPU_READY.store(true, std::sync::atomic::Ordering::Relaxed);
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
    fn overlay_ws(&self) -> crate::overlay::WidescreenInfo {
        let extent = self.driver.renderer().extent();
        let (mw, mh) = (self.mode_w, self.mode_h);
        crate::overlay::widescreen_info(
            mw,
            mh,
            extent.width,
            extent.height,
            race_mouse_mapping(),
            HUD_REQUEST.load(std::sync::atomic::Ordering::Relaxed),
            self.movie_canvas,
        )
    }

    fn overlay_gate(&self) -> crate::overlay::OverlayGate {
        let (cx, cy) = crate::win32::sample_native_cursor();
        let (map_x, map_y) = crate::win32::map_offsets();
        let mut gate = self.overlay_gate_basic();
        gate.cursor_valid = crate::win32::native_cursor_valid();
        gate.cursor_x = cx;
        gate.cursor_y = cy;
        gate.map_offset_x = map_x;
        gate.map_offset_y = map_y;
        gate
    }

    /// Gate fields without the per-quad native cursor / map offset sampling
    /// (only needed by 0x10039380/0x10039D20/0x1003A560/0x1003ABD0 and the
    /// 0x1003B640 fallback's cheap conditions).
    fn overlay_gate_basic(&self) -> crate::overlay::OverlayGate {
        let (tw, th) = self
            .textures
            .get(&self.current_handle)
            .map(|t| (t.width, t.height))
            .unwrap_or((0, 0));
        crate::overlay::OverlayGate {
            widescreen: WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed),
            alpha_blend: self.driver.overlay_alpha_blend(),
            blend_preset: self.driver.blend_preset_raw(),
            alpha_test: self.driver.overlay_alpha_test(),
            state706: self.driver.overlay_state706(),
            state21: self.driver.overlay_fog_enabled(),
            depth_test: self.driver.overlay_depth_test(),
            movie_canvas: self.movie_canvas,
            logical_w: self.mode_w,
            logical_h: self.mode_h,
            texture_w: tw,
            texture_h: th,
            texture_handle: self.current_handle,
            split_active: self.driver.overlay_active(),
            current_layer: self.driver.current_overlay_layer(),
            cursor_valid: false,
            cursor_x: 0,
            cursor_y: 0,
            map_offset_x: 0,
            map_offset_y: 0,
        }
    }

    /// Retail 0x1002A130 layer switching: a 1 -> 2 transition clears the
    /// overlay center list (dword_110D7DD8) and the whole panel-text label
    /// cache (xmmword_110D81E8/81F8, qword_110D8208).
    fn switch_overlay_layer(&mut self, layer: u8) {
        let from = self.driver.current_overlay_layer();
        if from == 1 && layer == 2 {
            self.overlay_state.label_cache = Default::default();
            self.overlay_state.overlay_centers.clear();
        }
        let _ = self.driver.switch_overlay_layer(layer);
    }
    fn update_layout(&mut self) {
        let (mode_w, mode_h) = mode_size();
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
        if self.frame_active {
            return;
        }
        // Apply a deferred HWND change now that no render pass is recording.
        #[cfg(windows)]
        {
            let pending = PENDING_HWND.swap(0, std::sync::atomic::Ordering::Relaxed);
            if pending != 0 && pending != self.hwnd && crate::win32::is_window(pending) {
                crate::win32::apply_window_mode(pending);
                if let Some((cw, ch)) = crate::win32::client_size_of(pending) {
                    match unsafe {
                        self.driver
                            .renderer_mut()
                            .replace_win32_window(pending, cw, ch)
                    } {
                        Ok(()) => {
                            self.hwnd = pending;
                            self.update_layout();
                            crate::win32::enable_alt_tab(pending);
                            crate::log_line(format!(
                                "gpu: deferred HWND {pending:#x} surface rebuilt (textures preserved)"
                            ));
                        }
                        Err(e) => crate::log_line(format!(
                            "gpu: deferred HWND {pending:#x} replace failed: {e:#}"
                        )),
                    }
                }
            }
        }
        // Retail THRASH_setvideomode compares surface caps with the current
        // swapchain extent and rebuilds it when they differ.  Our Win32
        // surface follows the game window's client area, so track client-size
        // changes at the frame boundary and request a swapchain rebuild.
        #[cfg(windows)]
        if let Some((cw, ch)) = crate::win32::client_size_of(self.hwnd) {
            let extent = self.driver.renderer().extent();
            if cw != 0 && ch != 0 && (cw != extent.width || ch != extent.height) {
                crate::log_line(format!(
                    "gpu: client size {cw}x{ch} differs from swapchain {}x{}; requesting rebuild",
                    extent.width, extent.height
                ));
                self.driver.renderer_mut().request_resize(cw, ch);
            }
        }
        // Retail 0x100179D0 polls game global MEMORY[0x7C3D58] each pageflip
        // and updates fragment flag bit2.  Poll at the frame boundary so all
        // draws in the next frame use the current perspective correction mode.
        #[cfg(all(windows, target_arch = "x86"))]
        if let Some(v) = crate::patches::game_global_u32(0x7C3D58) {
            let on = v != 0;
            self.driver.renderer_mut().set_perspective_correction(on);
            nfs4_gfx::memjournal::record(nfs4_gfx::memjournal::Event::SetPerspectiveCorrection(on));
        }
        // Retail 0x10034C30 / 0x10034F40 take gamma from game global
        // MEMORY[0x7C3D60] per draw, clamped to [0.25, 4.0] else 1.0.
        #[cfg(all(windows, target_arch = "x86"))]
        if let Some(bits) = crate::patches::game_global_u32(0x7C3D60) {
            let gamma = f32::from_bits(bits);
            let gamma = if gamma.is_finite() && (0.25..=4.0).contains(&gamma) {
                gamma
            } else {
                1.0
            };
            self.driver.renderer_mut().set_gamma(gamma);
            nfs4_gfx::memjournal::record(nfs4_gfx::memjournal::Event::SetGamma(gamma));
            self.driver.set_clear_gamma(gamma);
        }
        self.frame_draws = 0;
        self.driver.set_clear_color(self.material);
        self.driver.clear_window();
        match self.driver.begin_frame() {
            Ok(true) => {
                self.frame_active = true;
                self.overlay_frame = self.overlay_frame.wrapping_add(1);
                // Retail 0x10034F40 resets the frame-scoped caches
                // (overlay centers, label cache, line bbox, box caches) at
                // frame start; keep only the new frame number.
                self.overlay_state = crate::overlay::OverlayState::default();
                self.overlay_state.frame = self.overlay_frame;
            }
            Ok(false) => {}
            Err(e) => crate::log_line(format!("gpu: begin_frame failed: {e:#}")),
        }
    }

    fn scale_vertex(&self, v: &Rvx) -> Rvx {
        let mut x = if v.x.is_finite() && self.sx.is_finite() {
            v.x * self.sx
        } else {
            0.0
        };
        let y = if v.y.is_finite() && self.sy.is_finite() {
            v.y * self.sy
        } else {
            0.0
        };
        // Retail 0x10028D50 RACE_HUD_VERTEX branch (the HUD x-squeeze):
        //   if (byte_11095B26 /* RaceWidescreen */ && !byte_11095B24 /*HUD_REQUEST*/)
        //   and the vertex has rhw>1e-6 with |rhw-1|<=1e-4 and xy inside the
        //   screen + 8% margins, the NDC x is multiplied by the widescreen HUD
        //   scale (h*4/(w*3) = 0.75 at 16:9), i.e. x' = 0.5w + 0.75*(x-0.5w).
        // The pre-scaled game HUD vertices are 16:9-wide (x by logical width,
        // y by height); without this branch the HUD is stretched horizontally.
        // The stage is *not* applied while HUD_REQUEST is set (overlay layer 2
        // / countdown), matching the retail `byte_11095B24 != 0` skip.
        Rvx {
            // Never hand NaN/Inf coordinates or UVs to the GPU: a bad
            // vertex can produce degenerate rasterization and, on some
            // drivers, destabilise the command processor.
            x,
            y,
            // Retail 0x10028D50 CPU expansion clamps z to [0,1] and
            // replaces non-finite / <=1e-6 rhw with 1.0 before the shader.
            z: if v.z.is_finite() {
                v.z.clamp(0.0, 1.0)
            } else {
                0.0
            },
            rhw: if v.rhw.is_finite() && v.rhw > 0.000001 {
                v.rhw
            } else {
                1.0
            },
            u: if v.u.is_finite() { v.u } else { 0.0 },
            v: if v.v.is_finite() { v.v } else { 0.0 },
            ..*v
        }
    }

    /// Repaint the snapshotted load-slide card as the frame background.
    fn paint_load_card(&mut self) {
        let Some(tex) = self.driver.renderer().freeze_texture() else {
            static NC: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            if NC.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 {
                crate::diag_line("diag: loadcard paint skipped (no freeze texture)");
            }
            return;
        };
        static NP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if NP.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 {
            crate::diag_line("diag: loadcard paint from freeze texture");
        }
        let (sw, sh) = self.driver.extent();
        let stretch = FRONTEND_STRETCH_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
        let (_, _, w, h) = layout_rect(self.mode_w.max(1), self.mode_h.max(1), sw, sh, stretch);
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
                .draw_movie(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4])
        {
            crate::log_line(format!("gpu: load-card draw failed: {e:#}"));
        }
    }

    fn draw_mesh(&mut self, verts: &[Rvx], indices: &[u32]) {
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
        let mut scratch = std::mem::take(&mut self.scaled_scratch);
        scratch.clear();
        scratch.reserve(verts.len());
        for v in verts {
            scratch.push(self.scale_vertex(v));
        }
        crate::bump_draw((indices.len() / 3) as u32);
        FRAME_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if indices.len() / 3 > 200 && LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed) {
            LOAD_PHASE.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        let result = self.driver.draw_mesh(&scratch, indices, [1.0; 4]);
        self.scaled_scratch = scratch;
        if let Err(e) = result {
            crate::log_line(format!("gpu: draw failed: {e:#}"));
        }
    }

    fn set_texture_handle(&mut self, handle: u32) {
        if input_debug_env() {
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
        let (w, h) = (w.max(1), h.max(1));
        if w > 8192 || h > 8192 || (w as u64) * (h as u64) > 16_777_216 {
            crate::log_line(format!(
                "gpu: talloc rejected oversized texture {w}x{h} fmt={fmt}"
            ));
            return 0;
        }
        match self.driver.alloc_texture_empty(w, h) {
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
        let Some(n) = (info.width as usize).checked_mul(info.height as usize) else {
            return;
        };
        if n == 0 {
            return;
        }
        if palette != 0 {
            // 8-bit indexed source + 256-entry palette table.
            if !readable_range(pixels, n) || !readable_range(palette, 256 * 4) {
                return;
            }
        } else {
            let bpp = match info.format {
                1 | 2 | 8 | 9 => 1,
                6 => 4,
                _ => 2,
            };
            let Some(bytes) = n.checked_mul(bpp) else {
                return;
            };
            if !readable_range(pixels, bytes) {
                return;
            }
        }
        let rgba = decode_texture(
            info.format,
            info.width,
            info.height,
            pixels as *const u8,
            palette as *const u32,
        );
        if load_debug() {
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
        nfs4_gfx::set_frame_limit_fps(current_frame_limit());
        if let Some(live_png) = nfs4_gfx::memjournal::pending_live_png_path() {
            self.driver.capture_frame(live_png);
        }
        if let Err(e) = self.driver.end_frame() {
            crate::log_line(format!("gpu: end_frame failed: {e:#}"));
        } else if nfs4_gfx::memjournal::enabled() {
            let (width, height) = self.driver.extent();
            let frame_index = self.driver.renderer().frame_index;
            let baseline = self.driver.journal_make_baseline();
            if let Some(saved) =
                nfs4_gfx::memjournal::finish_frame(baseline, width, height, frame_index)
            {
                // Same present boundary as the journal snapshot: the globals
                // now describe exactly the frame that was just journaled.
                // end_frame() already incremented `frame_index`, so the
                // snapshot's own number (what *.mfs.done says) is one less.
                write_gstate(&saved, frame_index.saturating_sub(1));
            }
        }
        self.frame_active = false;
    }
}

/// Hard caps for game-supplied draw arrays.  Retail draw calls are far below
/// these; exceeding them means a corrupted/mis-called ABI and must never turn
/// into a giant allocation or an out-of-range GPU submission.
const MAX_VERTEX_READ: usize = 1 << 20;
const MAX_INDEX_READ: usize = 1 << 22;
/// Largest accepted primitive count for fan/strip/mesh helpers.
const MAX_DRAW_COUNT: u32 = 1 << 20;

#[cfg(windows)]
#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut std::ffi::c_void,
    allocation_base: *mut std::ffi::c_void,
    allocation_protect: u32,
    region_size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn VirtualQuery(
        address: *const std::ffi::c_void,
        buffer: *mut MemoryBasicInformation,
        length: usize,
    ) -> usize;
}

/// True when `[ptr, ptr+bytes)` is backed by committed, readable pages.
/// Used before dereferencing game-supplied vertex/index/sprite pointers.
thread_local! {
    /// Last committed readable region validated by VirtualQuery; hot draw
    /// paths read vertices from the same few heap pages, so this avoids a
    /// syscall per vertex while keeping the readability guarantee.
    static LAST_READABLE: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

fn readable_range(ptr: usize, bytes: usize) -> bool {
    if ptr == 0 || bytes == 0 {
        return false;
    }
    let Some(end) = ptr.checked_add(bytes) else {
        return false;
    };
    let cached = LAST_READABLE.with(|c| c.get());
    if ptr >= cached.0 && end <= cached.1 && cached.0 != 0 {
        return true;
    }
    #[cfg(windows)]
    unsafe {
        const MEM_COMMIT: u32 = 0x1000;
        const PAGE_NOACCESS: u32 = 0x01;
        const PAGE_GUARD: u32 = 0x100;
        // PAGE_READONLY|READWRITE|WRITECOPY|EXECUTE_READ|EXECUTE_READWRITE|
        // EXECUTE_WRITECOPY
        const READABLE: u32 = 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80;
        let mut address = ptr;
        while address < end {
            let mut mbi: MemoryBasicInformation = std::mem::zeroed();
            if VirtualQuery(
                address as *const std::ffi::c_void,
                &mut mbi,
                std::mem::size_of::<MemoryBasicInformation>(),
            ) == 0
            {
                return false;
            }
            if mbi.state != MEM_COMMIT
                || (mbi.protect & (PAGE_NOACCESS | PAGE_GUARD)) != 0
                || (mbi.protect & READABLE) == 0
            {
                return false;
            }
            let base = mbi.base_address as usize;
            let Some(region_end) = base.checked_add(mbi.region_size) else {
                return false;
            };
            if region_end <= address {
                return false;
            }
            LAST_READABLE.with(|c| c.set((base, region_end)));
            address = region_end;
        }
        true
    }
    #[cfg(not(windows))]
    {
        let _ = end;
        true
    }
}

/// Frame-exact game globals blob (`NFS4GST1`, see
/// `crates/nfs4-memory/src/gstate.rs`) written next to an NFS4MEMJ snapshot.
/// The copied span contains every semantic symbol of
/// `docs/memory_symbols.yaml` (racers, camera pose, race clock, HUD scales).
/// Snapshot dumps are taken after RenderDoc writes its .rdc, so without this
/// sidecar the extracted game state is a few frames later than the journal.
#[cfg(all(windows, target_arch = "x86"))]
const GSTATE_SPAN_START: usize = 0x005B_0000;
#[cfg(all(windows, target_arch = "x86"))]
const GSTATE_SPAN_END: usize = 0x009E_DAE0;
#[cfg(all(windows, target_arch = "x86"))]
const GSTATE_HEADER_LEN: usize = 32;

fn write_gstate(next_to: &std::path::Path, frame_index: u64) {
    #[cfg(all(windows, target_arch = "x86"))]
    {
        const MAGIC: &[u8; 8] = b"NFS4GST1";
        let base = crate::patches::game_module_base();
        if base == 0 {
            return;
        }
        let Some(runtime_start) = base.checked_add(GSTATE_SPAN_START - 0x0040_0000) else {
            return;
        };
        let len = GSTATE_SPAN_END - GSTATE_SPAN_START;
        if !readable_range(runtime_start, len) {
            crate::log_line(
                "gstate: globals span is not fully readable; no .gstate sidecar written"
                    .to_string(),
            );
            return;
        }
        let mut out = Vec::with_capacity(GSTATE_HEADER_LEN + len);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(base as u32).to_le_bytes());
        out.extend_from_slice(&(runtime_start as u32).to_le_bytes());
        out.extend_from_slice(&(len as u32).to_le_bytes());
        out.extend_from_slice(&frame_index.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        // SAFETY: readable_range() just verified the whole span is committed
        // and readable in this process.
        out.extend_from_slice(unsafe {
            std::slice::from_raw_parts(runtime_start as *const u8, len)
        });
        let mut path = next_to.as_os_str().to_os_string();
        path.push(".gstate");
        match std::fs::write(&path, &out) {
            Ok(()) => crate::log_line(format!(
                "gstate: wrote {} ({} bytes, frame {frame_index}, module base {base:#x})",
                std::path::Path::new(&path).display(),
                out.len()
            )),
            Err(e) => crate::log_line(format!("gstate: write failed: {e}")),
        }
    }
    #[cfg(not(all(windows, target_arch = "x86")))]
    {
        let _ = (next_to, frame_index);
    }
}

fn read_vertices(ptr: usize, count: usize) -> Vec<Rvx> {
    if ptr == 0 || count == 0 || count > MAX_VERTEX_READ || ptr % std::mem::align_of::<Rvx>() != 0 {
        return Vec::new();
    }
    let Some(bytes) = count.checked_mul(std::mem::size_of::<Rvx>()) else {
        return Vec::new();
    };
    if !readable_range(ptr, bytes) {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const Rvx, count).to_vec() }
}

/// Read one vertex without allocating; used by the hot drawtri/drawquad paths.
fn read_one_vertex(ptr: usize) -> Option<Rvx> {
    if ptr == 0
        || ptr % std::mem::align_of::<Rvx>() != 0
        || !readable_range(ptr, std::mem::size_of::<Rvx>())
    {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(ptr as *const Rvx) })
}

fn read_indices(ptr: usize, count: usize) -> Vec<u32> {
    if ptr == 0 || count == 0 || count > MAX_INDEX_READ || ptr % 4 != 0 {
        return Vec::new();
    }
    let Some(bytes) = count.checked_mul(4) else {
        return Vec::new();
    };
    if !readable_range(ptr, bytes) {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const u32, count).to_vec() }
}

fn indices_for_indexed(ptr: usize, count: usize, verts: usize) -> Option<(Vec<Rvx>, Vec<u32>)> {
    if count > MAX_INDEX_READ {
        return None;
    }
    let idx = read_indices(ptr, count);
    if idx.is_empty() {
        return None;
    }
    let max = idx.iter().copied().max().unwrap_or(0) as usize;
    if max >= MAX_VERTEX_READ - 1 {
        return None;
    }
    let v = read_vertices(verts, max + 1);
    if v.len() != max + 1 {
        return None;
    }
    Some((v, idx))
}

pub fn window(index: u32) -> u32 {
    let target = if index > 0x1000 && crate::win32::is_window(index as isize) {
        index as isize
    } else {
        0
    };
    if target != 0 {
        TARGET_HWND.store(target, std::sync::atomic::Ordering::Relaxed);
        GPU.with(|g| {
            let mut guard = match g.try_borrow_mut() {
                Ok(v) => v,
                Err(_) => return,
            };
            let Some(gpu) = guard.as_mut() else {
                return;
            };
            if gpu.hwnd == target {
                return;
            }
            if gpu.frame_active {
                PENDING_HWND.store(target, std::sync::atomic::Ordering::Relaxed);
                crate::log_line(format!(
                    "gpu: HWND change to {target:#x} deferred until next frame"
                ));
                return;
            }
            crate::win32::apply_window_mode(target);
            let Some((cw, ch)) = crate::win32::client_size_of(target) else {
                return;
            };
            match unsafe {
                gpu.driver
                    .renderer_mut()
                    .replace_win32_window(target, cw, ch)
            } {
                Ok(()) => {
                    gpu.hwnd = target;
                    gpu.update_layout();
                    crate::win32::enable_alt_tab(target);
                    crate::log_line(format!(
                        "gpu: HWND captured/changed -> {target:#x} (surface rebuilt, textures preserved)"
                    ));
                }
                Err(e) => {
                    crate::log_line(format!("gpu: HWND {target:#x} surface replace failed: {e:#}"));
                }
            }
        });
    }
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

fn load_debug() -> bool {
    static B: OnceLock<bool> = OnceLock::new();
    *B.get_or_init(|| std::env::var_os("THRASH_LOAD_DEBUG").is_some())
}

fn input_debug_env() -> bool {
    static B: OnceLock<bool> = OnceLock::new();
    *B.get_or_init(|| std::env::var_os("THRASH_INPUT_DEBUG").is_some())
}

fn frame_stats_env() -> bool {
    static B: OnceLock<bool> = OnceLock::new();
    *B.get_or_init(|| std::env::var_os("THRASH_FRAME_STATS").is_some())
}

/// Diagnostic A/B switch: keep the HUD in the main pass (no split overlay).
fn no_overlay_env() -> bool {
    static B: OnceLock<bool> = OnceLock::new();
    *B.get_or_init(|| std::env::var_os("THRASH_NO_OVERLAY").is_some())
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
        {
            static LC: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = LC.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 10 {
                crate::diag_line(format!(
                    "diag: loadcard keep #{n} freeze={} mode={}x{}",
                    freeze.is_some(),
                    gpu.mode_w,
                    gpu.mode_h
                ));
            }
        }
        if freeze.is_none() {
            // No card captured yet: snapshot this frame (the game draws the
            // card here) and use it as the background of the following frames.
            gpu.driver.renderer_mut().request_freeze();
        }
        gpu.clear();
        if let Some(tex) = freeze {
            let (sw, sh) = gpu.driver.extent();
            let stretch = FRONTEND_STRETCH_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
            let (_, _, w, h) = layout_rect(gpu.mode_w.max(1), gpu.mode_h.max(1), sw, sh, stretch);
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
                    .draw_movie(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4])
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
        crate::diag_line(format!(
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

/// Service a queued 2x2 compatibility readback from the persistent frame copy
/// image (retail 0x1003D590 -> 0x1002B880 at present; the captured 16 bytes
/// become xmmword_11097118 once the frame fence has completed).
fn service_readrect_2x2(gpu: &mut Gpu) {
    let Some((lx, ly)) = gpu.readrect_2x2_pending.take() else {
        return;
    };
    let (mw, mh) = (gpu.mode_w, gpu.mode_h);
    if mw == 0 || mh == 0 || lx + 2 > mw || ly + 2 > mh {
        return;
    }
    let (rx, ry, rw, rh, _, _) = layout(&gpu.driver, mw, mh);
    if rw == 0 || rh == 0 {
        return;
    }
    let mut coords = [(0u32, 0u32); 4];
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    for row in 0..2u32 {
        for col in 0..2u32 {
            let sx = rx + (((lx + col) as u64 * rw as u64) / mw as u64) as u32;
            let sy = ry + (((ly + row) as u64 * rh as u64) / mh as u64) as u32;
            coords[(row * 2 + col) as usize] = (sx, sy);
            min_x = min_x.min(sx);
            min_y = min_y.min(sy);
            max_x = max_x.max(sx);
            max_y = max_y.max(sy);
        }
    }
    let wx = max_x - min_x + 1;
    let wy = max_y - min_y + 1;
    let Some((region, rw_out, _rh_out)) = gpu
        .driver
        .renderer_mut()
        .read_frame_region_bgra(min_x, min_y, wx, wy)
    else {
        return;
    };
    if rw_out != wx {
        return;
    }
    let mut out = [0u8; 16];
    for (i, &(sx, sy)) in coords.iter().enumerate() {
        let off = (((sy - min_y) * wx + (sx - min_x)) * 4) as usize;
        if off + 4 <= region.len() {
            out[i * 4..i * 4 + 4].copy_from_slice(&region[off..off + 4]);
        }
    }
    gpu.readrect_2x2_cache = Some(out);
}

/// Retail `THRASH_flushwindow` calls sub_100362A0 (batch flush) which clears
/// the live colour-key flag byte_11095B27 after drawing the pending batch.
pub fn clear_live_state706() {
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.driver.clear_live_state706();
            }
        }
    });
}

pub fn pageflip() -> bool {
    if !ensure() {
        return false;
    }
    if frame_stats_env() {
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
                        crate::diag_line("diag: load phase end (scene)");
                    }
                }
                let active = gpu.frame_active;
                let n = PRESENT_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if load_debug()
                    && (n < 8 || n % 60 == 0 || draws == 0)
                {
                    crate::log_line(format!(
                        "gpu: present #{n} draws={draws} frame_active={active}"
                    ));
                }
                gpu.present();
                if LOAD_PHASE.load(std::sync::atomic::Ordering::Relaxed) {
                    static LF: std::sync::atomic::AtomicU32 =
                        std::sync::atomic::AtomicU32::new(0);
                    let k = LF.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if k < 80 {
                        let (att, best, dc, has) =
                            gpu.driver.renderer().freeze_debug();
                        crate::diag_line(format!(
                            "diag: loadframe #{k} draws={draws} freeze_attempts={att} best={best} dc={dc} tex={has}"
                        ));
                    }
                }
                                clear_pageflip_pending();
                service_readrect_2x2(gpu);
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
/// Retail 0x10029270 draws the fixed 640x480 CPU surface as the logical-space
/// quad (0,0)-(640,480).  byte_11095B34/byte_11095B17 are 0 for the whole
/// retail build (0x10020D20 only clears them and 0x10029270 only copies
/// `B34 && B17 && surface==640x480 && logical>640x480` back into them), so the
/// 4:3-centered B34 canvas branch is dead; the quad uses the ordinary
/// logical-to-viewport mapping and fills the logical viewport at 640x480.
fn movie_canvas_rect(_src_w: u32, _src_h: u32, _mode_w: u32, _mode_h: u32) -> (f32, f32, f32, f32) {
    // Retail 0x10029270 passes the static CPU-surface size (640x480 from
    // 0x1008C5D0/D4) as the logical quad extent; it is not clipped to the
    // current logical mode.
    (0.0, 0.0, 640.0, 480.0)
}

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
        if crate::win32::window_iconic(gpu.hwnd) {
            return false;
        }
        // Retail 0x10029270 calls 0x100370C0 first: an in-progress frame is
        // completed and presented before the movie CPU surface begins its own
        // frame.
        if gpu.frame_active {
            gpu.present();
        }
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for px in bgra.chunks_exact(4) {
            rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
        }
        // Renderer-level present: no THRASH game state is touched at all, so
        // the game's blend/depth/alpha settings for the following frames can
        // never be affected by movie playback.
        if gpu.movie_size != (width, height) {
            gpu.movie_tex = None;
        }
        if gpu.movie_tex.is_none() {
            let renderer = gpu.driver.renderer_mut();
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
        {
            let renderer = gpu.driver.renderer_mut();
            if let Err(e) = renderer.update_texture(tex, width, height, &rgba) {
                crate::log_line(format!("gpu: movie texture update failed: {e:#}"));
                gpu.movie_tex = None;
                return false;
            }
        }
        let ok = match gpu.driver.begin_frame() {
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
        // it).  Use the same 0x10029BB0 area rule as the world pass: wide
        // logical modes fill the physical surface; 4:3 modes stay centered.
        let (vw_all, vh_all) = gpu.driver.extent();
        let (mode_w, mode_h) = (gpu.mode_w.max(1), gpu.mode_h.max(1));
        let stretch = FRONTEND_STRETCH_ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
        let (vx, vy, vw, vh) = layout_rect(mode_w, mode_h, vw_all, vh_all, stretch);
        gpu.driver.set_logical_rect(vx, vy, vw.max(1), vh.max(1));
        let (cx, cy, cw, ch) = movie_canvas_rect(width, height, mode_w, mode_h);
        let (sx, sy) = (vw as f32 / mode_w as f32, vh as f32 / mode_h as f32);
        let (dx, dy, dw, dh) = (cx * sx, cy * sy, cw * sx, ch * sy);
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
        if let Err(e) =
            gpu.driver
                .renderer_mut()
                .draw_movie(&verts, &[0, 1, 2, 0, 2, 3], tex, [1.0; 4])
        {
            crate::log_line(format!("gpu: movie draw failed: {e:#}"));
        }
        if let Err(e) = gpu.driver.end_frame() {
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

pub fn request_swapchain_recreate() {
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.driver.renderer_mut().request_swapchain_recreate();
            }
        }
    });
}

pub fn set_videomode(w: u32, h: u32) {
    // Retail 0x10020D20 calls the abort helper 0x100370C0 on both the
    // MODE_REUSE and the rebuild path; an in-progress frame is completed and
    // presented before the mode/layout transition.
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                if gpu.frame_active {
                    crate::log_line("[VULKAN] Completing in-progress frame for safe transition.");
                    gpu.present();
                }
            }
        }
    });
    // Retail 0x10020D20 resets the QPC pacing baselines (qword_110A5150 /
    // qword_110CF758) and the frame baselines on every setvideomode, so the
    // new mode starts a fresh pacing phase.
    GPU.with(|g| {
        if let Ok(mut guard) = g.try_borrow_mut() {
            if let Some(gpu) = guard.as_mut() {
                gpu.driver.renderer_mut().reset_pacing();
            }
        }
    });
    if w * h > 640 * 480 {
        crate::diag_line(format!("diag: load phase begin ({w}x{h})"));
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
            // Finish any frame whose command buffer may still reference the
            // textures/descriptors that reset_textures destroys.  The renderer
            // only waits for submitted work; an open recording frame must be
            // presented first (Vulkan requires render passes to be closed
            // before command buffers are submitted/ended).
            if gpu.frame_active {
                gpu.present();
            }
            gpu.driver.reset_textures();
            gpu.driver.set_texture(None);
            gpu.textures.clear();
            // Retail treset sets dword_1008F87C = 4096; the next talloc
            // pre-increments it back to 4097.
            gpu.next_handle = 4097;
            gpu.current_handle = 0;
            gpu.movie_tex = None;
            gpu.movie_size = (0, 0);
            gpu.readrect_2x2_cache = None;
            gpu.readrect_2x2_pending = None;
        }
    });
    true
}

pub fn tfree(handle: u32) -> bool {
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if gpu.frame_active {
                gpu.present();
            }
            if let Some(info) = gpu.textures.remove(&handle) {
                gpu.driver.free_texture(info.tex);
            }
            if gpu.current_handle == handle {
                gpu.driver.set_texture(None);
                gpu.current_handle = 0;
            }
        }
    });
    true
}

fn rvx_to_geom(v: Rvx) -> crate::overlay::GeomVertex {
    crate::overlay::GeomVertex {
        x: v.x,
        y: v.y,
        z: v.z,
        rhw: v.rhw,
        color: v.color,
        specular: v.specular,
        u: v.u,
        v: v.v,
    }
}

fn geom_to_rvx(g: crate::overlay::GeomVertex) -> Rvx {
    Rvx {
        x: g.x,
        y: g.y,
        z: g.z,
        rhw: g.rhw,
        color: g.color,
        specular: g.specular,
        u: g.u,
        v: g.v,
    }
}

fn scale_geom4(v: &mut [crate::overlay::GeomVertex; 4], cx: f64, cy: f64, scale: f64) {
    for p in v.iter_mut() {
        p.x = (((p.x as f64) - cx) * scale + cx) as f32;
        p.y = (((p.y as f64) - cy) * scale + cy) as f32;
    }
}

/// Retail `0x1003B640` fallback branch (after `0x10039380`/`0x10039D20`/
/// `0x1003A560` fail): when widescreen is on, no HUD request (B24) / movie
/// canvas (B34) is active, alpha blending is on with preset 1, depth test is
/// off or depth write is on, and the current texture slot is at most 16x32,
/// scale all four vertices around their bbox center by `ws.scale_h` when the
/// quad is small (`<= 64x64`), has positive extent and all RHW values are
/// below 0.99.
fn overlay_fallback_3b640(
    geom: &mut [crate::overlay::GeomVertex; 4],
    gate: &crate::overlay::OverlayGate,
    ws: &crate::overlay::WidescreenInfo,
    hud_request: bool,
    depth_write: bool,
    movie_canvas: bool,
) {
    if !(gate.widescreen
        && !hud_request
        && !movie_canvas
        && gate.alpha_blend
        && gate.blend_preset == 1
        && (!gate.depth_test || depth_write))
    {
        return;
    }
    if gate.texture_w == 0 || gate.texture_h == 0 || gate.texture_w > 0x10 || gate.texture_h > 0x20
    {
        return;
    }
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut max_rhw = f32::NEG_INFINITY;
    for v in geom.iter() {
        if !v.x.is_finite() || !v.y.is_finite() || !v.rhw.is_finite() || v.rhw <= 0.000001 {
            return;
        }
        min_x = min_x.min(v.x);
        max_x = max_x.max(v.x);
        min_y = min_y.min(v.y);
        max_y = max_y.max(v.y);
        max_rhw = max_rhw.max(v.rhw);
    }
    if !(max_rhw < 0.99) {
        return;
    }
    let width = max_x - min_x;
    let height = max_y - min_y;
    if !(width > 0.0 && height > 0.0 && width <= 64.0 && height <= 64.0) {
        return;
    }
    let scale_h = ws.scale_h;
    if !(scale_h > 1.001) {
        return;
    }
    let cx = (max_x as f64 + min_x as f64) * 0.5;
    let cy = (max_y as f64 + min_y as f64) * 0.5;
    for v in geom.iter_mut() {
        v.x = ((v.x as f64 - cx) * scale_h + cx) as f32;
        v.y = ((v.y as f64 - cy) * scale_h + cy) as f32;
    }
}

/// Apply the retail `0x1003B640` return-address geometry branches to one
/// quad before the normal screen-space expansion.  Returns None when
/// `0x1003B160` rejects the clipped quad (retail skips the draw) and
/// Some(overlay_flag) otherwise.
fn overlay_quad_vertices(
    gpu: &mut Gpu,
    verts: &mut [Rvx; 4],
    caller: u32,
    a7: u32,
) -> Option<bool> {
    let special = caller == crate::overlay::CALLER_DRAWQUAD_HUD
        || (caller == crate::overlay::CALLER_DRAWQUADMESH_TEXT
            && a7 == crate::overlay::A7_MAP_TEXT_MARKER)
        || crate::overlay::is_widescreen_special(caller);
    let gate = if special {
        gpu.overlay_gate()
    } else {
        gpu.overlay_gate_basic()
    };
    let ws = gpu.overlay_ws();
    let mut overlay_flag = false;
    let mut geom = [
        rvx_to_geom(verts[0]),
        rvx_to_geom(verts[1]),
        rvx_to_geom(verts[2]),
        rvx_to_geom(verts[3]),
    ];
    let mut handled = false;
    if caller == crate::overlay::CALLER_DRAWQUAD_HUD {
        if let Some(out) = crate::overlay::overlay_39380(&geom, &gate, &ws, &mut gpu.overlay_state)
        {
            overlay_flag = out.overlay;
            if !out.overlay && (out.scale - 1.0).abs() > 0.001 {
                scale_geom4(&mut geom, out.center_x, out.center_y, out.scale);
            }
            let box_cache = if out.overlay {
                gpu.overlay_state.box_8190
            } else {
                gpu.overlay_state.box_8158
            };
            if !crate::overlay::clip_3b160(&mut geom, &box_cache, gpu.overlay_state.frame) {
                return None;
            }
            handled = true;
        }
    } else if caller == crate::overlay::CALLER_DRAWQUADMESH_TEXT
        && a7 == crate::overlay::A7_MAP_TEXT_MARKER
    {
        if let Some(out) = crate::overlay::overlay_39d20(&geom, &gate, &ws, &mut gpu.overlay_state)
        {
            overlay_flag = out.overlay;
            if (out.scale - 1.0).abs() > 0.001 {
                scale_geom4(&mut geom, out.center_x, out.center_y, out.scale);
            }
            handled = true;
        }
    } else if crate::overlay::is_widescreen_special(caller) {
        if let Some(res) = crate::overlay::overlay_3a560(&geom, caller, &gate, &ws) {
            geom = res.vertices;
            handled = true;
        }
    }
    if !handled {
        let hud_request = HUD_REQUEST.load(std::sync::atomic::Ordering::Relaxed);
        let depth_write = gpu.driver.overlay_depth_write();
        overlay_fallback_3b640(
            &mut geom,
            &gate,
            &ws,
            hud_request,
            depth_write,
            gpu.movie_canvas,
        );
    }
    for i in 0..4 {
        verts[i] = geom_to_rvx(geom[i]);
    }
    Some(overlay_flag)
}

fn select_overlay_layer(gpu: &mut Gpu, overlay_flag: bool) {
    if gpu.driver.overlay_active() {
        let layer = if overlay_flag { 1 } else { 2 };
        gpu.switch_overlay_layer(layer);
    }
}

/// Flush the current same-layer quad run and switch the overlay layer in
/// retail draw order.  `0x1003B640` selects/switches layers after every quad,
/// so geometry preparation and layer switching stay interleaved per quad.
fn quad_run_switch(
    gpu: &mut Gpu,
    out_v: &mut Vec<Rvx>,
    idx: &mut Vec<u32>,
    run: &mut Option<u8>,
    layer: u8,
) {
    if *run == Some(layer) {
        return;
    }
    if !out_v.is_empty() {
        gpu.draw_mesh(out_v, idx);
        out_v.clear();
        idx.clear();
    }
    gpu.switch_overlay_layer(layer);
    *run = Some(layer);
}

fn quad_run_push(out_v: &mut Vec<Rvx>, idx: &mut Vec<u32>, quad: &[Rvx; 4]) {
    let base = out_v.len() as u32;
    out_v.extend_from_slice(quad);
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn draw_quad(a: usize, b: usize, c: usize, d: usize) -> bool {
    draw_quad_caller(a, b, c, d, None)
}

pub fn draw_quad_caller(a: usize, b: usize, c: usize, d: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    let (Some(v0), Some(v1), Some(v2), Some(v3)) = (
        read_one_vertex(a),
        read_one_vertex(b),
        read_one_vertex(c),
        read_one_vertex(d),
    ) else {
        return false;
    };
    let v = [v0, v1, v2, v3];
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if load_debug() {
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
            let mut q = [v[0], v[1], v[2], v[3]];
            if let Some(overlay_flag) = overlay_quad_vertices(gpu, &mut q, caller32, 0) {
                select_overlay_layer(gpu, overlay_flag);
                gpu.draw_mesh(&q, &[0, 1, 2, 0, 2, 3]);
            }
        }
    });
    true
}

unsafe fn sprite_fields(obj: usize) -> (f32, f32, f32, f32) {
    let p = obj as *const f32;
    (
        p.add(0).read_unaligned(),
        p.add(1).read_unaligned(),
        p.add(6).read_unaligned(),
        p.add(7).read_unaligned(),
    )
}

/// Retail 0x1001E8E0 (`drawsprite@8`): expand the object's corner
/// (x, y, u, v at +0/+4/+24/+28) with the game vertex at `vertex` into an
/// axis-aligned textured quad. Colour/specular/z/rhw come from the vertex.
pub fn draw_sprite(obj: usize, vertex: usize) -> bool {
    draw_sprite_caller(obj, vertex, None)
}

pub fn draw_sprite_caller(obj: usize, vertex: usize, caller: Option<usize>) -> bool {
    if obj == 0 || !readable_range(obj, 32) {
        return false;
    }
    let Some(p) = read_one_vertex(vertex) else {
        return false;
    };
    let (x, y, u, vv) = unsafe { sprite_fields(obj) };
    let a = Rvx {
        x,
        y: p.y,
        u,
        v: p.v,
        ..p
    };
    let b = Rvx {
        x: p.x,
        y,
        u: p.u,
        v: vv,
        ..p
    };
    let q = Rvx {
        x,
        y,
        u,
        v: vv,
        ..p
    };
    let mut verts = [p, a, q, b];
    let indices = [0u32, 1, 2, 0, 2, 3];
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if let Some(overlay_flag) = overlay_quad_vertices(gpu, &mut verts, caller32, 0) {
                select_overlay_layer(gpu, overlay_flag);
                gpu.draw_mesh(&verts, &indices);
            }
        }
    });
    true
}

/// Retail 0x1001EA30 (`drawspritemesh@12`): each pair of indices selects an
/// object vertex and a second vertex; expand each pair like 0x1001E8E0.
pub fn draw_spritemesh(count: u32, verts: usize, indices: usize) -> bool {
    draw_spritemesh_caller(count, verts, indices, None)
}

pub fn draw_spritemesh_caller(
    count: u32,
    verts: usize,
    indices: usize,
    caller: Option<usize>,
) -> bool {
    if count == 0 || count > MAX_DRAW_COUNT / 2 || verts == 0 || indices == 0 {
        return false;
    }
    let Some(index_count) = (count as usize).checked_mul(2) else {
        return false;
    };
    let raw = read_indices(indices, index_count);
    if raw.len() != index_count {
        return false;
    }
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    let mut raw_quads: Vec<[Rvx; 4]> = Vec::with_capacity(count as usize);
    for pair in raw.chunks_exact(2) {
        let (i0, i1) = (pair[0] as usize, pair[1] as usize);
        if i0 >= MAX_VERTEX_READ || i1 >= MAX_VERTEX_READ {
            return false;
        }
        let obj = verts + i0 * std::mem::size_of::<Rvx>();
        let vertex = verts + i1 * std::mem::size_of::<Rvx>();
        if !readable_range(obj, 32) {
            return false;
        }
        let v = read_vertices(vertex, 1);
        let Some(&p) = v.first() else {
            return false;
        };
        let (x, y, u, vv) = unsafe { sprite_fields(obj) };
        raw_quads.push([
            p,
            Rvx {
                x,
                y: p.y,
                u,
                v: p.v,
                ..p
            },
            Rvx {
                x,
                y,
                u,
                v: vv,
                ..p
            },
            Rvx {
                x: p.x,
                y,
                u: p.u,
                v: vv,
                ..p
            },
        ]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            let mut out_v: Vec<Rvx> = Vec::new();
            let mut out_i: Vec<u32> = Vec::new();
            let mut run: Option<u8> = None;
            for mut quad in raw_quads {
                if let Some(overlay_flag) = overlay_quad_vertices(gpu, &mut quad, caller32, 0) {
                    if gpu.driver.overlay_active() {
                        let layer = if overlay_flag { 1 } else { 2 };
                        quad_run_switch(gpu, &mut out_v, &mut out_i, &mut run, layer);
                    }
                    quad_run_push(&mut out_v, &mut out_i, &quad);
                }
            }
            if !out_v.is_empty() {
                gpu.draw_mesh(&out_v, &out_i);
            }
        }
    });
    true
}

fn overlay_tri_vertices(gpu: &mut Gpu, verts: &mut [Rvx], caller: u32) -> bool {
    if caller == 0 || verts.is_empty() || !crate::overlay::is_widescreen_special(caller) {
        // Ordinary race geometry is drawn thousands of times per frame; do
        // not sample the native cursor / game map globals for callers that
        // 0x1003ABD0 would reject anyway.
        return false;
    }
    let gate = gpu.overlay_gate();
    let ws = gpu.overlay_ws();
    let geom: Vec<crate::overlay::GeomVertex> = verts.iter().copied().map(rvx_to_geom).collect();
    if let Some(res) = crate::overlay::overlay_3abd0(&geom, caller, &gate, &ws) {
        for (dst, src) in verts.iter_mut().zip(res.vertices.into_iter()) {
            *dst = geom_to_rvx(src);
        }
        true
    } else {
        false
    }
}

pub fn draw_tri(a: usize, b: usize, c: usize) -> bool {
    draw_tri_caller(a, b, c, None)
}

pub fn draw_tri_caller(a: usize, b: usize, c: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    let (Some(va), Some(vb), Some(vc)) =
        (read_one_vertex(a), read_one_vertex(b), read_one_vertex(c))
    else {
        return false;
    };
    let mut v = [va, vb, vc];
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if caller32 != 0 && crate::overlay::is_widescreen_special(caller32) {
                overlay_tri_vertices(gpu, &mut v, caller32);
            }
            gpu.draw_mesh(&v, &[0, 1, 2]);
        }
    });
    true
}

pub fn draw_trimesh(count: u32, verts: usize, indices: usize) -> bool {
    draw_trimesh_caller(count, verts, indices, None)
}

pub fn draw_trimesh_caller(
    count: u32,
    verts: usize,
    indices: usize,
    caller: Option<usize>,
) -> bool {
    if !ensure() {
        return false;
    }
    if count > MAX_DRAW_COUNT {
        return false;
    }
    // Retail _THRASH_drawtrimesh@12 (0x1001EC50) passes a zero return address
    // to 0x1003CAE0 (small batches) and count>=16 uses the 0x1003E910 fast
    // path; the caller is therefore not forwarded to 0x1003ABD0.
    let _ = caller;
    let Some(index_count) = (count as usize).checked_mul(3) else {
        return false;
    };
    let Some((v, idx)) = indices_for_indexed(indices, index_count, verts) else {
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
    draw_quadmesh_caller(count, verts, indices, None, 0)
}

pub fn draw_quadmesh_caller(
    count: u32,
    verts: usize,
    indices: usize,
    caller: Option<usize>,
    caller_ebp: usize,
) -> bool {
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    let mut marker_idx: Option<u32> = None;
    let mut a7 = 0u32;
    #[cfg(all(windows, target_arch = "x86"))]
    if caller32 == crate::overlay::CALLER_DRAWQUADMESH_TEXT {
        marker_idx = unsafe { crate::maptext::lookup_drawquadmesh_marker(caller32, caller_ebp) };
        if marker_idx.is_some() {
            a7 = crate::overlay::A7_MAP_TEXT_MARKER;
        }
    }
    let _ = caller_ebp;
    let result = (|| -> bool {
        if !ensure() {
            return false;
        }
        if count == 0 || count > MAX_DRAW_COUNT {
            return false;
        }
        let Some(index_count) = (count as usize).checked_mul(4) else {
            return false;
        };
        let raw = read_indices(indices, index_count);
        if raw.len() != index_count {
            return false;
        }
        let max = raw.iter().copied().max().unwrap_or(0) as usize;
        if max >= MAX_VERTEX_READ {
            return false;
        }
        let v = read_vertices(verts, max + 1);
        if v.len() != max + 1 {
            return false;
        }
        GPU.with(|g| {
            if let Some(gpu) = g.borrow_mut().as_mut() {
                let mut out_v: Vec<Rvx> = Vec::new();
                let mut out_i: Vec<u32> = Vec::new();
                let mut run: Option<u8> = None;
                for q in raw.chunks_exact(4) {
                    let idx = [q[0] as usize, q[1] as usize, q[2] as usize, q[3] as usize];
                    if idx.iter().any(|&i| i >= v.len()) {
                        continue;
                    }
                    let mut quad = [v[idx[0]], v[idx[1]], v[idx[2]], v[idx[3]]];
                    let Some(overlay_flag) = overlay_quad_vertices(gpu, &mut quad, caller32, a7)
                    else {
                        continue;
                    };
                    if gpu.driver.overlay_active() {
                        let layer = if overlay_flag { 1 } else { 2 };
                        quad_run_switch(gpu, &mut out_v, &mut out_i, &mut run, layer);
                    }
                    quad_run_push(&mut out_v, &mut out_i, &quad);
                }
                if !out_v.is_empty() {
                    gpu.draw_mesh(&out_v, &out_i);
                }
            }
        });
        true
    })();
    #[cfg(all(windows, target_arch = "x86"))]
    if let Some(idx) = marker_idx {
        crate::maptext::clear_marker(idx);
    }
    result
}

pub fn draw_trifan(count: u32, verts: usize) -> bool {
    draw_trifan_caller(count, verts, None)
}

pub fn draw_trifan_caller(count: u32, verts: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    if count > MAX_DRAW_COUNT {
        return false;
    }
    let Some(read_count) = (count as usize).checked_add(2) else {
        return false;
    };
    let mut v = read_vertices(verts, read_count);
    if v.is_empty() {
        return false;
    }
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if caller32 == 0 || !crate::overlay::is_widescreen_special(caller32) {
                let mut idx = Vec::with_capacity(count as usize * 3);
                for i in 1..=count {
                    idx.extend_from_slice(&[0, i, i + 1]);
                }
                gpu.draw_mesh(&v, &idx);
            } else if caller32 == crate::overlay::CALLER_TRIFAN_TRIG
                && count <= 5
                && overlay_tri_vertices(gpu, &mut v, caller32)
            {
                let mut idx = Vec::with_capacity(count as usize * 3);
                for i in 1..=count {
                    idx.extend_from_slice(&[0, i, i + 1]);
                }
                gpu.draw_mesh(&v, &idx);
            } else {
                let mut out_v = Vec::new();
                let mut idx = Vec::with_capacity(count as usize * 3);
                for i in 1..=count as usize {
                    if i + 1 >= v.len() {
                        break;
                    }
                    let mut tv = [v[0], v[i], v[i + 1]];
                    overlay_tri_vertices(gpu, &mut tv, caller32);
                    let base = out_v.len() as u32;
                    out_v.extend_from_slice(&tv);
                    idx.extend_from_slice(&[base, base + 1, base + 2]);
                }
                if !out_v.is_empty() {
                    gpu.draw_mesh(&out_v, &idx);
                }
            }
        }
    });
    true
}

pub fn draw_tristrip(count: u32, verts: usize) -> bool {
    draw_tristrip_caller(count, verts, None)
}

pub fn draw_tristrip_caller(count: u32, verts: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    if count > MAX_DRAW_COUNT {
        return false;
    }
    let Some(read_count) = (count as usize).checked_add(2) else {
        return false;
    };
    let v = read_vertices(verts, read_count);
    if v.is_empty() {
        return false;
    }
    // Retail _THRASH_drawtristrip@8 (0x1001ED00) passes a zero return address
    // to 0x1003CAE0/0x1003FC00; the caller never reaches 0x1003ABD0 and the
    // 0x457ED7 special case belongs to drawtrifan only.
    let _ = caller;
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            let mut idx = Vec::with_capacity(count as usize * 3);
            for i in 0..count {
                if i % 2 == 0 {
                    idx.extend_from_slice(&[i, i + 1, i + 2]);
                } else {
                    idx.extend_from_slice(&[i, i + 2, i + 1]);
                }
            }
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

/// Retail 0x100381E0 / 0x10039100 layer-1 routing: caller 0x4EC6D7 with
/// 0x10037F40 (widescreen && scale_h > 1.001) and a 0x100385C0 large
/// line-mesh bbox goes to layer 1; every other line goes to layer 2.
fn line_layer1_flag(gpu: &Gpu, caller32: u32, widescreen: bool, scale_h: f64) -> bool {
    caller32 == crate::overlay::CALLER_LINE_MESH_TACH
        && crate::overlay::is_line_special(caller32, widescreen, scale_h)
        && crate::overlay::line_bbox_large(
            &gpu.overlay_state.line_bbox,
            gpu.overlay_state.frame,
            gpu.mode_w,
            gpu.mode_h,
        )
}

pub fn draw_line(a: usize, b: usize) -> bool {
    draw_line_caller(a, b, None)
}

/// Retail 0x100381E0: default width 1.0, except callers 0x4545D8/0x4549AB
/// drawing yellow (low 24 bits 0x00FF00) lines in race widescreen with
/// logicalHeight/480 > 1.001, where width is multiplied by that scale.
pub fn draw_line_caller(a: usize, b: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    let (Some(va), Some(vb)) = (read_one_vertex(a), read_one_vertex(b)) else {
        return false;
    };
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    let widescreen = WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed);
    let (_, mh) = mode_size();
    let scale_h = if mh == 0 { 0.0 } else { mh as f64 / 480.0 };
    let width = crate::overlay::drawline_width_381e0(
        1.0, caller32, va.color, vb.color, widescreen, scale_h,
    );
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                if gpu.driver.overlay_active() {
                    let overlay_flag = line_layer1_flag(gpu, caller32, widescreen, scale_h);
                    let layer = if overlay_flag { 1 } else { 2 };
                    gpu.switch_overlay_layer(layer);
                }
                let _ = gpu.driver.draw_line_vertices(va, vb, width, [1.0; 4]);
            }
        }
    });
    true
}

pub fn draw_linestrip(count: u32, verts: usize) -> bool {
    draw_linestrip_caller(count, verts, None)
}

/// Retail sub_10039060(count, verts, retaddr): `count` is the number of
/// vertices; it draws count-1 segments (v[i] to v[i-1]).  For callers
/// 0x4DE8DF/0x4EC6D7 in Widescreen mode the line width is
/// logicalHeight/480 (0x10028B40 field +7) when >1.001.
pub fn draw_linestrip_caller(count: u32, verts: usize, caller: Option<usize>) -> bool {
    if !ensure() {
        return false;
    }
    if count > MAX_DRAW_COUNT {
        return false;
    }
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    let widescreen = WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed);
    let (_, mh) = mode_size();
    let scale_h = if mh == 0 { 0.0 } else { mh as f64 / 480.0 };
    let width = crate::overlay::line_strip_width(caller32, widescreen, scale_h);
    let v = read_vertices(verts, count as usize);
    if v.len() != count as usize {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                if gpu.driver.overlay_active() {
                    let overlay_flag = line_layer1_flag(gpu, caller32, widescreen, scale_h);
                    let layer = if overlay_flag { 1 } else { 2 };
                    gpu.switch_overlay_layer(layer);
                }
                for i in 1..count as usize {
                    if i < v.len() {
                        let _ = gpu
                            .driver
                            .draw_line_vertices(v[i], v[i - 1], width, [1.0; 4]);
                    }
                }
            }
        }
    });
    true
}

pub fn draw_linemesh(count: u32, verts: usize, indices: usize) -> bool {
    draw_linemesh_caller(count, verts, indices, None)
}

pub fn draw_linemesh_caller(
    count: u32,
    verts: usize,
    indices: usize,
    caller: Option<usize>,
) -> bool {
    if !ensure() {
        return false;
    }
    if count == 0 || count > MAX_DRAW_COUNT {
        return false;
    }
    let Some(index_count) = (count as usize).checked_mul(2) else {
        return false;
    };
    let raw = read_indices(indices, index_count);
    if raw.len() != index_count {
        return false;
    }
    let max = raw.iter().copied().max().unwrap_or(0) as usize;
    if max >= MAX_VERTEX_READ {
        return false;
    }
    let v = read_vertices(verts, max + 1);
    if v.len() != max + 1 {
        return false;
    }
    let caller32 = caller.map(|c| c as u32).unwrap_or(0);
    let widescreen = WIDESCREEN.load(std::sync::atomic::Ordering::Relaxed);
    let (_, mh) = mode_size();
    let scale_h = if mh == 0 { 0.0 } else { mh as f64 / 480.0 };
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                let mut grid_written = false;
                let geom: Vec<crate::overlay::GeomVertex> =
                    v.iter().copied().map(rvx_to_geom).collect();
                let idx: Vec<u32> = raw.iter().copied().collect();
                let _ = crate::overlay::line_bbox_38370(
                    count,
                    &geom,
                    &idx,
                    caller32,
                    widescreen,
                    scale_h,
                    gpu.overlay_state.frame,
                    &mut gpu.overlay_state.line_bbox,
                );
                if caller32 == crate::overlay::CALLER_LINE_STRIP_1 {
                    if let Some(mesh) = crate::overlay::line_mesh_38820(
                        count,
                        &geom,
                        &idx,
                        caller32,
                        widescreen,
                        scale_h,
                        gpu.mode_w,
                        gpu.mode_h,
                        gpu.overlay_state.frame,
                        &mut gpu.overlay_state,
                    ) {
                        // 0x10038820/0x10038E50: the 30% background flag
                        // (used_box_8190) selects layer 1; other grids go to
                        // layer 2 with the 0x10037F80(0x4DE8DF) width.
                        let layer = if mesh.used_box_8190 { 1 } else { 2 };
                        if gpu.driver.overlay_active() {
                            gpu.switch_overlay_layer(layer);
                        }
                        let line_width = crate::overlay::line_special_scale(
                            crate::overlay::CALLER_LINE_STRIP_1,
                            widescreen,
                            scale_h,
                        );
                        for line in mesh.lines {
                            let a = geom_to_rvx(line[0]);
                            let b = geom_to_rvx(line[1]);
                            let _ = gpu.driver.draw_line_vertices(a, b, line_width, [1.0; 4]);
                        }
                        if mesh.box_written {
                            grid_written = true;
                        }
                    }
                }
                if !grid_written {
                    if gpu.driver.overlay_active() {
                        let overlay_flag = line_layer1_flag(gpu, caller32, widescreen, scale_h);
                        let layer = if overlay_flag { 1 } else { 2 };
                        gpu.switch_overlay_layer(layer);
                    }
                    let width = crate::overlay::line_special_scale(caller32, widescreen, scale_h);
                    for pair in raw.chunks_exact(2) {
                        let a = pair[0] as usize;
                        let b = pair[1] as usize;
                        if a < v.len() && b < v.len() {
                            let _ = gpu.driver.draw_line_vertices(v[a], v[b], width, [1.0; 4]);
                        }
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
    // Retail sub_10031E10 checks for a non-null palette before the format
    // switch: every texture with a palette is treated as 8-bit indices into
    // 0xAARRGGBB palette entries.
    if !palette.is_null() {
        for i in 0..n {
            let idx = unsafe { *pixels.add(i) } as usize;
            let c = unsafe { *palette.add(idx) };
            out[i * 4] = ((c >> 16) & 0xFF) as u8;
            out[i * 4 + 1] = ((c >> 8) & 0xFF) as u8;
            out[i * 4 + 2] = (c & 0xFF) as u8;
            out[i * 4 + 3] = ((c >> 24) & 0xFF) as u8;
        }
        return out;
    }
    match fmt {
        // 1/2 without a palette: greyscale byte with opaque alpha
        // (sub_10031E10 cases 1 and 2).
        1 | 2 => {
            for i in 0..n {
                let v = unsafe { *pixels.add(i) };
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = 255;
            }
        }
        // 3 and 5 share the A1R5G5B5 conversion in retail (cases 3/5);
        // bit 15 is alpha.
        3 | 5 => {
            for i in 0..n {
                let v = rd16(pixels, i);
                let (r, g, b) = ((v >> 10) & 31, (v >> 5) & 31, v & 31);
                let a = if v & 0x8000 != 0 { 255 } else { 0 };
                out[i * 4] = expand5(r);
                out[i * 4 + 1] = expand5(g);
                out[i * 4 + 2] = expand5(b);
                out[i * 4 + 3] = a;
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
        7 => {
            for i in 0..n {
                let v = rd16(pixels, i);
                let a = (v >> 12) & 15;
                let (r, g, b) = ((v >> 8) & 15, (v >> 4) & 15, v & 15);
                out[i * 4] = expand4(r);
                out[i * 4 + 1] = expand4(g);
                out[i * 4 + 2] = expand4(b);
                out[i * 4 + 3] = expand4(a);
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
        9 => {
            for i in 0..n {
                let v = unsafe { *pixels.add(i) };
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = v;
            }
        }
        // The retail switch has no case for 4/11/unknown formats: they all
        // reach the 16-bit R5G6B5 conversion. (Reference docs call format 11
        // A1R5G5B5, but the retail driver routes it through this default.)
        _ => {
            for i in 0..n {
                let v = rd16(pixels, i);
                let (r, g, b) = ((v >> 11) & 31, (v >> 5) & 63, v & 31);
                out[i * 4] = expand5(r);
                out[i * 4 + 1] = expand6(g);
                out[i * 4 + 2] = expand5(b);
                out[i * 4 + 3] = 255;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::decode_texture;

    fn decode(fmt: u32, bytes: &[u8], palette: &[u32]) -> Vec<u8> {
        decode_texture(
            fmt,
            1,
            bytes.len() as u32
                / if fmt == 6 {
                    4
                } else if matches!(fmt, 3 | 4 | 5 | 7 | 11) {
                    2
                } else {
                    1
                },
            bytes.as_ptr(),
            if palette.is_empty() {
                std::ptr::null()
            } else {
                palette.as_ptr()
            },
        )
    }

    #[test]
    fn frontend_mode1_pacing_matches_sub_10007a70() {
        use super::effective_frame_limit;
        assert_eq!(effective_frame_limit(0, 1, false), 64);
        assert_eq!(effective_frame_limit(0, 1, true), 0);
        assert_eq!(effective_frame_limit(0, 44, false), 0);
        assert_eq!(effective_frame_limit(120, 1, false), 120);
    }

    #[test]
    fn retail_texture_formats_decode_like_sub_10031e10() {
        // format 3/5: A1R5G5B5, bit 15 is alpha
        assert_eq!(decode(3, &[0x00, 0x80], &[]), vec![0, 0, 0, 255]);
        assert_eq!(decode(3, &[0xff, 0x7f], &[]), vec![255, 255, 255, 0]);
        assert_eq!(decode(5, &[0x00, 0x80], &[]), vec![0, 0, 0, 255]);
        // format 4 (retail default): R5G6B5 opaque
        assert_eq!(decode(4, &[0x00, 0xf8], &[]), vec![255, 0, 0, 255]);
        // format 11 is also routed through the retail default R5G6B5 path
        assert_eq!(decode(11, &[0x00, 0x80], &[]), vec![132, 0, 0, 255]);
        // format 1/2 without palette: greyscale opaque
        assert_eq!(decode(1, &[0x12], &[]), vec![0x12, 0x12, 0x12, 255]);
        assert_eq!(decode(2, &[0x12], &[]), vec![0x12, 0x12, 0x12, 255]);
        // format 9: greyscale with alpha = byte
        assert_eq!(decode(9, &[0x12], &[]), vec![0x12, 0x12, 0x12, 0x12]);
        // a non-null palette takes precedence over the format switch
        assert_eq!(
            decode(6, &[0x01, 0, 0, 0], &[0xAABBCCDD, 0xFF112233]),
            vec![0x11, 0x22, 0x33, 0xFF]
        );
    }
}

#[cfg(test)]
mod movie_canvas_tests {
    use super::movie_canvas_rect;

    #[test]
    fn frontend_movie_canvas_matches_sub_10029270() {
        // byte_11095B34/11095B17 are constant 0 in the retail build, so the
        // 0x10028D50 4:3 canvas branch is dead; the quad uses the logical
        // (0,0)-(640,480) mapping on every logical size.
        assert_eq!(
            movie_canvas_rect(640, 480, 1920, 1080),
            (0.0, 0.0, 640.0, 480.0)
        );
        assert_eq!(
            movie_canvas_rect(640, 480, 1280, 720),
            (0.0, 0.0, 640.0, 480.0)
        );
        assert_eq!(
            movie_canvas_rect(640, 480, 640, 480),
            (0.0, 0.0, 640.0, 480.0)
        );
        // The 0x10029270 quad is the fixed 640x480 CPU surface, independent of
        // decoder frame size and logical mode.
        assert_eq!(
            movie_canvas_rect(320, 240, 1920, 1080),
            (0.0, 0.0, 640.0, 480.0)
        );
        assert_eq!(
            movie_canvas_rect(320, 240, 320, 240),
            (0.0, 0.0, 640.0, 480.0)
        );
    }
}

#[cfg(test)]
mod layout_tests {
    use super::layout_rect;

    #[test]
    fn wide_logical_mode_uses_full_surface_like_sub_10029bb0() {
        // Logical 16:9 on a non-16:9 client: retail returns the full surface.
        assert_eq!(layout_rect(1280, 720, 1024, 768, false), (0, 0, 1024, 768));
        // 4:3 logical mode keeps a centered 4:3 rectangle (pillarboxed).
        assert_eq!(layout_rect(640, 480, 1280, 720, false), (160, 0, 960, 720));
        // FrontEndStretch active overrides everything.
        assert_eq!(layout_rect(640, 480, 1280, 720, true), (0, 0, 1280, 720));
    }
}

#[cfg(test)]
mod load_slide_tests {
    use super::load_slide_stack;

    #[test]
    fn substack_scan_matches_retail_ranges() {
        let mut words = [0u32; 0x31];
        assert!(!load_slide_stack(0));
        assert!(!load_slide_stack(words.as_ptr() as usize));
        words[5] = 0x4E7A53;
        assert!(load_slide_stack(words.as_ptr() as usize));
        words[5] = 0x4F73B0 + 0x369;
        assert!(load_slide_stack(words.as_ptr() as usize));
        words[5] = 0x4E79AF;
        assert!(!load_slide_stack(words.as_ptr() as usize));
        words[0x30] = 0x4E79B0;
        assert!(load_slide_stack(words.as_ptr() as usize));
    }
}

#[cfg(test)]
mod overlay_fallback_tests {
    use super::overlay_fallback_3b640;
    use crate::overlay::{widescreen_info, GeomVertex, OverlayGate};

    fn gate() -> OverlayGate {
        OverlayGate {
            widescreen: true,
            alpha_blend: true,
            blend_preset: 1,
            alpha_test: false,
            state706: false,
            state21: false,
            depth_test: false,
            movie_canvas: false,
            logical_w: 640,
            logical_h: 480,
            texture_w: 8,
            texture_h: 16,
            texture_handle: 1,
            split_active: false,
            current_layer: 2,
            cursor_valid: false,
            cursor_x: 0,
            cursor_y: 0,
            map_offset_x: 7,
            map_offset_y: 1,
        }
    }

    fn quad() -> [GeomVertex; 4] {
        [
            GeomVertex::new(10.0, 20.0, 0.0, 0.5, 0.0, 0.0),
            GeomVertex::new(30.0, 20.0, 0.0, 0.5, 1.0, 0.0),
            GeomVertex::new(30.0, 40.0, 0.0, 0.5, 1.0, 1.0),
            GeomVertex::new(10.0, 40.0, 0.0, 0.5, 0.0, 1.0),
        ]
    }

    #[test]
    fn fallback_scales_small_quad_around_bbox_center() {
        let ws = widescreen_info(640, 480, 1280, 720, false, false, false);
        let mut vertices = quad();
        overlay_fallback_3b640(&mut vertices, &gate(), &ws, false, false, false);
        // scale_h = 480/480 = 1.0 -> no scaling.
        assert_eq!(vertices[0].x, 10.0);
        let ws = widescreen_info(1280, 720, 1280, 720, false, false, false);
        let mut vertices = quad();
        overlay_fallback_3b640(&mut vertices, &gate(), &ws, false, false, false);
        let scale = 720.0f32 / 480.0;
        assert!((vertices[0].x - (20.0 + (10.0 - 20.0) * scale)).abs() < 1e-4);
        assert!((vertices[0].y - (30.0 + (20.0 - 30.0) * scale)).abs() < 1e-4);
    }

    #[test]
    fn fallback_rejects_failed_gates() {
        let ws = widescreen_info(1280, 720, 1280, 720, false, false, false);
        for check in 0..5 {
            let mut g = gate();
            match check {
                0 => g.alpha_blend = false,
                1 => g.blend_preset = 0,
                2 => {
                    g.depth_test = true;
                }
                3 => g.texture_h = 33,
                _ => {}
            }
            let mut vertices = quad();
            overlay_fallback_3b640(&mut vertices, &g, &ws, check == 4, false, false);
            assert_eq!(vertices[0].x, 10.0, "check {check}");
        }
    }

    #[test]
    fn fallback_rejects_large_rhw_or_bbox() {
        let ws = widescreen_info(1280, 720, 1280, 720, false, false, false);
        let mut vertices = quad();
        vertices[0].rhw = 0.99;
        overlay_fallback_3b640(&mut vertices, &gate(), &ws, false, false, false);
        assert_eq!(vertices[0].x, 10.0);
        let mut vertices = quad();
        for v in vertices.iter_mut() {
            v.x *= 4.0;
        }
        overlay_fallback_3b640(&mut vertices, &gate(), &ws, false, false, false);
        assert!((vertices[0].x - 40.0).abs() < 1e-4);
    }
}
