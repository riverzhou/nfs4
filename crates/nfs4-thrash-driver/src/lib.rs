//! Our THRASH display driver.
//!
//! One core, two binaries:
//! * i686-pc-windows-msvc: `vulkana.dll` replacement, exact `_THRASH_*@N` exports
//!   for the retail `nfs4.exe`.
//! * x86_64-pc-windows-msvc: the same functions exported as `THRASH_*` for our
//!   own 64-bit engine (and as a Rust API through the `rlib`).
//!
//! The ABI surface and the retail descriptor are documented in
//! `docs/THRASH_API.md` / `docs/THRASH_DLL.md`.

#![allow(non_snake_case)]

#[cfg(all(windows, target_arch = "x86"))]
pub mod autorace;
#[cfg(all(windows, target_arch = "x86"))]
mod camera;
#[cfg(all(windows, target_arch = "x86"))]
mod fov;
#[cfg(windows)]
pub mod gpu;
#[cfg(all(windows, target_arch = "x86"))]
mod hud;
#[cfg(all(windows, target_arch = "x86"))]
pub mod mad;
#[cfg(all(windows, target_arch = "x86"))]
mod maptext;
pub mod overlay;
#[cfg(all(windows, target_arch = "x86"))]
pub mod patches;
pub mod pose;
#[cfg(all(windows, target_arch = "x86"))]
mod pose_hooks;
pub mod pose_runtime;
pub mod pose_vehicle;
#[cfg(all(windows, target_arch = "x86"))]
mod precontext;
#[allow(dead_code)]
pub mod replay;
#[cfg(windows)]
pub mod vehicle_hooks;
#[cfg(windows)]
pub mod win32;

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetModuleFileNameW(module: isize, filename: *mut u16, size: u32) -> u32;
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn ShowCursor(show: i32) -> i32;
    fn SetCursor(cursor: isize) -> isize;
    fn LoadCursorW(instance: isize, name: *const u16) -> isize;
}

fn force_cursor() {
    #[cfg(windows)]
    unsafe {
        // The game hides the system cursor for its own software cursor; our
        // Vulkan path does not draw that cursor (yet), so keep the arrow.
        ShowCursor(1);
        let arrow = LoadCursorW(0, 32512usize as *const u16);
        if arrow != 0 {
            SetCursor(arrow);
        }
    }
}

/// Compact per-second counter dump for the load/cutscene phase, enabled with
/// THRASH_LOAD_DEBUG=1.  Shows which presentation/state calls the game makes so
/// a black loading screen can be traced to a specific transition.
/// Draw counters for the GPU path (the CPU raster path has its own).
pub(crate) fn bump_draw(triangles: u32) {
    FRAME_DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    FRAME_TRIS.fetch_add(triangles, std::sync::atomic::Ordering::Relaxed);
}

static LOAD_DEBUG: OnceLock<bool> = OnceLock::new();
static LOAD_COUNTERS: Mutex<[(u32, u32); 8]> = Mutex::new([(0, 0); 8]);
pub(crate) fn load_phase(slot: usize, name: &str) {
    let enabled = *LOAD_DEBUG.get_or_init(|| std::env::var_os("THRASH_LOAD_DEBUG").is_some());
    if !enabled {
        return;
    }
    let now = std::time::Instant::now();
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    let t0 = START.get_or_init(|| now);
    let sec = now.duration_since(*t0).as_secs() as u32;
    if let Ok(mut c) = LOAD_COUNTERS.lock() {
        let cur = c[slot].1;
        if cur != sec {
            c[slot] = (0, sec);
        }
        c[slot].0 += 1;
        let n = c[slot].0;
        if n == 1 || n % 60 == 0 {
            let draws = FRAME_DRAWS.load(std::sync::atomic::Ordering::Relaxed);
            let tris = FRAME_TRIS.load(std::sync::atomic::Ordering::Relaxed);
            let (mw, mh) = gpu::mode_size();
            let (cw, ch) = win32::client_size().unwrap_or((0, 0));
            log_line(format!(
                "load: t={sec}s {name} x{n} draws={draws} tris={tris} mode={mw}x{mh} client={cw}x{ch}"
            ));
        }
    }
}

// Retail logging (0x10021E40/0x10021F80/0x10022360):
// - [Logging] LogLevel then [Misc] LogLevel (later wins);
// - the current binary opens `thrash_vulkan.log` (relative to the process
//   working directory) only when the value is exactly 1;
// - header `=== ThrashVulkan Log Started (LogLevel: %d) ===`;
// - INFO lines are filtered by a message-marker allowlist or ERROR/Failed/
//   failed; errors bypass the 2 MiB cap; duplicate consecutive messages are
//   collapsed with `[Last message repeated xN times]`.
struct LogState {
    file: Option<std::fs::File>,
    written: u64,
    cap: u64,
    exhausted: bool,
    unfiltered: bool,
    last: String,
    repeats: u64,
}

// Allowlist union from vulkana.dll off_100794C0/off_10079500.  The original
// uses two arrays for its two filters; we merge them for our INFO helper.
/// Retail byte_11098450 (Performance/Misc UncappedFPS), also exposed by
/// NFS4_GetFrameProbeStats flags.
static UNCAPPED_FPS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn uncapped_fps() -> bool {
    UNCAPPED_FPS.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(windows)]
pub(crate) fn widescreen_enabled() -> bool {
    gpu::widescreen_enabled()
}

#[cfg(not(windows))]
pub(crate) fn widescreen_enabled() -> bool {
    false
}
// Retail 0x10021E00 allowlist tables: off_10079500..("Unknown exception").
// The 16 strings in off_100794C0..off_10079500 are the internal-diagnostic
// deny list used by 0x10021F80, not part of the INFO allowlist.
const RETAIL_LOG_MARKERS: &[&str] = &[
    "[WINDOW] WindowMode=",
    "[WINDOW] Display selected:",
    "[WINDOW] Display ",
    "[WINDOW] Presentation mode:",
    "[WINDOW] Exclusive fullscreen",
    "[WINDOW] exclusive mode lost;",
    "[WINDOW] bounds=",
    "[QUALITY] anisotropic filtering=",
    "[QUALITY] MSAA=",
    "[DISPLAY] Widescreen:",
    "[DISPLAY] Main menu:",
    "[DISPLAY] RaceLayer=",
    "[MISC] FixedCarLOD:",
    "[MISC] FixedTrackLOD:",
    "[MISC] Movie fixes:",
    "[MISC] Frame rate:",
    "[VULKAN] Vulkan API ",
    "[VULKAN] Vulkan device ready.",
    "[VULKAN] Creating swapchain:",
    "[VULKAN] Vertex storage expanded to ",
    "[LIFECYCLE] rebuilding presentation chain",
    "[LIFECYCLE] presentation rebuild result=",
];

fn is_error_message(msg: &str) -> bool {
    msg.contains("ERROR") || msg.contains("Failed") || msg.contains("failed")
}

fn open_log(path: &str, unfiltered: bool, cap: u64) -> LogState {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .or_else(|_| OpenOptions::new().write(true).open("NUL"))
        .ok();
    let mut state = LogState {
        file,
        written: 0,
        cap,
        exhausted: false,
        unfiltered,
        last: String::new(),
        repeats: 0,
    };
    if let Some(f) = state.file.as_mut() {
        let header = "=== ThrashVulkan Log Started (LogLevel: 1) ===\n";
        if f.write_all(header.as_bytes()).is_ok() {
            state.written = header.len() as u64;
        }
    }
    state
}

fn init_log() -> LogState {
    // Development override: force logging (all messages, no marker filter).
    if let Ok(path) = std::env::var("NFS4_THRASH_LOG") {
        if !path.is_empty() {
            return open_log(&path, true, 16 * 1024 * 1024);
        }
    }
    let mut level = retail_ini_u32("Logging", "LogLevel", 0).unwrap_or(0);
    if let Some(v) = retail_ini_u32("Misc", "LogLevel", 0) {
        level = v;
    }
    // 0x10021E40: only exactly 1 opens the log; every other value is treated
    // as logging disabled.
    if level == 1 {
        open_log("thrash_vulkan.log", false, 2 * 1024 * 1024)
    } else {
        LogState {
            file: None,
            written: 0,
            cap: 0,
            exhausted: true,
            unfiltered: false,
            last: String::new(),
            repeats: 0,
        }
    }
}

fn log_line(msg: impl AsRef<str>) {
    let msg = msg.as_ref();
    log_emit(msg, is_error_message(msg));
}

/// True once the log file has been opened (fast guard for hot call sites so
/// setstate/settexture do not format Strings when logging is disabled).
pub(crate) fn log_active() -> bool {
    LOG_ACTIVE.load(std::sync::atomic::Ordering::Relaxed)
}

static LOG_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Low-volume diagnostics that must still be captured when the full THRASH
/// log is disabled (performance runs): writes to `THRASH_DIAG_LOG` if set,
/// otherwise falls back to the normal log.
pub(crate) fn diag_line(msg: impl AsRef<str>) {
    let msg = msg.as_ref();
    if let Some(path) = std::env::var_os("THRASH_DIAG_LOG") {
        use std::io::Write;
        static FILE: OnceLock<Mutex<Option<std::fs::File>>> = OnceLock::new();
        let file = FILE.get_or_init(|| {
            Mutex::new(
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(std::path::Path::new(&path))
                    .ok(),
            )
        });
        if let Ok(mut guard) = file.lock() {
            if let Some(file) = guard.as_mut() {
                let _ = writeln!(file, "{msg}");
                let _ = file.flush();
            }
        }
        return;
    }
    log_line(msg);
}

fn log_emit(msg: &str, error: bool) {
    static LOG: OnceLock<Mutex<LogState>> = OnceLock::new();
    let state = LOG.get_or_init(|| Mutex::new(init_log()));
    let Ok(mut state) = state.lock() else {
        return;
    };
    LOG_ACTIVE.store(state.file.is_some(), std::sync::atomic::Ordering::Relaxed);
    if state.file.is_none() {
        return;
    }
    if !state.unfiltered && !error && !RETAIL_LOG_MARKERS.iter().any(|marker| msg.contains(marker))
    {
        return;
    }
    let prefix = if error { "[ERROR]" } else { "[INFO]" };
    let line = format!("{prefix} {msg}");
    if line == state.last {
        state.repeats += 1;
        return;
    }
    let mut output = String::new();
    if state.repeats > 0 {
        output.push_str(&format!(
            "  [Last message repeated x{} times]\n",
            state.repeats
        ));
        state.repeats = 0;
        state.written += 40;
    }
    if !error {
        if state.exhausted {
            return;
        }
        let next = state.written + line.len() as u64 + 1;
        if next > state.cap {
            let cap_msg = format!(
                "[INFO] Log cap reached ({} MiB); further non-error messages are suppressed.\n",
                state.cap >> 20
            );
            if let Some(f) = state.file.as_mut() {
                let _ = f.write_all(cap_msg.as_bytes());
            }
            state.written += cap_msg.len() as u64;
            state.exhausted = true;
            return;
        }
    }
    output.push_str(&line);
    output.push('\n');
    if let Some(f) = state.file.as_mut() {
        let _ = f.write_all(output.as_bytes());
        state.written += output.len() as u64;
    }
    state.last = line;
}

/// Bridge nfs4-gfx `log::info/warn/error` records into the retail-compatible
/// driver log file.  Without this the renderer's Vulkan diagnostics (including
/// device-lost/surface-lost messages required by retail 0x10028410/0x1003D590)
/// were silently dropped because the driver process has no other log facade.
struct DriverGfxLogger;

impl log::Log for DriverGfxLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        let msg = format!("{}", record.args());
        if record.level() == log::Level::Error {
            log_emit(&msg, true);
        } else if record.level() <= log::Level::Info {
            log_line(&msg);
        }
    }

    fn flush(&self) {}
}

static DRIVER_GFX_LOGGER: DriverGfxLogger = DriverGfxLogger;

fn install_gfx_logger() {
    static ONCE: OnceLock<()> = OnceLock::new();
    if ONCE.set(()).is_ok() {
        let _ = log::set_logger(&DRIVER_GFX_LOGGER);
        log::set_max_level(log::LevelFilter::Info);
    }
}

/// Retail DllMain (0x1004566C/0x10021C80) logs an attach marker after
/// initializing the log when loaded into nfs4.exe.  Use a CRT initializer so
/// the marker is emitted once at DLL load; host executables without nfs4.exe
/// loaded skip it.
#[cfg(all(windows, target_arch = "x86"))]
extern "C" fn thrash_dll_attach_log() {
    let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
    if unsafe { GetModuleHandleW(name.as_ptr()) } == 0 {
        return;
    }
    log_line("THRASH DLL Attached natively.");
}

#[cfg(all(windows, target_arch = "x86"))]
#[used]
#[link_section = ".CRT$XCU"]
static THRASH_DLL_ATTACH_INIT: extern "C" fn() = thrash_dll_attach_log;

static DRAW_LOG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn dump_bgra(path: &str, pixels: &[u8], w: u32, h: u32) {
    let mut rgba = Vec::with_capacity(pixels.len());
    for p in pixels.chunks_exact(4) {
        rgba.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    let file = match std::fs::File::create(path) {
        Ok(f) => f,
        Err(_) => return,
    };
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    if let Ok(mut wr) = enc.write_header() {
        let _ = wr.write_image_data(&rgba);
        let _ = wr.finish();
    }
}

static FRAME_DRAWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static FRAME_TRIS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn log_draw(name: &str, count: u32) {
    let n = DRAW_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n < 8 || n % 1000 == 0 {
        log_line(format!("draw {name} #{n} count={count}"));
    }
}

// ---------------------------------------------------------------------------
// descriptor (RendererModuleDescriptor2, 208 bytes on 32-bit)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub bits: u32,
    pub format: u32,
    pub is_active: u32,
    pub unk: [u32; 5],
}

impl Mode {
    const fn zero() -> Self {
        Self {
            width: 0,
            height: 0,
            bits: 0,
            format: 0,
            is_active: 0,
            unk: [0; 5],
        }
    }
}

#[repr(C)]
pub struct Descriptor {
    pub signature: u32,
    pub size: i32,
    pub version: u32,
    pub caps: u32,
    pub min_texture_width: u32,
    pub max_texture_width: u32,
    pub multiple_texture_width: u32,
    pub min_texture_height: u32,
    pub max_texture_height: u32,
    pub multiple_texture_height: u32,
    pub clip_align: u32,
    pub texture_format_count: u32,
    pub texture_formats: usize,
    pub unknown_count: u32,
    pub unknowns: usize,
    pub mode_count: u32,
    pub modes: usize,
    pub max_simultaneous_textures: u32,
    pub unk7: i32,
    pub name: [u8; 32],
    pub subtype: u32,
    pub memory_size: u32,
    pub memory_type: u32,
    pub author: usize,
    pub dxv: u32,
    pub device_name: [u8; 80],
}

#[cfg(target_arch = "x86")]
const _: [(); 208] = [(); std::mem::size_of::<Descriptor>()];

fn descriptor() -> *const Descriptor {
    static PTR: OnceLock<usize> = OnceLock::new();
    let addr = *PTR.get_or_init(|| {
        // The retail table at 0x1008F120 has 45 populated entries: index 0 is
        // an all-zero dummy and indices 1..44 are the advertised modes
        // (descriptor ModeCount counts the 44 real modes, excluding dummy 0).
        let mut modes = vec![Mode::zero(); 45];
        // Exact retail vulkana.dll mode table (VA 0x1008F120, stride 40):
        // mode 0 is zero; mode 1 = 640x480 32-bit; mode 2 = 800x600 32-bit;
        // 32-bit modes 1..20; matching 16-bit modes 21..40; ultrawide 41..44.
        // The game's own UI filters out the 16-bit entries.
        const SPECS: [(u32, u32, u32, u32); 45] = [
            (0, 0, 0, 0),
            (640, 480, 32, 6),
            (800, 600, 32, 6),
            (1024, 768, 32, 6),
            (1280, 720, 32, 6),
            (1280, 960, 32, 6),
            (1280, 1024, 32, 6),
            (1366, 768, 32, 6),
            (1600, 900, 32, 6),
            (1600, 1200, 32, 6),
            (1920, 1080, 32, 6),
            (1920, 1200, 32, 6),
            (1920, 1440, 32, 6),
            (2560, 1080, 32, 6),
            (2560, 1440, 32, 6),
            (2560, 1600, 32, 6),
            (3440, 1440, 32, 6),
            (3456, 2160, 32, 6),
            (3840, 2160, 32, 6),
            (5120, 2880, 32, 6),
            (7680, 4320, 32, 6),
            (640, 480, 16, 4),
            (800, 600, 16, 4),
            (1024, 768, 16, 4),
            (1280, 720, 16, 4),
            (1280, 960, 16, 4),
            (1280, 1024, 16, 4),
            (1366, 768, 16, 4),
            (1600, 900, 16, 4),
            (1600, 1200, 16, 4),
            (1920, 1080, 16, 4),
            (1920, 1200, 16, 4),
            (1920, 1440, 16, 4),
            (2560, 1080, 16, 4),
            (2560, 1440, 16, 4),
            (2560, 1600, 16, 4),
            (3440, 1440, 16, 4),
            (3456, 2160, 16, 4),
            (3840, 2160, 16, 4),
            (5120, 2880, 16, 4),
            (7680, 4320, 16, 4),
            (3840, 1080, 32, 6),
            (5120, 1440, 32, 6),
            (3840, 1080, 16, 4),
            (5120, 1440, 16, 4),
        ];
        for (i, (w, h, bits, format)) in SPECS.iter().enumerate() {
            if i == 0 {
                // Retail mode 0 is an all-zero dummy entry.
                continue;
            }
            modes[i] = Mode {
                width: *w,
                height: *h,
                bits: *bits,
                format: *format,
                is_active: 1,
                // Retail static initializer has dword5=3, dword6=2; THRASH_about()
                // then sets dword6=3 for mode1..mode44.
                unk: [3, 3, 0, 0, 0],
            };
        }
        let modes = Box::leak(modes.into_boxed_slice());
        // Retail 0x10090180: 32 entries with 1, then 2 entries with 0.
        let mut format_states = [1u32; 34];
        format_states[32] = 0;
        format_states[33] = 0;
        let formats: &'static mut [u32] = Box::leak(format_states.into());
        let unknowns = Box::leak(vec![1u32; 10].into_boxed_slice());
        let mut name = [0u8; 32];
        name[..4].copy_from_slice(b"DX8 ");
        let d = Box::new(Descriptor {
            signature: 0x4433_4438,
            // Retail THRASH_about writes dword_110D829C = 208 regardless of
            // host pointer width; the x64 host struct is larger internally but
            // the descriptor contract field stays the retail constant.
            size: 208,
            version: 115,
            caps: 0x121,
            min_texture_width: 8,
            max_texture_width: 8192,
            multiple_texture_width: 1,
            min_texture_height: 8,
            max_texture_height: 8192,
            multiple_texture_height: 1,
            clip_align: 0,
            texture_format_count: 34,
            texture_formats: formats.as_ptr() as usize,
            unknown_count: 10,
            unknowns: unknowns.as_ptr() as usize,
            mode_count: 44,
            modes: modes.as_ptr() as usize,
            max_simultaneous_textures: 8,
            unk7: 0,
            name,
            subtype: 0,
            memory_size: 0x4000_0000,
            memory_type: 0,
            author: 0x4000_0000,
            dxv: 8,
            device_name: [0; 80],
        });
        Box::into_raw(d) as usize
    });
    addr as *const Descriptor
}

#[cfg(test)]
mod descriptor_tests {
    use super::*;

    #[test]
    fn descriptor_matches_retail_about_state() {
        let d = unsafe { &*descriptor() };
        assert_eq!(d.signature, 0x4433_4438);
        assert_eq!(d.size, 208);
        assert_eq!(d.version, 115);
        assert_eq!(d.caps, 0x121);
        assert_eq!(d.mode_count, 44);
        assert_eq!(d.texture_format_count, 34);
        assert_eq!(d.author, 0x4000_0000);
        let modes = unsafe { std::slice::from_raw_parts(d.modes as *const Mode, 45) };
        assert_eq!(modes[0].width, 0);
        assert_eq!(modes[0].height, 0);
        assert_eq!(modes[0].is_active, 0);
        assert_eq!(modes[0].unk, [0; 5]);
        assert_eq!(
            (modes[1].width, modes[1].height, modes[1].bits),
            (640, 480, 32)
        );
        assert_eq!(
            (
                modes[44].width,
                modes[44].height,
                modes[44].bits,
                modes[44].format
            ),
            (5120, 1440, 16, 4)
        );
        assert_eq!(modes[44].is_active, 1);
        assert_eq!(modes[44].unk[0], 3);
        assert_eq!(modes[44].unk[1], 3);
        let formats = unsafe { std::slice::from_raw_parts(d.texture_formats as *const u32, 34) };
        assert_eq!(&formats[..32], &[1u32; 32]);
        assert_eq!(&formats[32..], &[0, 0]);
        assert_eq!(d.min_texture_width, 8);
        assert_eq!(d.max_texture_width, 8192);
        assert_eq!(d.multiple_texture_width, 1);
        assert_eq!(d.min_texture_height, 8);
        assert_eq!(d.max_texture_height, 8192);
        assert_eq!(d.multiple_texture_height, 1);
        assert_eq!(d.clip_align, 0);
        assert_eq!(d.unknown_count, 10);
        let unknowns = unsafe { std::slice::from_raw_parts(d.unknowns as *const u32, 10) };
        assert_eq!(unknowns, &[1u32; 10]);
        assert_eq!(d.max_simultaneous_textures, 8);
        assert_eq!(d.unk7, 0);
        assert_eq!(&d.name[..4], b"DX8 ");
        assert_eq!(d.subtype, 0);
        assert_eq!(d.memory_size, 0x4000_0000);
        assert_eq!(d.memory_type, 0);
        assert_eq!(d.dxv, 8);
        assert_eq!(d.device_name, [0u8; 80]);
    }
}

// ---------------------------------------------------------------------------
// window lock / texture records
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct WindowLock {
    pub data: usize,
    pub stride: u32,
    pub format: i32,
    pub width: u32,
    pub height: u32,
}

struct Texture {
    width: u32,
    height: u32,
    format: u32,
    pixels: Vec<u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rvx {
    x: f32,
    y: f32,
    z: f32,
    rhw: f32,
    color: u32,
    specular: u32,
    u: f32,
    v: f32,
}

fn read_rvx(ptr: usize) -> Rvx {
    unsafe { std::ptr::read_unaligned(ptr as *const Rvx) }
}

fn sample(tex: &Texture, u: f32, v: f32) -> [f32; 4] {
    let w = tex.width.max(1);
    let h = tex.height.max(1);
    let mut x = (u * w as f32) as i32;
    let mut y = (v * h as f32) as i32;
    x = x.clamp(0, w as i32 - 1);
    y = y.clamp(0, h as i32 - 1);
    let off = ((y as u32 * w + x as u32) * 4) as usize;
    let p = &tex.pixels[off..off + 4];
    [
        p[2] as f32 / 255.0,
        p[1] as f32 / 255.0,
        p[0] as f32 / 255.0,
        p[3] as f32 / 255.0,
    ]
}

fn raster_tri(
    shadow: &mut [u8],
    depth: &mut [f32],
    width: u32,
    height: u32,
    tex: Option<&Texture>,
    a: Rvx,
    b: Rvx,
    c: Rvx,
) {
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if area.abs() < 0.0001 {
        return;
    }
    let minx = a.x.min(b.x).min(c.x).floor().max(0.0) as i32;
    let maxx = a.x.max(b.x).max(c.x).ceil().min(width as f32 - 1.0) as i32;
    let miny = a.y.min(b.y).min(c.y).floor().max(0.0) as i32;
    let maxy = a.y.max(b.y).max(c.y).ceil().min(height as f32 - 1.0) as i32;
    if maxx < minx || maxy < miny {
        return;
    }
    let ca = a.color;
    let cb = b.color;
    let cc = c.color;
    for y in miny..=maxy {
        for x in minx..=maxx {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = ((b.x - px) * (c.y - py) - (c.x - px) * (b.y - py)) / area;
            let w1 = ((c.x - px) * (a.y - py) - (a.x - px) * (c.y - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -0.0001 || w1 < -0.0001 || w2 < -0.0001 {
                continue;
            }
            let color = if ca == cb && cb == cc {
                ca
            } else {
                let r = ((ca >> 16) & 255) as f32 * w0
                    + ((cb >> 16) & 255) as f32 * w1
                    + ((cc >> 16) & 255) as f32 * w2;
                let g = ((ca >> 8) & 255) as f32 * w0
                    + ((cb >> 8) & 255) as f32 * w1
                    + ((cc >> 8) & 255) as f32 * w2;
                let bl = (ca & 255) as f32 * w0 + (cb & 255) as f32 * w1 + (cc & 255) as f32 * w2;
                let al = ((ca >> 24) & 255) as f32 * w0
                    + ((cb >> 24) & 255) as f32 * w1
                    + ((cc >> 24) & 255) as f32 * w2;
                ((al as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (bl as u32)
            };
            let z = a.z * w0 + b.z * w1 + c.z * w2;
            let di = (y as u32 * width + x as u32) as usize;
            if z > depth[di] + 0.00001 {
                continue;
            }
            depth[di] = z;
            let (mut tr, mut tg, mut tb, mut ta) = (1.0f32, 1.0f32, 1.0f32, 1.0f32);
            if let Some(t) = tex {
                let u = a.u * w0 + b.u * w1 + c.u * w2;
                let v = a.v * w0 + b.v * w1 + c.v * w2;
                let s = sample(t, u, v);
                tr = s[0];
                tg = s[1];
                tb = s[2];
                ta = s[3];
            }
            let cr = ((color >> 16) & 255) as f32 / 255.0;
            let cg = ((color >> 8) & 255) as f32 / 255.0;
            let cb2 = (color & 255) as f32 / 255.0;
            let calpha = ((color >> 24) & 255) as f32 / 255.0;
            let sr = tr * cr;
            let sg = tg * cg;
            let sb = tb * cb2;
            let sa = ta * calpha;
            let off = ((y as u32 * width + x as u32) * 4) as usize;
            let dst = &mut shadow[off..off + 4];
            let dr = dst[2] as f32 / 255.0;
            let dg = dst[1] as f32 / 255.0;
            let db = dst[0] as f32 / 255.0;
            let out = [
                ((sr * sa + dr * (1.0 - sa)) * 255.0) as u8,
                ((sg * sa + dg * (1.0 - sa)) * 255.0) as u8,
                ((sb * sa + db * (1.0 - sa)) * 255.0) as u8,
                255,
            ];
            dst[0] = out[2];
            dst[1] = out[1];
            dst[2] = out[0];
            dst[3] = 255;
        }
    }
}

fn draw_triangle(
    shadow: &mut [u8],
    depth: &mut [f32],
    w: u32,
    h: u32,
    tex: Option<&Texture>,
    a: Rvx,
    b: Rvx,
    c: Rvx,
) {
    raster_tri(shadow, depth, w, h, tex, a, b, c);
}

fn with_current_draw<R>(
    f: impl FnOnce(&mut [u8], &mut [f32], u32, u32, Option<&Texture>) -> R,
) -> R {
    let mut s = state().lock().unwrap();
    let width = s.width;
    let height = s.height;
    let State {
        shadows,
        depth,
        current_window,
        textures,
        current_texture,
        ..
    } = &mut *s;
    let shadow = &mut shadows[*current_window];
    let t = textures.get(current_texture);
    f(shadow, depth, width, height, t)
}

struct State {
    initialized: bool,
    version: u32,
    width: u32,
    height: u32,
    format: i32,
    bits: u32,
    shadows: Vec<Vec<u8>>,
    depth: Vec<f32>,
    locks: Vec<Option<Box<WindowLock>>>,
    current_window: usize,
    stretch: bool,
    window: u32,
    display: u32,
    states: HashMap<u32, u32>,
    textures: HashMap<u32, Texture>,
    next_texture: u32,
    current_texture: u32,
    clip: (u32, u32, u32, u32),
}

impl State {
    fn new() -> Self {
        let width = 640;
        let height = 480;
        Self {
            initialized: false,
            version: 0,
            width,
            height,
            format: 6,
            bits: 32,
            shadows: (0..4)
                .map(|_| vec![0u8; (width * height * 4) as usize])
                .collect(),
            depth: vec![1.0; (width * height) as usize],
            locks: (0..4).map(|_| None).collect(),
            current_window: 0,
            stretch: false,
            window: 0,
            display: 0,
            states: HashMap::new(),
            textures: HashMap::new(),
            next_texture: 4097,
            current_texture: 0,
            clip: (0, 0, width, height),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        for shadow in &mut self.shadows {
            shadow.resize((width * height * 4) as usize, 0);
        }
        self.depth.resize((width * height) as usize, 1.0);
        self.clip = (0, 0, width, height);
        for (i, lock) in self.locks.iter_mut().enumerate() {
            if let Some(lock) = lock {
                lock.data = self.shadows[i].as_mut_ptr() as usize;
                lock.stride = width * 4;
                lock.width = width;
                lock.height = height;
            }
        }
    }

    fn make_lock(&mut self) -> *mut WindowLock {
        let idx = self.current_window;
        let data = self.shadows[idx].as_mut_ptr() as usize;
        // Retail 0x10020D20 updates the locked-window descriptor:
        //   stride = width * (bits >> 3)
        //   format = bits==32 ? 6 : (bits==15 ? 3 : 4)
        // The internal shadow stays BGRA8 (used by the CPU fallback), but
        // the exported descriptor now matches retail's current video depth.
        let stride = if self.bits >= 8 {
            self.width * (self.bits >> 3)
        } else {
            self.width * 4
        };
        let width = self.width;
        let height = self.height;
        let format = if self.bits == 32 {
            6
        } else if self.bits == 15 {
            3
        } else {
            4
        };
        let lock = self.locks[idx].get_or_insert_with(|| {
            Box::new(WindowLock {
                data,
                stride,
                format,
                width,
                height,
            })
        });
        lock.data = data;
        lock.stride = stride;
        lock.width = width;
        lock.height = height;
        lock.format = format;
        &mut **lock as *mut WindowLock
    }
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::new()))
}

// ---------------------------------------------------------------------------
// Rust API (also used by the 64-bit host)
// ---------------------------------------------------------------------------

/// Retail sub_10001650/0x10001730: read `vulkan.ini` from the directory of
/// vulkana.dll, with the non-absolute `.\vulkan.ini` fallback.  Our own
/// 32-bit layout also keeps it under `<exe dir>/drivers/vulkan/vulkan.ini`,
/// so try that after the DLL directory.
fn retail_ini_text() -> Option<&'static str> {
    static TEXT: OnceLock<Option<String>> = OnceLock::new();
    TEXT.get_or_init(|| {
        let mut candidates: Vec<std::path::PathBuf> = Vec::new();
        #[cfg(windows)]
        {
            unsafe {
                let name: Vec<u16> = "vulkana.dll\0".encode_utf16().collect();
                let module = GetModuleHandleW(name.as_ptr());
                if module != 0 {
                    let mut buf = [0u16; 260];
                    let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32);
                    if n > 0 && (n as usize) < buf.len() {
                        let p =
                            std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]));
                        if let Some(dir) = p.parent() {
                            candidates.push(dir.join("vulkan.ini"));
                        }
                    }
                }
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("drivers").join("vulkan").join("vulkan.ini"));
            }
        }
        candidates.push(std::path::PathBuf::from("vulkan.ini"));
        for path in candidates {
            if let Ok(text) = std::fs::read_to_string(&path) {
                return Some(text);
            }
        }
        None
    })
    .as_deref()
}

/// Our own driver config is YAML (`vulkan.yaml`, same search order as the
/// retail `vulkan.ini`): flat two-level `section:` / `  Key: value` pairs,
/// `#` comments, optionally quoted scalar values.  It takes priority over the
/// legacy ini; the retail ini stays as a fallback.
fn retail_yaml_text() -> Option<&'static str> {
    static TEXT: OnceLock<Option<String>> = OnceLock::new();
    TEXT.get_or_init(|| {
        let mut candidates: Vec<std::path::PathBuf> = Vec::new();
        #[cfg(windows)]
        {
            unsafe {
                let name: Vec<u16> = "vulkana.dll ".encode_utf16().collect();
                let module = GetModuleHandleW(name.as_ptr());
                if module != 0 {
                    let mut buf = [0u16; 260];
                    let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32);
                    if n > 0 && (n as usize) < buf.len() {
                        let p =
                            std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]));
                        if let Some(dir) = p.parent() {
                            candidates.push(dir.join("vulkan.yaml"));
                        }
                    }
                }
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("drivers").join("vulkan").join("vulkan.yaml"));
            }
        }
        candidates.push(std::path::PathBuf::from("vulkan.yaml"));
        for path in candidates {
            if let Ok(text) = std::fs::read_to_string(&path) {
                return Some(text);
            }
        }
        None
    })
    .as_deref()
}

fn yaml_lookup(section: &str, key: &str) -> Option<String> {
    let text = retail_yaml_text()?;
    let mut current = String::new();
    for raw in text.lines() {
        let code = raw.split('#').next().unwrap_or("");
        let line = code.trim();
        if line.is_empty() {
            continue;
        }
        let indent = code.len() - code.trim_start().len();
        if indent == 0 {
            if let Some(name) = line.strip_suffix(':') {
                current = name.trim().to_ascii_lowercase();
            }
            continue;
        }
        if current != section.to_ascii_lowercase() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case(key) {
            let mut value = v.trim();
            if value.len() >= 2
                && ((value.starts_with('"') && value.ends_with('"'))
                    || (value.starts_with(char::from(39)) && value.ends_with(char::from(39))))
            {
                value = &value[1..value.len() - 1];
            }
            return Some(value.trim().to_string());
        }
    }
    None
}

fn ini_lookup(section: &str, key: &str) -> Option<String> {
    if let Some(v) = yaml_lookup(section, key) {
        return Some(v);
    }
    let text = retail_ini_text()?;
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw
            .split("//")
            .next()
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name.trim().to_ascii_lowercase();
            continue;
        }
        if current != section.to_ascii_lowercase() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case(key) {
            let mut value = v.trim();
            if value.len() >= 2
                && ((value.starts_with('"') && value.ends_with('"'))
                    || (value.starts_with('\'') && value.ends_with('\'')))
            {
                value = &value[1..value.len() - 1];
            }
            return Some(value.trim().to_string());
        }
    }
    None
}

/// Minimal `atoi`-style parse: optional sign and leading decimal digits.
fn ini_atoi(value: &str) -> Option<i64> {
    let t = value.trim_start();
    let (sign, rest) = if let Some(r) = t.strip_prefix('-') {
        (-1i64, r)
    } else if let Some(r) = t.strip_prefix('+') {
        (1, r)
    } else {
        (1, t)
    };
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<i64>().ok().map(|n| n * sign)
}

/// Read an integer from the retail driver ini.  Missing/invalid keys return
/// None (callers apply the retail default).
fn retail_ini_u32(section: &str, key: &str, _default: u32) -> Option<u32> {
    let value = ini_lookup(section, key)?;
    let n = ini_atoi(&value)?;
    if n >= 0 && n <= u32::MAX as i64 {
        Some(n as u32)
    } else {
        None
    }
}

fn retail_ini_bool(section: &str, key: &str, default: bool) -> bool {
    retail_ini_bool_opt(section, key).unwrap_or(default)
}

/// None when the key is absent; present-but-non-numeric counts as false
/// (retail atoi helper returns 0).
fn retail_ini_bool_opt(section: &str, key: &str) -> Option<bool> {
    let value = ini_lookup(section, key)?;
    Some(ini_atoi(&value).map(|n| n != 0).unwrap_or(false))
}

fn retail_ini_i32(section: &str, key: &str, default: i32) -> i32 {
    let Some(value) = ini_lookup(section, key) else {
        return default;
    };
    ini_atoi(&value)
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(default)
}

pub unsafe fn about() -> *const Descriptor {
    install_gfx_logger();
    {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4 {
            log_line("about");
        }
    }
    // Retail 0x1001B4A0 line 579: byte_110A516C =
    // GetEnvironmentVariableA("THRASH_FRAME_HASH_LOG") != 0.
    pose_runtime::set_frame_probe_enabled(std::env::var_os("THRASH_FRAME_HASH_LOG").is_some());
    static CONFIGURED: OnceLock<()> = OnceLock::new();
    if CONFIGURED.set(()).is_ok() {
        #[cfg(windows)]
        win32::ensure_dpi_aware();
        // Retail 0x1001B4A0: at the end of hook setup it overwrites
        // MailboxPresentation with UncappedFPS (byte_11098455 =
        // byte_11098450) and forces PresentWait off, so the swapchain present
        // mode preference is driven solely by Performance/Misc UncappedFPS.
        // Retail 0x1001B4A0: Performance/UncappedFPS then Misc/UncappedFPS
        // (if present, later value wins; absent Misc keeps Performance).
        let uncapped = retail_ini_bool_opt("Performance", "UncappedFPS").unwrap_or(false);
        let uncapped = retail_ini_bool_opt("Misc", "UncappedFPS").unwrap_or(uncapped);
        UNCAPPED_FPS.store(uncapped, std::sync::atomic::Ordering::Relaxed);
        #[cfg(windows)]
        nfs4_gfx::set_present_mode_mailbox(uncapped);
        log_line(format!("display: UncappedFPS={uncapped}"));
        // Retail 0x1001B4A0 reads Performance/FPSLimit then Misc/FPSLimit
        // (later value wins), clamps to 1..=10000 else 0, and logs "limited to
        // %u FPS" whenever nonzero (regardless of UncappedFPS).  It never reads
        // Graphics/FPSLimit or PhasePacedFPS for the limit.
        let mut fps_limit = retail_ini_u32("Performance", "FPSLimit", 0).unwrap_or(0);
        if let Some(v) = retail_ini_u32("Misc", "FPSLimit", 0) {
            fps_limit = v;
        }
        if !(1..=10000).contains(&fps_limit) {
            fps_limit = 0;
        }
        let limit = fps_limit;
        nfs4_gfx::set_frame_limit_fps(limit);
        #[cfg(windows)]
        gpu::set_fps_limit_config(fps_limit);
        let frontend_stretch = retail_ini_bool("Display", "FrontEndStretch", false);
        gpu::set_frontend_stretch(frontend_stretch);
        log_line(format!("display: FrontEndStretch={frontend_stretch}"));
        // Retail 0x10022FF0/0x10023340: WindowMode defaults to 3 (clamped
        // 0..4), Monitor=0 (automatic), WindowedWidth/Height 1280x720
        // (clamped 640..7680), WindowedX/Y -1 (centered).
        let window_mode = retail_ini_i32("Display", "WindowMode", 3).clamp(0, 4);
        let monitor = retail_ini_i32("Display", "Monitor", 0);
        let windowed_width = retail_ini_i32("Display", "WindowedWidth", 1280).clamp(640, 7680);
        let windowed_height = retail_ini_i32("Display", "WindowedHeight", 720).clamp(640, 7680);
        let windowed_x = retail_ini_i32("Display", "WindowedX", -1);
        let windowed_y = retail_ini_i32("Display", "WindowedY", -1);
        #[cfg(windows)]
        win32::set_window_config(
            window_mode,
            monitor,
            windowed_width,
            windowed_height,
            windowed_x,
            windowed_y,
        );
        log_line(format!(
            "display: WindowMode={window_mode} Monitor={monitor} Windowed={windowed_width}x{windowed_height} at {windowed_x},{windowed_y}"
        ));
        // Retail 0x10017AC0 (called from THRASH_setvideomode) reads the game
        // global MEMORY[0x7C3D54] (triple-buffer option), not vulkan.ini.
        // Keep the ini fallback only for the 64-bit host, where no nfs4.exe
        // global exists.
        #[cfg(all(windows, target_arch = "x86"))]
        let triple = patches::game_global_u32(0x7C3D54)
            .map(|v| v != 0)
            .unwrap_or(false);
        #[cfg(not(all(windows, target_arch = "x86")))]
        let triple = retail_ini_bool("Misc", "TripleBuffer", false)
            || retail_ini_bool("Graphics", "TripleBuffer", false);
        let triple_changed = triple != nfs4_gfx::triple_buffer_active();
        nfs4_gfx::set_triple_buffer(triple);
        #[cfg(all(windows, target_arch = "x86"))]
        if triple_changed {
            gpu::request_swapchain_recreate();
        }
        log_line(format!("display: TripleBuffer={triple}"));
        // Retail 0x1002CF10 / 0x100238B0 quality settings.
        let anti_aliasing = retail_ini_i32("Display", "AntiAliasing", 2);
        let anisotropic = retail_ini_i32("Display", "AnisotropicFiltering", 4);
        #[cfg(windows)]
        {
            nfs4_gfx::set_msaa_config(anti_aliasing);
            nfs4_gfx::set_anisotropy_config(anisotropic);
        }
        log_line(format!(
            "display: AntiAliasing={anti_aliasing} AnisotropicFiltering={anisotropic}"
        ));
        // Report the retail keys we understand so a copied retail ini is
        // diagnosable: "honoured" keys change behaviour, "n/a" keys are already
        // satisfied by this driver's architecture.
        for (section, key, state) in [
            ("Performance", "UncappedFPS", "honoured"),
            ("Performance", "FPSLimit", "honoured"),
            (
                "Performance",
                "SmoothMainLoopClock",
                "overridden by UncappedFPS",
            ),
            (
                "Performance",
                "SmoothInputQueueAlignment",
                "forced off in this build",
            ),
            (
                "Performance",
                "MailboxPresentation",
                "overridden by UncappedFPS",
            ),
            ("Performance", "PresentWait", "forced off in this build"),
            (
                "Performance",
                "PhasePacedUncapped",
                "forced off in this build",
            ),
            ("Performance", "PhasePacedFPS", "forced off in this build"),
            (
                "Performance",
                "CameraInterpolation",
                "overridden by UncappedFPS; pose interpolation not ported",
            ),
            (
                "Performance",
                "VehicleInterpolation",
                "forced off in this build; pose interpolation not ported",
            ),
            (
                "Performance",
                "CameraTickMultiplier",
                "forced off in this build",
            ),
            (
                "Performance",
                "SimulationTiming",
                "overridden by UncappedFPS; simulation hooks not ported",
            ),
            (
                "Performance",
                "PresentationTimingTelemetry",
                "forced off in this build",
            ),
            (
                "Performance",
                "LoopPacingTelemetry",
                "forced off in this build",
            ),
            (
                "Performance",
                "ReplayTimingTelemetry",
                "forced off in this build",
            ),
            ("Performance", "FPSTelemetry", "forced off in this build"),
            ("Performance", "LegacyFPSLogs", "forced off in this build"),
            ("Performance", "MenuFramePacing", "forced on in this build"),
            (
                "Performance",
                "FPSCycleHotkey",
                "forced off in this build (vKey=0)",
            ),
            ("Display", "FrontEndStretch", "honoured"),
            ("Display", "FixedTrackLOD", "honoured"),
            ("Display", "FixedCarLOD", "honoured"),
            ("Misc", "FixedTrackLOD", "honoured"),
            ("Misc", "FixedCarLOD", "honoured"),
            ("Misc", "MovieFixes", "honoured"),
            ("Misc", "TripleBuffer", "honoured"),
            ("Misc", "UncappedFPS", "honoured"),
            ("Display", "Widescreen", "honoured"),
        ] {
            if retail_ini_bool(section, key, false) || retail_ini_u32(section, key, 0).is_some() {
                log_line(format!("config: [{section}] {key} = {state}"));
            }
        }
        log_line(format!("display: FPSLimit={fps_limit} applied={limit}"));
        #[cfg(all(windows, target_arch = "x86"))]
        {
            // Retail 0x1001EF50 sets MEMORY[0x8287D4] = 1 in THRASH_init.
            patches::set_game_fog_support();
            // Retail 0x100042B0: [Display] Widescreen defaults to 1.
            let widescreen = retail_ini_bool("Display", "Widescreen", true);
            gpu::set_widescreen(widescreen);
            if widescreen {
                hud::install_hook();
                fov::install_hook();
                camera::install_hook();
                patches::apply_widescreen();
                let _ = maptext::install_hook();
                precontext::install_hud_stage_hook();
            } else {
                log_line("display: Widescreen=0; native 4:3 filters unchanged");
            }
            // Retail 0x1001B4A0 installs the pre-context hook when any of
            // Widescreen / UncappedFPS (and the forced camera flags) is on.
            if widescreen || uncapped {
                precontext::install_hook();
            }
            // Retail 0x1001D960 also clears the Z-buffer/Headlights graphics
            // disabled bits unconditionally (template patches in vulkana.dll
            // at 0x1007900C/0x10078FF4/0x10078FB4).
            patches::apply_graphics_bits();
            // Retail 0x1001B430 (called from about and 0x1001B4A0).
            patches::apply_perspective_availability();
            // Retail 0x1001B3C0: Perspective/Lens Flare option unlock.
            patches::apply_perspective_unlock();
            // Retail 0x1001D960 resolution restore tie-breaker hooks.
            patches::apply_resolution_tiebreak();
            // Retail 0x1001EF50 installs the MAD stream guards when
            // [Misc] MovieFixes is nonzero.
            if retail_ini_bool("Misc", "MovieFixes", false) {
                patches::apply_movie_stream_guards();
            }
        }
        #[cfg(all(windows, target_arch = "x86"))]
        {
            // Retail sub_10003ED0: fallback key under [Display] (default 1),
            // then each named key under [Display] and [Misc] overrides it;
            // only the integer value 1 enables the LOD fix.
            let lod_chain = |legacy: &str, keys: &[&str]| -> bool {
                let mut v = retail_ini_u32("Display", legacy, 0)
                    .map(|x| x as i32)
                    .unwrap_or(1);
                for key in keys {
                    if let Some(x) = retail_ini_u32("Display", key, 0) {
                        v = x as i32;
                    }
                    if let Some(x) = retail_ini_u32("Misc", key, 0) {
                        v = x as i32;
                    }
                }
                v == 1
            };
            let car = lod_chain("HighDetailCars", &["FixedCarLOD"]);
            let track = lod_chain("HighDetailObjects", &["FixedObjectLOD", "FixedTrackLOD"]);
            patches::set_lod_debug(std::env::var_os("THRASH_LOD_DEBUG").is_some());
            patches::apply_lod_fixes(track, car);
            // Retail 0x1001B4A0 reads SmoothMainLoopClock /
            // SmoothInputQueueGate / SmoothInputQueueAlignment and many camera
            // flags, then overwrites the computed values near the end:
            //   byte_110990E4 (smooth clock)      = UncappedFPS
            //   byte_11098285 (input queue gate)  = UncappedFPS
            //   byte_110B3987 (input alignment)   = 0
            // The individual ini keys therefore have no effect in this build.
            let smooth = uncapped;
            let gate = uncapped;
            if uncapped {
                // Retail 0x1001B4A0: bypass the game's skip-render limiter
                // (0x51C9B4 cmp/jge -> jmp 0x51C9CE) whenever FPS is uncapped.
                patches::apply_skip_render_bypass();
            }
            patches::set_input_queue_gate(gate);
            log_line(format!(
                "display: SmoothMainLoopClock={smooth} SmoothInputQueueGate={gate}"
            ));
            if smooth {
                let ok = patches::install_smooth_clock();
                log_line(format!("retail-patch: SmoothMainLoopClock applied={ok}"));
            }
            // Retail final override at the end of 0x1001B4A0 sets
            // byte_110984B4 (CameraInterpolation) = UncappedFPS,
            // byte_110A517B (VehicleInterpolation) = 0, and
            // byte_110990E6 (SimulationTiming) = UncappedFPS, ignoring the
            // individual ini keys.  The hook below is still a pass-through
            // scaffold (read-only camera pose sampling), but it must be gated
            // on the final uncapped flag rather than the raw key.
            if uncapped {
                let ok = patches::install_camera_hook();
                patches::enable_camera_sampling(ok);
                log_line(format!(
                    "retail-patch: CameraInterpolation(override=UncappedFPS) applied={ok}"
                ));
                // F77/F78 + F89/F93 runtime state and hook installation
                // (retail 0x1001B4A0 order: simulation timing -> tracking ->
                // pause-camera sampling).
                pose_runtime::init();
                let sim_ok = pose_hooks::install_sim_timing_hook();
                log_line(format!(
                    "retail-patch: SimulationTiming(0x51BD74) applied={sim_ok}"
                ));
                let track_ok = if sim_ok {
                    pose_hooks::install_tracking_hooks()
                } else {
                    false
                };
                pose_runtime::set_tracking_installed(track_ok);
                pose_runtime::set_camera_tracking_armed(track_ok);
                log_line(format!(
                    "retail-patch: camera pose tracking installed={track_ok}"
                ));
                // Retail 0x1001B4A0 vehicle-local render interpolation chain
                // (0x50DFAB/50CC5C/50CDC2/50EC5E/521E39/521ADF/4D19EF), gated
                // on byte_110A5147 && byte_110990E6 (both == UncappedFPS).
                let vehicle_ok = vehicle_hooks::install_hooks();
                log_line(format!(
                    "retail-patch: vehicle-local render interpolation hooks installed={vehicle_ok}"
                ));
                if vehicle_ok {
                    // Retail 0x1001B4A0 order: tire-spray 3-site hooks
                    // (byte_110990FF=1 on success), then 0x1001B220 headlight
                    // render pose hook.
                    let tire_ok = vehicle_hooks::install_tire_spray_hooks();
                    pose_runtime::set_tire_spray_enabled(tire_ok);
                    log_line(format!(
                        "retail-patch: tire-spray render timing hooks installed={tire_ok}"
                    ));
                    let headlight_ok = vehicle_hooks::install_headlight_hooks();
                    log_line(format!(
                        "retail-patch: headlight render pose hook installed={headlight_ok}"
                    ));
                }
            }
            // Retail forces byte_110B3987 (input alignment) to 0 near the end
            // of 0x1001B4A0, so the alignment hook is never installed in this
            // build even if the key is present.
        }
        return descriptor();
    }
    descriptor()
}

pub unsafe fn init() -> u32 {
    install_gfx_logger();
    log_line("init");
    // Retail THRASH_init (0x1001EF50) runs DPI setup, the Widescreen/config
    // patch pass and MAD installation before the game queries about(); make
    // sure the same one-time configuration has been applied even if the game
    // calls init() before about().
    #[cfg(windows)]
    win32::ensure_dpi_aware();
    let _ = about();
    #[cfg(all(windows, target_arch = "x86"))]
    if std::env::var_os("THRASH_NO_MAD").is_none() {
        mad::install();
    }
    #[cfg(all(windows, target_arch = "x86"))]
    if std::env::var("NFS4_AUTORACE").is_ok() {
        autorace::start();
    }
    // Create the GPU renderer as soon as the game window exists.
    #[cfg(windows)]
    let _ = gpu::window(0);
    let mut s = state().lock().unwrap();
    s.initialized = true;
    1
}

pub unsafe fn is() -> u32 {
    100
}

unsafe fn setstate_impl(key: u32, value: u32, caller: Option<(usize, usize)>) -> u32 {
    // Diagnostic: THRASH state 0x13 is FOG_CONFIG, a pointer to the game's fog
    // configuration block.  Retail reads its fields; log them so the layout can
    // be reconstructed.
    if key == 0x13 && std::env::var_os("THRASH_FOG_DEBUG").is_some() && value > 0x1000 {
        let p = value as *const u32;
        let mut words = [0u32; 16];
        for i in 0..16 {
            words[i] = std::ptr::read_volatile(p.add(i));
        }
        let floats: Vec<f32> = words.iter().map(|w| f32::from_bits(*w)).collect();
        log_line(format!("fog: cfg @{value:#x} words={words:08x?}"));
        log_line(format!("fog: cfg floats={floats:?}"));
    }
    if log_active() {
        log_line(format!("setstate {key} {value}"));
    }
    #[cfg(windows)]
    gpu::maybe_clear_pending_mode_on_state(key, caller);
    // Retail setstate LABEL_144: state 0x13/0x19 values that are a live HWND
    // are routed to the window-capture path (0x10024890).
    #[cfg(windows)]
    if (key == 19 || key == 25) && value > 0x1000 && win32::is_window(value as isize) {
        gpu::window(value);
    }
    #[cfg(windows)]
    if gpu::setstate(key, value) {
        return 1;
    }
    let mut s = state().lock().unwrap();
    if key == 31 {
        s.version = value;
    }
    if key == 1 {
        s.current_texture = value;
    }
    s.states.insert(key, value);
    1
}

pub unsafe fn setstate(key: u32, value: u32) -> u32 {
    setstate_impl(key, value, None)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn setstate_with_caller(
    key: u32,
    value: u32,
    caller: usize,
    stack: usize,
) -> u32 {
    setstate_impl(key, value, Some((caller, stack)))
}

pub unsafe fn setvideomode(mode: u32, pending: u32, depth: u32) -> u32 {
    log_line(format!("setvideomode {mode} {pending} {depth}"));
    #[cfg(windows)]
    gpu::clear_pending_flags();
    let d = &*descriptor();
    // Retail 0x10020D20: modes 1..44 use the advertised table; when the
    // table entry is missing/zero it falls back to 640x480 with the depth
    // selected by arg2 (1=8bpp, 2=16bpp, 3=32bpp; otherwise 32bpp).
    // Advertised entries are indices 1..=mode_count (index 0 is the dummy
    // entry; retail descriptor has 44 valid modes ending at mode 44).
    let advertised = if mode >= 1 && mode <= d.mode_count {
        let m = &*(d.modes as *const Mode).add(mode as usize);
        m.width != 0 && m.height != 0
    } else {
        false
    };
    let (width, height, bits, format) = if mode >= 1 && mode <= d.mode_count {
        let m = &*(d.modes as *const Mode).add(mode as usize);
        if m.width != 0 && m.height != 0 {
            (m.width, m.height, m.bits, m.format)
        } else {
            let bits = match pending {
                1 => 8,
                2 => 16,
                3 => 32,
                _ => 32,
            };
            let format = if bits == 32 {
                6
            } else if bits == 15 {
                3
            } else {
                4
            };
            (640, 480, bits, format)
        }
    } else {
        let bits = match pending {
            1 => 8,
            2 => 16,
            3 => 32,
            _ => 32,
        };
        let format = if bits == 32 {
            6
        } else if bits == 15 {
            3
        } else {
            4
        };
        (640, 480, bits, format)
    };
    // Retail THRASH_setvideomode calls sub_10017AC0 first, refreshing the
    // triple-buffer flag from the game global MEMORY[0x7C3D54].
    #[cfg(windows)]
    gpu::set_mode_index(mode);
    #[cfg(all(windows, target_arch = "x86"))]
    if let Some(v) = patches::game_global_u32(0x7C3D54) {
        let triple = v != 0;
        if triple != nfs4_gfx::triple_buffer_active() {
            nfs4_gfx::set_triple_buffer(triple);
            gpu::request_swapchain_recreate();
        }
    }
    // Retail sub_1001EE60: persist mode index/width/bpp into the game's
    // config globals for modes 2..=44, and set the "settings changed" flag if
    // any of the three fields changed.
    #[cfg(all(windows, target_arch = "x86"))]
    if advertised && (2..=44).contains(&mode) {
        let config_index = mode - 1;
        let old_index = patches::game_global_u32(0x7C3D20).unwrap_or(u32::MAX);
        let old_width = patches::game_global_u32(0x7C3D24).unwrap_or(0);
        let old_bits = patches::game_global_u32(0x7C3D28).unwrap_or(0);
        let changed = old_index != config_index || old_width != width || old_bits != bits;
        patches::game_set_u32(0x7C3D20, config_index);
        patches::game_set_u32(0x7C3D24, width);
        patches::game_set_u32(0x7C3D28, bits);
        if changed {
            patches::game_set_u32(0x741D70, 1);
            log_line(format!(
                "[RESOLUTION][PERSIST] mode={mode} -> config index={config_index}; {}x{}@{}",
                width, height, bits
            ));
        }
    }
    #[cfg(windows)]
    gpu::set_videomode(width, height);
    let mut s = state().lock().unwrap();
    s.format = format as i32;
    s.bits = bits;
    s.stretch = (width as u64 * 3) != (height as u64 * 4);
    s.resize(width, height);
    log_line(format!(
        "videomode {}x{} stretch={}",
        width, height, s.stretch
    ));
    1
}

pub unsafe fn window(index: u32) -> u32 {
    log_line(format!("window {index}"));
    load_phase(0, "window");
    #[cfg(windows)]
    let _ = gpu::window(index);
    // Retail THRASH_window(HWND) ignores small IDs (the game passes 0/1/2 as
    // buffer hints); keep the single visible backbuffer.
    if index > 0x1000 {
        let mut s = state().lock().unwrap();
        s.window = index;
    }
    1
}

pub unsafe fn selectdisplay(display: u32) -> u32 {
    // Retail _THRASH_selectdisplay@4 (0x10020290) returns 1 without effect.
    log_line(format!("selectdisplay {display}"));
    1
}

pub unsafe fn lockwindow() -> *mut WindowLock {
    load_phase(1, "lockwindow");
    let mut s = state().lock().unwrap();
    let lock = s.make_lock();
    log_line(format!(
        "lockwindow w={} h={} data={:#x}",
        s.width, s.height, lock as usize
    ));
    lock
}

pub unsafe fn unlockwindow(lock: usize) -> u32 {
    log_line(format!("unlockwindow {lock:#x}"));
    // Retail _THRASH_unlockwindow@4 (0x10020290, same address as
    // selectdisplay) returns 1 without touching the swapchain or presenting.
    // Presentation is owned by THRASH_pageflip in both GPU and CPU fallback
    // paths, so unlockwindow must remain side-effect free.
    1
}

fn readrect_bpp(bits: u32) -> Option<usize> {
    match bits {
        32 => Some(4),
        24 => Some(3),
        16 | 15 => Some(2),
        _ => None,
    }
}

/// Retail 0x100373C0 pixel conversion from the BGRA frame buffer.
fn store_readrect_pixel(dst: &mut [u8], b: u8, g: u8, r: u8, a: u8, bits: u32) {
    match bits {
        32 => dst[..4].copy_from_slice(&[b, g, r, a]),
        24 => dst[..3].copy_from_slice(&[b, g, r]),
        16 => {
            let v = ((b >> 3) as u16) | (((g >> 2) as u16) << 5) | (((r >> 3) as u16) << 11);
            dst[..2].copy_from_slice(&v.to_le_bytes());
        }
        15 => {
            let v = ((b >> 3) as u16) | (((g >> 3) as u16) << 5) | (((r >> 3) as u16) << 10);
            dst[..2].copy_from_slice(&v.to_le_bytes());
        }
        _ => {}
    }
}

pub unsafe fn readrect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
    log_line(format!("readrect {x},{y},{w},{h} {pixels:#x}"));
    if pixels == 0 || w == 0 || h == 0 {
        return 0;
    }
    let bits = state().lock().unwrap().bits;
    let Some(bpp) = readrect_bpp(bits) else {
        log_line(format!("readrect: unsupported video depth {bits}"));
        return 0;
    };
    #[cfg(windows)]
    {
        if bits == 32 {
            if gpu::readrect(x, y, w, h, pixels) {
                return 1;
            }
            if gpu::is_active() {
                return 0;
            }
        } else {
            let mut tmp = vec![0u8; (w as usize) * (h as usize) * 4];
            if gpu::readrect(x, y, w, h, tmp.as_mut_ptr() as usize) {
                let dst = std::slice::from_raw_parts_mut(pixels as *mut u8, (w * h) as usize * bpp);
                for i in 0..(w * h) as usize {
                    let p = &tmp[i * 4..i * 4 + 4];
                    store_readrect_pixel(
                        &mut dst[i * bpp..i * bpp + bpp],
                        p[0],
                        p[1],
                        p[2],
                        p[3],
                        bits,
                    );
                }
                return 1;
            }
            if gpu::is_active() {
                return 0;
            }
        }
    }
    let s = state().lock().unwrap();
    let idx = s.current_window;
    if w > s.width || x > s.width - w || h > s.height || y > s.height - h {
        return 0;
    }
    let dst = std::slice::from_raw_parts_mut(pixels as *mut u8, (w * h) as usize * bpp);
    for row in 0..h {
        let sy = y + row;
        let src_off = ((sy * s.width + x) * 4) as usize;
        for col in 0..w {
            let p = &s.shadows[idx][src_off + (col * 4) as usize..src_off + (col * 4 + 4) as usize];
            let di = (row * w + col) as usize * bpp;
            store_readrect_pixel(&mut dst[di..di + bpp], p[0], p[1], p[2], p[3], bits);
        }
    }
    1
}

pub unsafe fn writerect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
    // Retail 0x10021C10 only logs the request (load-slide writerect) and
    // returns 1; it does not touch any pixels.
    log_line(format!("writerect {x},{y},{w},{h} {pixels:#x}"));
    1
}

pub unsafe fn clip(x0: u32, y0: u32, x1: u32, y1: u32) -> u32 {
    // Retail _THRASH_clip@16 (0x1001E540) is a pure no-op returning 1.
    log_line(format!("clip {x0},{y0},{x1},{y1}"));
    1
}

pub unsafe fn talloc(width: u32, height: u32, format: u32, _palette: u32, _state: u32) -> u32 {
    #[cfg(windows)]
    if let Some(h) = gpu::talloc(width, height, format) {
        return h;
    }
    let mut s = state().lock().unwrap();
    let handle = s.next_texture;
    s.next_texture = s.next_texture.wrapping_add(1).max(1);
    s.textures.insert(
        handle,
        Texture {
            width,
            height,
            format,
            pixels: vec![0u8; (width * height * 4) as usize],
        },
    );
    log_line(format!("talloc {handle} {width}x{height} fmt={format}"));
    handle
}

fn expand5_cpu(x: u16) -> u8 {
    ((x as u32 * 255 + 15) / 31) as u8
}

fn expand6_cpu(x: u16) -> u8 {
    ((x as u32 * 255 + 31) / 63) as u8
}

/// CPU fallback texture decode; output is BGRA, matching the CPU rasterizer's
/// sampling convention.  Semantics mirror GPU decode_texture/sub_10031E10.
unsafe fn decode_cpu_texture(
    fmt: u32,
    w: u32,
    h: u32,
    pixels: *const u8,
    palette: *const u32,
) -> Vec<u8> {
    let n = w as usize * h as usize;
    let mut out = vec![0u8; n * 4];
    if !palette.is_null() {
        for i in 0..n {
            let idx = *pixels.add(i) as usize;
            let c = *palette.add(idx);
            out[i * 4] = (c & 0xFF) as u8;
            out[i * 4 + 1] = ((c >> 8) & 0xFF) as u8;
            out[i * 4 + 2] = ((c >> 16) & 0xFF) as u8;
            out[i * 4 + 3] = ((c >> 24) & 0xFF) as u8;
        }
        return out;
    }
    match fmt {
        1 | 2 => {
            for i in 0..n {
                let v = *pixels.add(i);
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = 255;
            }
        }
        3 | 5 => {
            for i in 0..n {
                let v = u16::from_le_bytes([*pixels.add(i * 2), *pixels.add(i * 2 + 1)]);
                let r = expand5_cpu((v >> 10) & 31);
                let g = expand5_cpu((v >> 5) & 31);
                let b = expand5_cpu(v & 31);
                out[i * 4] = b;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = r;
                out[i * 4 + 3] = if v & 0x8000 != 0 { 255 } else { 0 };
            }
        }
        6 => {
            for i in 0..n {
                // Retail format 6 source is BGRA; CPU fallback already samples BGRA.
                out[i * 4..i * 4 + 4]
                    .copy_from_slice(std::slice::from_raw_parts(pixels.add(i * 4), 4));
            }
        }
        7 => {
            for i in 0..n {
                let v = u16::from_le_bytes([*pixels.add(i * 2), *pixels.add(i * 2 + 1)]);
                out[i * 4] = ((v & 0xF) * 17) as u8;
                out[i * 4 + 1] = (((v >> 4) & 0xF) * 17) as u8;
                out[i * 4 + 2] = (((v >> 8) & 0xF) * 17) as u8;
                out[i * 4 + 3] = (((v >> 12) & 0xF) * 17) as u8;
            }
        }
        8 => {
            for i in 0..n {
                let v = *pixels.add(i);
                let a = (v >> 4) * 17;
                let l = (v & 0xF) * 17;
                out[i * 4] = l;
                out[i * 4 + 1] = l;
                out[i * 4 + 2] = l;
                out[i * 4 + 3] = a;
            }
        }
        9 => {
            for i in 0..n {
                let v = *pixels.add(i);
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = v;
            }
        }
        _ => {
            for i in 0..n {
                let v = u16::from_le_bytes([*pixels.add(i * 2), *pixels.add(i * 2 + 1)]);
                let r = expand5_cpu((v >> 11) & 31);
                let g = expand6_cpu((v >> 5) & 63);
                let b = expand5_cpu(v & 31);
                out[i * 4] = b;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = r;
                out[i * 4 + 3] = 255;
            }
        }
    }
    out
}

pub unsafe fn tupdate(handle: u32, pixels: usize, palette: u32) -> u32 {
    if std::env::var_os("THRASH_UPLOAD_DEBUG").is_some() {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n < 64 || n % 240 == 0 {
            log_line(format!("tupdate #{n}: handle={handle} pixels={pixels:#x}"));
        }
    }
    log_line(format!(
        "tupdate {handle} pixels={pixels:#x} palette={palette:#x}"
    ));
    #[cfg(windows)]
    if gpu::tupdate(handle, pixels, palette as usize) {
        return 1;
    }
    let mut s = state().lock().unwrap();
    let Some(tex) = s.textures.get_mut(&handle) else {
        return 0;
    };
    if pixels == 0 {
        return 0;
    }
    let w = tex.width as usize;
    let h = tex.height as usize;
    let fmt = tex.format;
    let decoded = decode_cpu_texture(
        fmt,
        w as u32,
        h as u32,
        pixels as *const u8,
        palette as *const u32,
    );
    tex.pixels.clear();
    tex.pixels.extend_from_slice(&decoded);
    {
        static DUMPED: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
        let mut done = DUMPED.lock().unwrap();
        if std::env::var("NFS4_DUMP_TEX").is_ok() && handle <= 6 && !done.contains(&handle) {
            done.push(handle);
            dump_bgra(
                &format!("D:/GitHub/nfs4/build/recon/tex_{handle}.png"),
                &tex.pixels,
                w as u32,
                h as u32,
            );
        }
    }
    1
}

pub unsafe fn settexture(handle: u32) -> u32 {
    if log_active() {
        log_line(format!("settexture {handle}"));
    }
    #[cfg(windows)]
    if gpu::settexture(handle) {
        return 1;
    }
    let mut s = state().lock().unwrap();
    s.current_texture = handle;
    1
}

fn clearwindow_load_slide(caller: Option<(usize, usize)>) -> bool {
    // Retail sub_1001E230 uses two checks:
    //   sub_1001E110(retaddr,&retaddr): direct 0x4E7A53/6F/8B, or through
    //     shared window helper 0x46CE59 scanning stack[1..=0x28] for
    //     0x4E7A4D/69/85;
    //   sub_1001DFF0(&retaddr): scan stack[0..=0x30] for 0x4E79B0..0x4E7AC7
    //     or 0x4F73B0..0x4F7719.
    const LOAD_SLIDE_DIRECT: [usize; 3] = [0x4E7A53, 0x4E7A6F, 0x4E7A8B];
    const LOAD_SLIDE_STACK: [usize; 3] = [0x4E7A4D, 0x4E7A69, 0x4E7A85];
    match caller {
        None => false,
        Some((ret, stack)) => {
            let ret = ret & 0xFFFF_FFFF;
            let mut hit = LOAD_SLIDE_DIRECT.contains(&ret);
            if stack != 0 {
                let word =
                    |i: usize| -> usize { unsafe { *((stack + i * 4) as *const u32) as usize } };
                if ret == 0x46CE59 {
                    hit |= (1..=0x28).any(|i| LOAD_SLIDE_STACK.contains(&word(i)));
                }
                hit |= (0..=0x30).any(|i| {
                    let v = word(i);
                    (0x4E79B0..=0x4E7AC7).contains(&v) || v.wrapping_sub(0x4F73B0) <= 0x369
                });
            }
            hit
        }
    }
}

pub unsafe fn clearwindow_impl(caller: Option<(usize, usize)>) -> u32 {
    load_phase(2, "clearwindow");
    let load_slide = clearwindow_load_slide(caller);
    #[cfg(windows)]
    gpu::clearwindow_pending_flags(load_slide);
    if load_slide {
        static HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 8 || n % 120 == 0 {
            log_line(format!("clearwindow LOAD_SLIDE caller={caller:?} hit={n}"));
        }
    } else {
        log_line(format!("clearwindow caller={caller:?}"));
    }
    #[cfg(windows)]
    {
        let ok = if load_slide {
            gpu::capture_load_frame();
            true
        } else {
            gpu::clearwindow()
        };
        if ok {
            return 1;
        }
    }
    let mut s = state().lock().unwrap();
    let idx = s.current_window;
    s.shadows[idx].fill(0);
    s.depth.fill(1.0);
    FRAME_DRAWS.store(0, std::sync::atomic::Ordering::Relaxed);
    FRAME_TRIS.store(0, std::sync::atomic::Ordering::Relaxed);
    1
}
pub unsafe fn flushwindow() -> u32 {
    load_phase(3, "flushwindow");
    log_line("flushwindow");
    #[cfg(windows)]
    gpu::clear_live_state706();
    // NOTE: no present here.  Retail's load slide presents through
    // THRASH_pageflip (its log shows ~850 PAGEFLIP_BEGIN per load, i.e. one per
    // frame); presenting here as well would add a second vsync wait per
    // iteration and make the load take ~3x longer.
    1
}
pub(crate) unsafe fn present_current() {
    let (w, h, data, stretch) = {
        let s = state().lock().unwrap();
        (
            s.width,
            s.height,
            s.shadows[s.current_window].clone(),
            s.stretch,
        )
    };
    let mut data = data;
    #[cfg(windows)]
    {
        // The game hides the Windows cursor in menus and draws its own.  The
        // rasterizer renders that cursor as one software arrow aligned to the
        // presented content rect; the OS cursor stays hidden (no double arrow).
        crate::win32::draw_cursor(&mut data, w, h);
        crate::win32::present_shadow(&data, w, h, stretch);
    }
}

pub unsafe fn pageflip() -> u32 {
    load_phase(4, "pageflip");
    #[cfg(all(windows, target_arch = "x86"))]
    {
        let (mw, mh) = gpu::mode_size();
        hud::reflow(gpu::widescreen_enabled(), mw, mh, false);
    }
    #[cfg(windows)]
    if gpu::pageflip() {
        return 1;
    }
    let (w, h, nonzero) = {
        let s = state().lock().unwrap();
        let data = &s.shadows[s.current_window];
        (s.width, s.height, data.iter().filter(|b| **b != 0).count())
    };
    let draws = FRAME_DRAWS.swap(0, std::sync::atomic::Ordering::Relaxed);
    let tris = FRAME_TRIS.swap(0, std::sync::atomic::Ordering::Relaxed);
    log_line(format!(
        "pageflip {w}x{h} nonzero={nonzero} draws={draws} tris={tris}"
    ));
    if nonzero > 0 {
        present_current();
    }
    #[cfg(windows)]
    1
}
pub unsafe fn restore() -> u32 {
    log_line("[LIFECYCLE] restore begin");
    // Retail THRASH_restore resets the pacing limiter and aborts/waits the
    // current GPU frame before a mode transition.
    #[cfg(windows)]
    gpu::restore_reset();
    log_line("[LIFECYCLE] restore complete");
    1
}
pub unsafe fn treset() -> u32 {
    load_phase(5, "treset");
    log_line("treset");
    #[cfg(windows)]
    if gpu::treset() {
        return 1;
    }
    // CPU fallback must also clear the texture table and reset the handle
    // sequence to 4097 (retail sets dword_1008F87C = 4096 before the next
    // talloc pre-increment).
    let mut s = state().lock().unwrap();
    s.textures.clear();
    s.current_texture = 0;
    s.next_texture = 4097;
    1
}
unsafe fn sync_impl(kind: u32, caller: Option<(usize, usize)>) -> u32 {
    load_phase(6, "sync");
    log_line(format!("sync {kind}"));
    // Retail sub_10021320: a1==0 does the load-slide bookkeeping; a1!=0
    // waits for vkQueueWaitIdle on the graphics queue.  Both return 0.
    #[cfg(windows)]
    if kind != 0 {
        gpu::sync_wait_idle();
    } else {
        gpu::sync0_pending_mode(caller);
    }
    0
}

pub unsafe fn sync(kind: u32) -> u32 {
    sync_impl(kind, None)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn sync_with_caller(caller: usize, stack: usize, kind: u32) -> u32 {
    sync_impl(kind, Some((caller, stack)))
}

// Draw entry points are accepted and counted; the Vulkan batching lands in D1+.
unsafe fn draw_line_impl(a: usize, b: usize, caller: Option<usize>) -> u32 {
    log_draw("line", 1);
    #[cfg(windows)]
    if gpu::draw_line_caller(a, b, caller) {
        return 1;
    }
    1
}

pub unsafe fn draw_line(a: usize, b: usize) -> u32 {
    draw_line_impl(a, b, None)
}

unsafe fn draw_linestrip_impl(count: u32, verts: usize, caller: Option<usize>) -> u32 {
    log_draw("linestrip", count);
    #[cfg(windows)]
    if gpu::draw_linestrip_caller(count, verts, caller) {
        return 1;
    }
    1
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_line_with_caller(caller: usize, a: usize, b: usize) -> u32 {
    draw_line_impl(a, b, Some(caller))
}

#[cfg(test)]
mod ini_log_tests {
    use super::{ini_atoi, is_error_message, RETAIL_LOG_MARKERS};

    #[test]
    fn atoi_prefix_matches_retail_ini_values() {
        assert_eq!(ini_atoi(" 3840 // comment"), Some(3840));
        assert_eq!(ini_atoi("-1"), Some(-1));
        assert_eq!(ini_atoi("1abc"), Some(1));
        assert_eq!(ini_atoi("true"), None);
        assert_eq!(ini_atoi(""), None);
    }

    #[test]
    fn retail_log_marker_and_error_rules_are_detected() {
        assert!(is_error_message("[VULKAN] vkQueueSubmit failed: -1"));
        assert!(is_error_message("[ERROR] something"));
        assert!(!is_error_message("[VULKAN] Vulkan device ready."));
        assert!(RETAIL_LOG_MARKERS
            .iter()
            .any(|m| "[VULKAN] Vulkan device ready.".contains(m)));
        assert!(!RETAIL_LOG_MARKERS
            .iter()
            .any(|m| "setstate 1 4206".contains(m)));
        // [DIAG]/[PERF]/[LENS_FLARE] belong to the deny list in the retail
        // binary, not the INFO allowlist.
        assert!(!RETAIL_LOG_MARKERS
            .iter()
            .any(|m| "[DIAG][STATE 1] test".contains(m)));
        assert!(!RETAIL_LOG_MARKERS
            .iter()
            .any(|m| "[PERF][NFS4_FPS] test".contains(m)));
    }
}
pub unsafe fn draw_linemesh(count: u32, verts: usize, indices: usize) -> u32 {
    log_draw("linemesh", count);
    #[cfg(windows)]
    if gpu::draw_linemesh(count, verts, indices) {
        return 1;
    }
    1
}
pub unsafe fn draw_linestrip(count: u32, verts: usize) -> u32 {
    draw_linestrip_impl(count, verts, None)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_linestrip_with_caller(caller: usize, count: u32, verts: usize) -> u32 {
    draw_linestrip_impl(count, verts, Some(caller))
}
pub unsafe fn draw_point(_v: usize) -> u32 {
    log_draw("point", 1);
    1
}
pub unsafe fn draw_pointstrip(count: u32, _verts: usize) -> u32 {
    log_draw("pointstrip", count);
    1
}
pub unsafe fn draw_pointmesh(count: u32, _verts: usize, _indices: usize) -> u32 {
    log_draw("pointmesh", count);
    1
}
pub unsafe fn draw_quad(a: usize, b: usize, c: usize, d: usize) -> u32 {
    log_draw("quad", 4);
    #[cfg(windows)]
    if gpu::draw_quad(a, b, c, d) {
        return 1;
    }
    draw_quad_cpu(a, b, c, d)
}

unsafe fn draw_quad_cpu(a: usize, b: usize, c: usize, d: usize) -> u32 {
    let (va, vb, vc, vd) = (read_rvx(a), read_rvx(b), read_rvx(c), read_rvx(d));
    static QN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let qn = QN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if qn < 20 {
        log_line(format!(
            "quad#{qn} tex={} a=({:.1},{:.1},{:.1},{:.3},{:.3},{:08x}) b=({:.1},{:.1},{:.1},{:.3},{:.3}) c=({:.1},{:.1}) d=({:.1},{:.1})",
            state().lock().unwrap().current_texture,
            va.x, va.y, va.z, va.u, va.v, va.color,
            vb.x, vb.y, vb.z, vb.u, vb.v,
            vc.x, vc.y, vd.x, vd.y
        ));
    }
    with_current_draw(|s, d, w, h, t| {
        draw_triangle(s, d, w, h, t, va, vb, vc);
        draw_triangle(s, d, w, h, t, va, vc, vd);
    });
    1
}
pub unsafe fn draw_quadmesh(count: u32, verts: usize, indices: usize) -> u32 {
    log_draw("quadmesh", count);
    #[cfg(windows)]
    if gpu::draw_quadmesh(count, verts, indices) {
        return 1;
    }
    draw_quadmesh_cpu(count, verts, indices)
}

unsafe fn draw_quadmesh_cpu(count: u32, verts: usize, indices: usize) -> u32 {
    if verts == 0 || indices == 0 {
        return 1;
    }
    let idx = std::slice::from_raw_parts(indices as *const u32, count as usize * 4);
    with_current_draw(|s, d, w, h, t| {
        for q in 0..count as usize {
            let i = &idx[q * 4..q * 4 + 4];
            let v = |n: u32| read_rvx(verts + n as usize * 32);
            draw_triangle(s, d, w, h, t, v(i[0]), v(i[1]), v(i[2]));
            draw_triangle(s, d, w, h, t, v(i[0]), v(i[2]), v(i[3]));
        }
    });
    1
}
pub unsafe fn draw_tri(a: usize, b: usize, c: usize) -> u32 {
    log_draw("tri", 3);
    #[cfg(windows)]
    if gpu::draw_tri(a, b, c) {
        return 1;
    }
    draw_tri_cpu(a, b, c)
}

unsafe fn draw_tri_cpu(a: usize, b: usize, c: usize) -> u32 {
    let (va, vb, vc) = (read_rvx(a), read_rvx(b), read_rvx(c));
    with_current_draw(|s, d, w, h, t| draw_triangle(s, d, w, h, t, va, vb, vc));
    1
}
pub unsafe fn draw_trifan(count: u32, verts: usize) -> u32 {
    log_draw("trifan", count);
    #[cfg(windows)]
    if gpu::draw_trifan(count, verts) {
        return 1;
    }
    draw_trifan_cpu(count, verts)
}

unsafe fn draw_trifan_cpu(count: u32, verts: usize) -> u32 {
    if verts == 0 || count < 3 {
        return 1;
    }
    let vs = std::slice::from_raw_parts(verts as *const Rvx, count as usize + 2);
    with_current_draw(|s, d, w, h, t| {
        for i in 1..=count as usize {
            draw_triangle(s, d, w, h, t, vs[0], vs[i], vs[i + 1]);
        }
    });
    1
}
pub unsafe fn draw_trimesh(count: u32, verts: usize, indices: usize) -> u32 {
    log_draw("trimesh", count);
    #[cfg(windows)]
    if gpu::draw_trimesh(count, verts, indices) {
        return 1;
    }
    draw_trimesh_cpu(count, verts, indices)
}

unsafe fn draw_trimesh_cpu(count: u32, verts: usize, indices: usize) -> u32 {
    FRAME_DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    FRAME_TRIS.fetch_add(count, std::sync::atomic::Ordering::Relaxed);
    if verts == 0 || indices == 0 {
        return 1;
    }
    let idx = std::slice::from_raw_parts(indices as *const u32, count as usize * 3);
    with_current_draw(|s, d, w, h, t| {
        for tri in 0..count as usize {
            let i = &idx[tri * 3..tri * 3 + 3];
            let v = |n: u32| read_rvx(verts + n as usize * 32);
            draw_triangle(s, d, w, h, t, v(i[0]), v(i[1]), v(i[2]));
        }
    });
    1
}
pub unsafe fn draw_tristrip(count: u32, verts: usize) -> u32 {
    log_draw("tristrip", count);
    #[cfg(windows)]
    if gpu::draw_tristrip(count, verts) {
        return 1;
    }
    draw_tristrip_cpu(count, verts)
}

unsafe fn draw_tristrip_cpu(count: u32, verts: usize) -> u32 {
    if verts == 0 || count < 3 {
        return 1;
    }
    let vs = std::slice::from_raw_parts(verts as *const Rvx, count as usize);
    with_current_draw(|s, d, w, h, t| {
        for i in 0..vs.len() - 2 {
            if i & 1 == 0 {
                draw_triangle(s, d, w, h, t, vs[i], vs[i + 1], vs[i + 2]);
            } else {
                draw_triangle(s, d, w, h, t, vs[i], vs[i + 2], vs[i + 1]);
            }
        }
    });
    1
}

// ---------------------------------------------------------------------------
// export wrappers (exact 32-bit stdcall names; THRASH_* on 64-bit)
// ---------------------------------------------------------------------------

pub unsafe fn createwindow(_a: u32, _b: u32, _c: u32, _d: u32) -> u32 {
    log_line("Called createwindow");
    1
}

pub unsafe fn destroywindow(_hwnd: u32) -> u32 {
    log_line("Called destroywindow");
    1
}

pub unsafe fn getwindowtexture(_index: u32) -> u32 {
    log_line("Called getwindowtexture");
    1
}

pub unsafe fn idle() -> u32 {
    1
}

pub unsafe fn getstate(key: u32) -> u32 {
    if key >= 0x400 {
        return 1;
    }
    #[cfg(windows)]
    if let Some(v) = gpu::getstate(key) {
        return v;
    }
    // CPU fallback / before the renderer exists: retail reads its 0x400-entry
    // state table directly, which is also where the CPU path stores values.
    state()
        .lock()
        .unwrap()
        .states
        .get(&key)
        .copied()
        .unwrap_or(0)
}

pub unsafe fn tfree(handle: u32) -> u32 {
    #[cfg(windows)]
    {
        let _ = gpu::tfree(handle);
    }
    // CPU fallback: remove the texture and clear the current binding if it
    // referenced the freed handle (retail sub_100338D0 clears bound texture
    // when dword_1008BD0C == handle).
    if handle != 0 {
        let mut s = state().lock().unwrap();
        s.textures.remove(&handle);
        if s.current_texture == handle {
            s.current_texture = 0;
        }
    }
    1
}

pub unsafe fn tupdaterect(
    _a: u32,
    _b: u32,
    _c: u32,
    _d: u32,
    _e: u32,
    _f: u32,
    _g: u32,
    _h: u32,
    _i: u32,
) -> u32 {
    1
}

pub unsafe fn drawsprite(obj: usize, vertex: usize) -> u32 {
    #[cfg(windows)]
    {
        let _ = gpu::draw_sprite(obj, vertex);
    }
    let _ = (obj, vertex);
    1
}

pub unsafe fn drawspritemesh(count: u32, verts: usize, indices: usize) -> u32 {
    #[cfg(windows)]
    {
        let _ = gpu::draw_spritemesh(count, verts, indices);
    }
    let _ = (count, verts, indices);
    1
}

/// Retail export NFS4_GetFrameProbeStats @ 0x10012280 (cdecl):
/// out != null && size == 80 && byte_110A516C (THRASH_FRAME_HASH_LOG at
/// 0x1001B4A0/about time) is set.
/// Writes 80 bytes: dword0=2, dword1=flags (byte_11098450 | B4<<1 | E6<<2 |
/// A5147<<3, all four equal UncappedFPS in the final override), qword@8 =
/// qword_11098468, then xmmword_11098470/80/90/A0 (four 16-byte blocks).
pub unsafe fn nfs4_get_frame_probe_stats(out: *mut u32, size: u32) -> i32 {
    if out.is_null() || size != 80 {
        return 0;
    }
    let snap = pose_runtime::frame_probe_snapshot();
    if !snap.enabled {
        return 0;
    }
    let flags = if UNCAPPED_FPS.load(std::sync::atomic::Ordering::Relaxed) {
        0xFu32
    } else {
        0
    };
    let words: [u64; 10] = [
        2u64 | ((flags as u64) << 32),
        snap.count,
        snap.w70[0],
        snap.w70[1],
        snap.w80[0],
        snap.w80[1],
        snap.w90[0],
        snap.w90[1],
        snap.wa0[0],
        snap.wa0[1],
    ];
    std::ptr::copy_nonoverlapping(words.as_ptr() as *const u8, out as *mut u8, 80);
    1
}

#[cfg(target_arch = "x86")]
#[export_name = "NFS4_GetFrameProbeStats"]
pub unsafe extern "C" fn nfs4_get_frame_probe_stats_export(out: *mut u32, size: u32) -> i32 {
    nfs4_get_frame_probe_stats(out, size)
}

#[cfg(target_arch = "x86_64")]
#[export_name = "NFS4_GetFrameProbeStats"]
pub unsafe extern "C" fn nfs4_get_frame_probe_stats_export(out: *mut u32, size: u32) -> i32 {
    nfs4_get_frame_probe_stats(out, size)
}

macro_rules! export {
    ($symbol:ident, $wrapper:ident, $n:literal, ($($arg:ident : $ty:ty),*), $ret:ty, $api:path) => {
        #[cfg(target_arch = "x86")]
        #[export_name = concat!("_THRASH_", stringify!($symbol), "@", $n)]
        pub unsafe extern "stdcall" fn $wrapper($($arg: $ty),*) -> $ret {
            $api($($arg),*)
        }

        #[cfg(target_arch = "x86_64")]
        #[export_name = concat!("THRASH_", stringify!($symbol))]
        pub unsafe extern "C" fn $wrapper($($arg: $ty),*) -> $ret {
            $api($($arg),*)
        }
    };
}

export!(about, about_export, 0, (), *const Descriptor, about);
export!(
    createwindow,
    createwindow_export,
    16,
    (a: u32, b: u32, c: u32, d: u32),
    u32,
    createwindow
);
export!(destroywindow, destroywindow_export, 4, (hwnd: u32), u32, destroywindow);
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".globl _thrash_clearwindow_caller",
    "_thrash_clearwindow_caller:",
    "mov eax, [esp]",   // return address
    "mov edx, esp",     // stack snapshot for the load-slide scan
    "push edx",
    "push eax",
    "call {f}",
    "add esp, 8",
    "ret 0",
    f = sym clearwindow_with_caller,
);

#[cfg(target_arch = "x86")]
extern "C" {
    #[link_name = "thrash_clearwindow_caller"]
    fn clearwindow_caller_entry() -> u32;
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn clearwindow_with_caller(caller: usize, stack: usize) -> u32 {
    clearwindow_impl(Some((caller, stack)))
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_clearwindow@0"]
pub unsafe extern "stdcall" fn clearwindow_export() -> u32 {
    // Tail-jump: _thrash_clearwindow_caller captures [esp] as the game's
    // return address.  A plain Rust wrapper may be compiled as call+ret in
    // debug builds, which would change [esp] to a DLL-internal address.
    core::arch::naked_asm!("jmp {f}", f = sym clearwindow_caller_entry);
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_clearwindow"]
pub unsafe extern "C" fn clearwindow_export() -> u32 {
    clearwindow_impl(None)
}

// Retail 0x1001EDC0 / 0x1001EDE0 / 0x1001EDF0 are compatibility ABI entries
// that simply return 1 (the @12 drawlinestrip/drawtrifan/drawtristrip variants
// and the @24 stride-aware readrect/writerect aliases).  Provide them so the
// game's full import set resolves like retail.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_linestrip12_with_caller(caller: usize, count: u32, verts: usize) -> u32 {
    draw_linestrip_impl(count, verts, Some(caller))
}
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawlinestrip@12"]
pub unsafe extern "stdcall" fn drawlinestrip12_export(
    _count: u32,
    _verts: usize,
    _unused: u32,
) -> u32 {
    // Retail 0x1001EDC0 forwards count/verts to the 0x10039060 helper and
    // ignores the third stack argument; only the caller capture is needed.
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 12",
        f = sym draw_linestrip12_with_caller,
    );
}
#[cfg(target_arch = "x86")]
#[export_name = "_THRASH_drawtrifan@12"]
pub unsafe extern "stdcall" fn drawtrifan12_export(_a: u32, _b: u32, _c: u32) -> u32 {
    1
}
#[cfg(target_arch = "x86")]
#[export_name = "_THRASH_drawtristrip@12"]
pub unsafe extern "stdcall" fn drawtristrip12_export(_a: u32, _b: u32, _c: u32) -> u32 {
    1
}
#[cfg(target_arch = "x86")]
#[export_name = "_THRASH_readrect@24"]
pub unsafe extern "stdcall" fn readrect24_export(
    _x: u32,
    _y: u32,
    _w: u32,
    _h: u32,
    _pixels: usize,
    _stride: u32,
) -> u32 {
    1
}
#[cfg(target_arch = "x86")]
#[export_name = "_THRASH_writerect@24"]
pub unsafe extern "stdcall" fn writerect24_export(
    _x: u32,
    _y: u32,
    _w: u32,
    _h: u32,
    _pixels: usize,
    _stride: u32,
) -> u32 {
    1
}
export!(clip, clip_export, 16, (x0: u32, y0: u32, x1: u32, y1: u32), u32, clip);
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawline@8"]
pub unsafe extern "stdcall" fn drawline_export(_a: usize, _b: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 8",
        f = sym draw_line_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawline"]
pub unsafe extern "C" fn drawline_export(a: usize, b: usize) -> u32 {
    draw_line(a, b)
}

// Triangle and line-mesh caller capture (retail 0x1003ABD0 / 0x10038370 /
// 0x10038820 paths).  These replace the macro exports for the x86 build.
#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_tri_with_caller(caller: usize, a: usize, b: usize, c: usize) -> u32 {
    log_draw("tri", 3);
    #[cfg(windows)]
    if gpu::draw_tri_caller(a, b, c, Some(caller)) {
        return 1;
    }
    draw_tri_cpu(a, b, c)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawtri@12"]
pub unsafe extern "stdcall" fn drawtri_export(_a: usize, _b: usize, _c: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push eax",
        "call {f}",
        "add esp, 16",
        "ret 12",
        f = sym draw_tri_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawtri"]
pub unsafe extern "C" fn drawtri_export(a: usize, b: usize, c: usize) -> u32 {
    draw_tri(a, b, c)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_trifan_with_caller(caller: usize, count: u32, verts: usize) -> u32 {
    log_draw("trifan", count);
    #[cfg(windows)]
    if gpu::draw_trifan_caller(count, verts, Some(caller)) {
        return 1;
    }
    draw_trifan_cpu(count, verts)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawtrifan@8"]
pub unsafe extern "stdcall" fn drawtrifan_export(_count: u32, _verts: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 8",
        f = sym draw_trifan_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawtrifan"]
pub unsafe extern "C" fn drawtrifan_export(count: u32, verts: usize) -> u32 {
    draw_trifan(count, verts)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_trimesh_with_caller(
    caller: usize,
    count: u32,
    verts: usize,
    indices: usize,
) -> u32 {
    log_draw("trimesh", count);
    #[cfg(windows)]
    if gpu::draw_trimesh_caller(count, verts, indices, Some(caller)) {
        return 1;
    }
    draw_trimesh_cpu(count, verts, indices)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawtrimesh@12"]
pub unsafe extern "stdcall" fn drawtrimesh_export(
    _count: u32,
    _verts: usize,
    _indices: usize,
) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push eax",
        "call {f}",
        "add esp, 16",
        "ret 12",
        f = sym draw_trimesh_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawtrimesh"]
pub unsafe extern "C" fn drawtrimesh_export(count: u32, verts: usize, indices: usize) -> u32 {
    draw_trimesh(count, verts, indices)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_tristrip_with_caller(caller: usize, count: u32, verts: usize) -> u32 {
    log_draw("tristrip", count);
    #[cfg(windows)]
    if gpu::draw_tristrip_caller(count, verts, Some(caller)) {
        return 1;
    }
    draw_tristrip_cpu(count, verts)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawtristrip@8"]
pub unsafe extern "stdcall" fn drawtristrip_export(_count: u32, _verts: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 8",
        f = sym draw_tristrip_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawtristrip"]
pub unsafe extern "C" fn drawtristrip_export(count: u32, verts: usize) -> u32 {
    draw_tristrip(count, verts)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_linemesh_with_caller(
    caller: usize,
    count: u32,
    verts: usize,
    indices: usize,
) -> u32 {
    log_draw("linemesh", count);
    #[cfg(windows)]
    if gpu::draw_linemesh_caller(count, verts, indices, Some(caller)) {
        return 1;
    }
    1
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawlinemesh@12"]
pub unsafe extern "stdcall" fn drawlinemesh_export(
    _count: u32,
    _verts: usize,
    _indices: usize,
) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push eax",
        "call {f}",
        "add esp, 16",
        "ret 12",
        f = sym draw_linemesh_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawlinemesh"]
pub unsafe extern "C" fn drawlinemesh_export(count: u32, verts: usize, indices: usize) -> u32 {
    draw_linemesh(count, verts, indices)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawlinestrip@8"]
pub unsafe extern "stdcall" fn drawlinestrip_export(_count: u32, _verts: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 8",
        f = sym draw_linestrip_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawlinestrip"]
pub unsafe extern "C" fn drawlinestrip_export(count: u32, verts: usize) -> u32 {
    draw_linestrip(count, verts)
}
#[cfg(target_arch = "x86")]
unsafe extern "C" fn drawsprite_with_caller(caller: usize, obj: usize, vertex: usize) -> u32 {
    #[cfg(windows)]
    {
        let _ = gpu::draw_sprite_caller(obj, vertex, Some(caller));
    }
    let _ = (caller, obj, vertex);
    1
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawsprite@8"]
pub unsafe extern "stdcall" fn drawsprite_export(_obj: usize, _vertex: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+8]",
        "push dword ptr [esp+8]",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 8",
        f = sym drawsprite_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawsprite"]
pub unsafe extern "C" fn drawsprite_export(obj: usize, vertex: usize) -> u32 {
    drawsprite(obj, vertex)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn drawspritemesh_with_caller(
    caller: usize,
    count: u32,
    verts: usize,
    indices: usize,
) -> u32 {
    #[cfg(windows)]
    {
        let _ = gpu::draw_spritemesh_caller(count, verts, indices, Some(caller));
    }
    let _ = (caller, count, verts, indices);
    1
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawspritemesh@12"]
pub unsafe extern "stdcall" fn drawspritemesh_export(
    _count: u32,
    _verts: usize,
    _indices: usize,
) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push eax",
        "call {f}",
        "add esp, 16",
        "ret 12",
        f = sym drawspritemesh_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawspritemesh"]
pub unsafe extern "C" fn drawspritemesh_export(count: u32, verts: usize, indices: usize) -> u32 {
    drawspritemesh(count, verts, indices)
}
export!(drawpoint, drawpoint_export, 4, (v: usize), u32, draw_point);
export!(drawpointstrip, drawpointstrip_export, 8, (count: u32, verts: usize), u32, draw_pointstrip);
export!(drawpointmesh, drawpointmesh_export, 12, (count: u32, verts: usize, indices: usize), u32, draw_pointmesh);
// drawquad/drawquadmesh capture the game return address on x86 so the retail
// 0x1003B640 return-address geometry branches can run (F39/F91).
#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_quad_with_caller(
    caller: usize,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
) -> u32 {
    log_draw("quad", 4);
    #[cfg(windows)]
    if gpu::draw_quad_caller(a, b, c, d, Some(caller)) {
        return 1;
    }
    draw_quad_cpu(a, b, c, d)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawquad@16"]
pub unsafe extern "stdcall" fn drawquad_export(_a: usize, _b: usize, _c: usize, _d: usize) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "push dword ptr [esp+0x10]",
        "push dword ptr [esp+0x10]",
        "push dword ptr [esp+0x10]",
        "push dword ptr [esp+0x10]",
        "push eax",
        "call {f}",
        "add esp, 20",
        "ret 16",
        f = sym draw_quad_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawquad"]
pub unsafe extern "C" fn drawquad_export(a: usize, b: usize, c: usize, d: usize) -> u32 {
    draw_quad(a, b, c, d)
}

#[cfg(target_arch = "x86")]
unsafe extern "C" fn draw_quadmesh_with_caller(
    caller: usize,
    caller_ebp: usize,
    count: u32,
    verts: usize,
    indices: usize,
) -> u32 {
    log_draw("quadmesh", count);
    #[cfg(windows)]
    if gpu::draw_quadmesh_caller(count, verts, indices, Some(caller), caller_ebp) {
        return 1;
    }
    draw_quadmesh_cpu(count, verts, indices)
}

#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_drawquadmesh@12"]
pub unsafe extern "stdcall" fn drawquadmesh_export(
    _count: u32,
    _verts: usize,
    _indices: usize,
) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "mov edx, ebp",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push dword ptr [esp+0x0C]",
        "push edx",
        "push eax",
        "call {f}",
        "add esp, 20",
        "ret 12",
        f = sym draw_quadmesh_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_drawquadmesh"]
pub unsafe extern "C" fn drawquadmesh_export(count: u32, verts: usize, indices: usize) -> u32 {
    draw_quadmesh(count, verts, indices)
}
export!(flushwindow, flushwindow_export, 0, (), u32, flushwindow);
export!(getstate, getstate_export, 4, (key: u32), u32, getstate);
export!(getwindowtexture, getwindowtexture_export, 4, (index: u32), u32, getwindowtexture);
export!(idle, idle_export, 0, (), u32, idle);
export!(init, init_export, 0, (), u32, init);
export!(is, is_export, 0, (), u32, is);
export!(
    lockwindow,
    lockwindow_export,
    0,
    (),
    *mut WindowLock,
    lockwindow
);
export!(pageflip, pageflip_export, 0, (), u32, pageflip);
export!(readrect, readrect_export, 20, (x: u32, y: u32, w: u32, h: u32, pixels: usize), u32, readrect);
export!(restore, restore_export, 0, (), u32, restore);
export!(selectdisplay, selectdisplay_export, 4, (display: u32), u32, selectdisplay);
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_setstate@8"]
pub unsafe extern "stdcall" fn setstate_export(_key: u32, _value: u32) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "mov edx, esp",
        "push edx",
        "push eax",
        "push dword ptr [esp+16]",
        "push dword ptr [esp+16]",
        "call {f}",
        "add esp, 16",
        "ret 8",
        f = sym setstate_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_setstate"]
pub unsafe extern "C" fn setstate_export(key: u32, value: u32) -> u32 {
    setstate(key, value)
}
export!(settexture, settexture_export, 4, (handle: u32), u32, settexture);
export!(setvideomode, setvideomode_export, 12, (mode: u32, pending: u32, depth: u32), u32, setvideomode);
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
#[export_name = "_THRASH_sync@4"]
pub unsafe extern "stdcall" fn sync_export(_kind: u32) -> u32 {
    core::arch::naked_asm!(
        "mov eax, [esp]",
        "mov edx, esp",
        "push dword ptr [esp+4]",
        "push edx",
        "push eax",
        "call {f}",
        "add esp, 12",
        "ret 4",
        f = sym sync_with_caller,
    );
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_sync"]
pub unsafe extern "C" fn sync_export(kind: u32) -> u32 {
    sync(kind)
}
export!(talloc, talloc_export, 20, (w: u32, h: u32, format: u32, palette: u32, state: u32), u32, talloc);
export!(tfree, tfree_export, 4, (handle: u32), u32, tfree);
export!(treset, treset_export, 0, (), u32, treset);
export!(tupdate, tupdate_export, 12, (handle: u32, pixels: usize, flags: u32), u32, tupdate);
export!(
    tupdaterect,
    tupdaterect_export,
    36,
    (
        a: u32,
        b: u32,
        c: u32,
        d: u32,
        e: u32,
        f: u32,
        g: u32,
        h: u32,
        i: u32
    ),
    u32,
    tupdaterect
);
export!(unlockwindow, unlockwindow_export, 4, (lock: usize), u32, unlockwindow);
export!(window, window_export, 4, (index: u32), u32, window);
export!(writerect, writerect_export, 20, (x: u32, y: u32, w: u32, h: u32, pixels: usize), u32, writerect);

#[cfg(test)]
mod readrect_tests {
    use super::*;

    #[test]
    fn readrect_pixel_packing_matches_retail() {
        let mut d = [0u8; 4];
        store_readrect_pixel(&mut d, 0xF8, 0xFC, 0xF8, 0xFF, 32);
        assert_eq!(&d[..4], &[0xF8, 0xFC, 0xF8, 0xFF]);
        store_readrect_pixel(&mut d, 0xF8, 0xFC, 0xF8, 0xFF, 24);
        assert_eq!(&d[..3], &[0xF8, 0xFC, 0xF8]);
        store_readrect_pixel(&mut d, 0xF8, 0xFC, 0xF8, 0xFF, 16);
        assert_eq!(u16::from_le_bytes([d[0], d[1]]), 0xFFFF);
        store_readrect_pixel(&mut d, 0x00, 0x80, 0x00, 0xFF, 16);
        // B=0, G=0x80>>2=32, R=0 -> 0x0400
        assert_eq!(u16::from_le_bytes([d[0], d[1]]), 0x0400);
        store_readrect_pixel(&mut d, 0xF8, 0xF8, 0xF8, 0xFF, 15);
        assert_eq!(u16::from_le_bytes([d[0], d[1]]), 0x7FFF);
    }
}

#[cfg(test)]
mod clearwindow_tests {
    use super::clearwindow_load_slide;

    #[test]
    fn load_slide_detection_matches_sub_1001e230() {
        assert!(!clearwindow_load_slide(None));
        assert!(clearwindow_load_slide(Some((0x4E7A53, 0))));
        assert!(clearwindow_load_slide(Some((0x4E7A6F, 0))));
        assert!(clearwindow_load_slide(Some((0x4E7A8B, 0))));
        // The old pre-4.50 addresses are not accepted as direct matches.
        assert!(!clearwindow_load_slide(Some((0x4E7A13, 0))));

        let mut words = [0u32; 0x31];
        assert!(!clearwindow_load_slide(Some((
            0x123456,
            words.as_ptr() as usize
        ))));
        words[1] = 0x4E7A4D;
        assert!(clearwindow_load_slide(Some((
            0x46CE59,
            words.as_ptr() as usize
        ))));
        words[1] = 0x111111;
        assert!(!clearwindow_load_slide(Some((
            0x46CE58,
            words.as_ptr() as usize
        ))));
        assert!(!clearwindow_load_slide(Some((
            0x46CE59,
            words.as_ptr() as usize
        ))));

        let mut range = [0u32; 0x31];
        range[0x30] = 0x4E79B0;
        assert!(clearwindow_load_slide(Some((
            0x123456,
            range.as_ptr() as usize
        ))));
        range[0x30] = 0x4F73B0 + 0x369;
        assert!(clearwindow_load_slide(Some((
            0x123456,
            range.as_ptr() as usize
        ))));
        range[0x30] = 0x4E79AF;
        assert!(!clearwindow_load_slide(Some((
            0x123456,
            range.as_ptr() as usize
        ))));
    }
}

#[cfg(test)]
mod cpu_texture_tests {
    use super::decode_cpu_texture;

    fn decode(fmt: u32, bytes: &[u8], palette: &[u32]) -> Vec<u8> {
        let w = 1;
        let h = bytes.len() as u32
            / if !palette.is_empty() {
                1
            } else if fmt == 6 {
                4
            } else if matches!(fmt, 1 | 2 | 8 | 9) {
                1
            } else {
                2
            };
        unsafe {
            decode_cpu_texture(
                fmt,
                w,
                h,
                bytes.as_ptr(),
                if palette.is_empty() {
                    std::ptr::null()
                } else {
                    palette.as_ptr()
                },
            )
        }
    }

    #[test]
    fn cpu_decode_matches_retail_formats_bgra() {
        assert_eq!(decode(3, &[0x00, 0x80], &[]), vec![0, 0, 0, 255]);
        assert_eq!(decode(3, &[0xff, 0x7f], &[]), vec![255, 255, 255, 0]);
        assert_eq!(decode(5, &[0x00, 0x80], &[]), vec![0, 0, 0, 255]);
        assert_eq!(decode(4, &[0x00, 0xf8], &[]), vec![0, 0, 255, 255]);
        assert_eq!(decode(11, &[0x00, 0x80], &[]), vec![0, 0, 132, 255]);
        assert_eq!(decode(1, &[0x12], &[]), vec![0x12, 0x12, 0x12, 255]);
        assert_eq!(decode(2, &[0x12], &[]), vec![0x12, 0x12, 0x12, 255]);
        assert_eq!(decode(9, &[0x12], &[]), vec![0x12, 0x12, 0x12, 0x12]);
        assert_eq!(decode(6, &[1, 2, 3, 4], &[]), vec![1, 2, 3, 4]);
        assert_eq!(
            decode(6, &[0x01], &[0xAABBCCDD, 0xFF112233]),
            vec![0x33, 0x22, 0x11, 0xFF]
        );
    }
}
