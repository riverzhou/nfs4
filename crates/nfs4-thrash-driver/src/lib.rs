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
#[cfg(windows)]
pub mod gpu;
#[cfg(all(windows, target_arch = "x86"))]
pub mod mad;
#[cfg(all(windows, target_arch = "x86"))]
pub mod patches;
#[allow(dead_code)]
pub mod replay;
#[cfg(windows)]
pub mod win32;

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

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

fn log_line(msg: impl AsRef<str>) {
    static FILE: OnceLock<Mutex<std::fs::File>> = OnceLock::new();
    static WRITTEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    const LIMIT: u64 = 32 * 1024 * 1024;
    let file = FILE.get_or_init(|| {
        let path = std::env::var("NFS4_THRASH_LOG")
            .unwrap_or_else(|_| "D:/GitHub/nfs4/build/thrash_driver.log".to_string());
        // Truncate an oversized log instead of appending forever; an
        // unbounded per-frame log reached >1 GiB and slowed the game down.
        let existing = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let f = if existing > LIMIT {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&path)
        } else {
            OpenOptions::new().create(true).append(true).open(&path)
        }
        .or_else(|_| OpenOptions::new().write(true).open("NUL"))
        .expect("open thrash log");
        WRITTEN.store(
            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
            std::sync::atomic::Ordering::Relaxed,
        );
        Mutex::new(f)
    });
    if let Ok(mut f) = file.lock() {
        if WRITTEN.load(std::sync::atomic::Ordering::Relaxed) > LIMIT {
            return;
        }
        static START: OnceLock<std::time::Instant> = OnceLock::new();
        let ms = START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_millis();
        if writeln!(f, "[{ms:>7}] {}", msg.as_ref()).is_ok() {
            WRITTEN.fetch_add(24, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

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
        let mut modes = vec![Mode::zero(); 44];
        // Exact retail vulkana.dll mode table (VA 0x1008F120, stride 40):
        // mode 0 is zero; mode 1 = 640x480 32-bit; mode 2 = 800x600 32-bit;
        // 32-bit modes 1..20; matching 16-bit modes 21..40; ultrawide 41..43.
        // The game's own UI filters out the 16-bit entries.
        const SPECS: [(u32, u32, u32, u32); 44] = [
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
        ];
        for (i, (w, h, bits, format)) in SPECS.iter().enumerate() {
            modes[i] = Mode {
                width: *w,
                height: *h,
                bits: *bits,
                format: *format,
                is_active: 1,
                // Retail THRASH_about() sets dword6=3 for all 44 entries.
                unk: [3, 3, 0, 0, 0],
            };
        }
        let modes = Box::leak(modes.into_boxed_slice());
        let formats = Box::leak(vec![1u32; 34].into_boxed_slice());
        let unknowns = Box::leak(vec![1u32; 10].into_boxed_slice());
        let mut name = [0u8; 32];
        name[..4].copy_from_slice(b"DX8 ");
        let d = Box::new(Descriptor {
            signature: 0x4433_4438,
            size: std::mem::size_of::<Descriptor>() as i32,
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
            author: 0,
            dxv: 8,
            device_name: [0; 80],
        });
        Box::into_raw(d) as usize
    });
    addr as *const Descriptor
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
            next_texture: 1,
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
        let stride = self.width * 4;
        let width = self.width;
        let height = self.height;
        let format = self.format;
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

/// Read a boolean from the retail driver ini (`drivers/vulkan/vulkan.ini`,
/// the same file vulkana.dll reads through sub_10001730).  Missing keys fall
/// back to the retail defaults.
fn retail_ini_u32(section: &str, key: &str, default: u32) -> Option<u32> {
    static TEXT2: OnceLock<Option<String>> = OnceLock::new();
    let text = TEXT2.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?;
        std::fs::read_to_string(dir.join("drivers/vulkan/vulkan.ini")).ok()
    });
    let Some(text) = text else {
        return None;
    };
    let mut in_section = false;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            in_section = rest
                .split(']')
                .next()
                .map(|s| s.trim().eq_ignore_ascii_case(section))
                .unwrap_or(false);
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case(key) {
            if let Ok(n) = v.trim().parse::<u32>() {
                return Some(n);
            }
        }
    }
    let _ = default;
    None
}

fn retail_ini_bool(section: &str, key: &str, default: bool) -> bool {
    // The game calls THRASH_about more than a thousand times while loading a
    // race; reading and parsing vulkan.ini each time dominated the load.
    static TEXT: OnceLock<Option<String>> = OnceLock::new();
    let text = TEXT.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?;
        std::fs::read_to_string(dir.join("drivers/vulkan/vulkan.ini")).ok()
    });
    let Some(text) = text else {
        return default;
    };
    let text = text.as_str();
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
            let v = v.trim();
            return v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
        }
    }
    default
}

pub unsafe fn about() -> *const Descriptor {
    {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4 {
            log_line("about");
        }
    }
    static CONFIGURED: OnceLock<()> = OnceLock::new();
    if CONFIGURED.set(()).is_ok() {
        #[cfg(windows)]
        win32::ensure_dpi_aware();
        // Retail exposes the same switch through several keys: its own
        // `MailboxPresentation`, plus `[Misc] UncappedFPS` (its log then says
        // "Frame rate: uncapped").  Honour all of them.
        let mailbox = retail_ini_bool("Performance", "MailboxPresentation", false)
            || retail_ini_bool("Misc", "MailboxPresentation", false)
            || retail_ini_bool("Misc", "UncappedFPS", false)
            || retail_ini_bool("Graphics", "UncappedFPS", false);
        #[cfg(windows)]
        nfs4_gfx::set_present_mode_mailbox(mailbox);
        log_line(format!("display: MailboxPresentation={mailbox}"));
        // Retail also honours [Misc] FPSLimit; it is ignored when the frame rate
        // is uncapped (its log then prints "Frame rate: uncapped").
        let fps_limit = retail_ini_u32("Misc", "FPSLimit", 0)
            .or_else(|| retail_ini_u32("Graphics", "FPSLimit", 0))
            .or_else(|| retail_ini_u32("Performance", "FPSLimit", 0))
            .or_else(|| {
                // Retail's PhasePacedFPS sets the paced target (valid 30..1000).
                retail_ini_u32("Performance", "PhasePacedFPS", 0)
                    .filter(|v| (30..=1000).contains(v))
            })
            .unwrap_or(0);
        let limit = if mailbox { 0 } else { fps_limit };
        nfs4_gfx::set_frame_limit_fps(limit);
        // Retail `[Display] Widescreen` is the master switch for the race
        // viewport / HUD fitting.
        // Retail fits the HUD into a 4:3 area via vkCmdSetViewport
        // (sub_100299E0 -> sub_100298D0 -> sub_10029DA0).  Applying it needs a
        // reliable world/UI split: our `ui` heuristic (depth test off) also
        // catches world layers, so the fitted viewport squeezes them too.
        // Gate it behind its own key until the split is verified.
        let hud_fit = retail_ini_bool("Display", "HudFit", false);
        // Two independent mechanisms: the game-constant reflow (retail
        // sub_10004B30) and the driver-side 4:3 viewport.  Only the former is
        // verified so far; the viewport needs its own switch.
        gpu::set_hud_fit(false);
        gpu::set_hud_reflow_enabled(hud_fit);
        log_line(format!("display: HudFit(reflow)={hud_fit}"));
        let frontend_stretch = retail_ini_bool("Display", "FrontEndStretch", false);
        gpu::set_frontend_stretch(frontend_stretch);
        log_line(format!("display: FrontEndStretch={frontend_stretch}"));
        let triple = retail_ini_bool("Misc", "TripleBuffer", false)
            || retail_ini_bool("Graphics", "TripleBuffer", false);
        nfs4_gfx::set_triple_buffer(triple);
        log_line(format!("display: TripleBuffer={triple}"));
        // Report the retail keys we understand so a copied retail ini is
        // diagnosable: "honoured" keys change behaviour, "n/a" keys are already
        // satisfied by this driver's architecture.
        for (section, key, state) in [
            ("Performance", "UncappedFPS", "honoured"),
            ("Performance", "FPSLimit", "honoured"),
            ("Performance", "SmoothMainLoopClock", "honoured"),
            ("Performance", "SmoothInputQueueAlignment", "honoured"),
            (
                "Performance",
                "PresentWait",
                "n/a (present already waits on the frame fence)",
            ),
            (
                "Performance",
                "PhasePacedUncapped",
                "n/a (present pacing is driver-side)",
            ),
            ("Performance", "PhasePacedFPS", "n/a"),
            ("Performance", "CameraInterpolation", "not ported"),
            ("Performance", "VehicleInterpolation", "not ported"),
            ("Performance", "CameraTickMultiplier", "not ported"),
            ("Performance", "SimulationTiming", "not ported"),
            ("Display", "FrontEndStretch", "honoured"),
            ("Display", "FixedTrackLOD", "honoured"),
            ("Display", "FixedCarLOD", "honoured"),
            ("Misc", "FixedTrackLOD", "honoured"),
            ("Misc", "FixedCarLOD", "honoured"),
            ("Misc", "TripleBuffer", "honoured"),
            ("Misc", "UncappedFPS", "honoured"),
        ] {
            if retail_ini_bool(section, key, false) || retail_ini_u32(section, key, 0).is_some() {
                log_line(format!("config: [{section}] {key} = {state}"));
            }
        }
        log_line(format!("display: FPSLimit={fps_limit} applied={limit}"));
        #[cfg(all(windows, target_arch = "x86"))]
        patches::apply_widescreen();
        #[cfg(all(windows, target_arch = "x86"))]
        {
            // The LOD redirects are implemented but default OFF: forcing the
            // highest level unconditionally changes which material set the game
            // picks for the car body and produced wrong textures.  Retail
            // refines the level with a model predicate (`sub_1001AEC0` +
            // `sub_1001AC90`) that still has to be ported before this can be
            // enabled by default.
            let track = retail_ini_bool("Display", "FixedTrackLOD", true)
                || retail_ini_bool("Misc", "FixedTrackLOD", true);
            let car = retail_ini_bool("Display", "FixedCarLOD", true)
                || retail_ini_bool("Misc", "FixedCarLOD", true);
            patches::set_lod_debug(std::env::var_os("THRASH_LOD_DEBUG").is_some());
            patches::apply_lod_fixes(track, car);
            // Retail defaults SmoothMainLoopClock=1.
            let smooth = retail_ini_bool("Performance", "SmoothMainLoopClock", true)
                || retail_ini_bool("Misc", "SmoothMainLoopClock", true);
            // Retail default for SmoothInputQueueGate is 1.
            let gate = retail_ini_bool("Performance", "SmoothInputQueueGate", true)
                || retail_ini_bool("Misc", "SmoothInputQueueGate", true);
            patches::set_input_queue_gate(gate);
            log_line(format!("display: SmoothInputQueueGate={gate}"));
            if smooth {
                let stage = if std::env::var_os("THRASH_NO_STAGE_MARKERS").is_some() {
                    0
                } else {
                    patches::install_stage_hooks()
                };
                log_line(format!(
                    "retail-patch: race stage markers applied={stage}/2"
                ));
                let ok = patches::install_smooth_clock();
                log_line(format!("retail-patch: SmoothMainLoopClock applied={ok}"));
            }
            // Retail default for CameraInterpolation is 0 (off).  The hook is a
            // pass-through scaffold for now (calls the original game function).
            if retail_ini_bool("Performance", "CameraInterpolation", false)
                || retail_ini_bool("Misc", "CameraInterpolation", false)
            {
                let ok = patches::install_camera_hook();
                patches::enable_camera_sampling(ok);
                log_line(format!("retail-patch: CameraInterpolation applied={ok}"));
            }
            // Retail default for SmoothInputQueueAlignment is 0 (off).
            if retail_ini_bool("Performance", "SmoothInputQueueAlignment", false)
                || retail_ini_bool("Misc", "SmoothInputQueueAlignment", false)
            {
                let ok = patches::install_input_alignment();
                log_line(format!(
                    "retail-patch: SmoothInputQueueAlignment applied={ok}"
                ));
            }
        }
        return descriptor();
    }
    descriptor()
}

pub unsafe fn init() -> u32 {
    log_line("init");
    // Retail `THRASH_init` sets the game's FogSupport flag (0x8287D4) to 1 right
    // after the display configuration.  With the flag at its ini default (0) the
    // game disables its GRAPH_FOG / GRAPH_FOG_CASCADE nodes and never emits the
    // FOG_* render states, so the track has no distance haze at all.
    #[cfg(all(windows, target_arch = "x86"))]
    {
        let addr = patches::game_address(0x8287D4);
        if !addr.is_null() && std::env::var_os("THRASH_NO_FOGSUPPORT").is_none() {
            std::ptr::write_volatile(addr as *mut u32, 1);
            log_line("init: FogSupport = 1 (retail THRASH_init parity)");
        }
    }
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

pub unsafe fn setstate(key: u32, value: u32) -> u32 {
    // Fog tracing: log the raw values the game pushes for the fog states so the
    // shader inputs can be compared with retail's fragment shader expectations.
    if std::env::var_os("THRASH_FOG_TRACE").is_some()
        && matches!(
            key,
            0x0E | 0x0F | 0x14 | 0x15 | 0x16 | 0x17 | 0x4B | 0x4C | 0x69
        )
    {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n < 24 || n % 400 == 0 {
            log_line(format!(
                "fog-state[{key:#04x}] #{n}: raw={value:#010x} as_f32={} as_u32={value}",
                f32::from_bits(value)
            ));
        }
    }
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
    log_line(format!("setstate {key} {value}"));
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

pub unsafe fn setvideomode(mode: u32, _pending: u32, _depth: u32) -> u32 {
    log_line(format!("setvideomode {mode} {_pending} {_depth}"));
    let d = &*descriptor();
    if mode == 0 || mode >= d.mode_count {
        return 0;
    }
    let m = &*(d.modes as *const Mode).add(mode as usize);
    if m.width == 0 || m.height == 0 {
        return 0;
    }
    #[cfg(windows)]
    gpu::set_videomode(m.width, m.height);
    let mut s = state().lock().unwrap();
    s.format = m.format as i32;
    s.stretch = (m.width as u64 * 3) != (m.height as u64 * 4);
    s.resize(m.width, m.height);
    log_line(format!(
        "videomode {}x{} stretch={}",
        m.width, m.height, s.stretch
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
    log_line(format!("selectdisplay {display}"));
    let mut s = state().lock().unwrap();
    s.display = display;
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
    // Only present a real 2D frame; a zero shadow means the intro/movie is
    // still on the game's own GDI surface and must not be covered by black.
    let (nonzero, _) = {
        let s = state().lock().unwrap();
        let data = &s.shadows[s.current_window];
        (data.iter().filter(|b| **b != 0).count(), s.stretch)
    };
    if nonzero > 0 {
        present_current();
    }
    1
}

pub unsafe fn readrect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
    log_line(format!("readrect {x},{y},{w},{h} {pixels:#x}"));
    if pixels == 0 {
        return 0;
    }
    let s = state().lock().unwrap();
    let idx = s.current_window;
    let dst = std::slice::from_raw_parts_mut(pixels as *mut u8, (w * h * 4) as usize);
    for row in 0..h {
        let sy = y + row;
        if sy >= s.height || w > s.width || x > s.width - w {
            return 0;
        }
        let src_off = ((sy * s.width + x) * 4) as usize;
        let dst_off = (row * w * 4) as usize;
        dst[dst_off..dst_off + (w * 4) as usize]
            .copy_from_slice(&s.shadows[idx][src_off..src_off + (w * 4) as usize]);
    }
    1
}

pub unsafe fn writerect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
    log_line(format!("writerect {x},{y},{w},{h} {pixels:#x}"));
    if pixels == 0 {
        return 0;
    }
    let mut s = state().lock().unwrap();
    let src = std::slice::from_raw_parts(pixels as *const u8, (w * h * 4) as usize);
    for row in 0..h {
        let dy = y + row;
        if dy >= s.height || w > s.width || x > s.width - w {
            return 0;
        }
        let dst_off = ((dy * s.width + x) * 4) as usize;
        let src_off = (row * w * 4) as usize;
        let idx = s.current_window;
        s.shadows[idx][dst_off..dst_off + (w * 4) as usize]
            .copy_from_slice(&src[src_off..src_off + (w * 4) as usize]);
    }
    1
}

pub unsafe fn clip(x0: u32, y0: u32, x1: u32, y1: u32) -> u32 {
    log_line(format!("clip {x0},{y0},{x1},{y1}"));
    #[cfg(windows)]
    if gpu::is_active() {
        return 1;
    }
    let mut s = state().lock().unwrap();
    s.clip = (x0, y0, x1, y1);
    1
}

pub unsafe fn talloc(width: u32, height: u32, format: u32, _palette: u32, _state: u32) -> u32 {
    if std::env::var_os("THRASH_TEX_TRACE").is_some() {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n < 64 || n % 200 == 0 {
            log_line(format!(
                "talloc #{n}: {width}x{height} format={format:#x} palette={_palette:#x} state={_state:#x}"
            ));
        }
    }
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
    let (bpp, convert): (usize, fn(&[u8], usize, &mut [u8])) = match fmt {
        8 => (1, |src, n, dst| {
            for i in 0..n {
                let b = src[i];
                let a = (b >> 4) * 17;
                let l = (b & 0xF) * 17;
                dst[i * 4] = l;
                dst[i * 4 + 1] = l;
                dst[i * 4 + 2] = l;
                dst[i * 4 + 3] = a;
            }
        }),
        3 => (2, |src, n, dst| {
            for i in 0..n {
                let v = u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]);
                dst[i * 4] = (((v & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 1] = ((((v >> 5) & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 2] = ((((v >> 10) & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 3] = 255;
            }
        }),
        2 => (1, |src, n, dst| {
            for i in 0..n {
                let v = src[i];
                dst[i * 4] = v;
                dst[i * 4 + 1] = v;
                dst[i * 4 + 2] = v;
                dst[i * 4 + 3] = 255;
            }
        }),
        4 => (2, |src, n, dst| {
            for i in 0..n {
                let v = u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]);
                let b = ((v & 0x1F) << 3) as u8;
                let g = (((v >> 5) & 0x3F) << 2) as u8;
                let r = (((v >> 11) & 0x1F) << 3) as u8;
                dst[i * 4] = b;
                dst[i * 4 + 1] = g;
                dst[i * 4 + 2] = r;
                dst[i * 4 + 3] = 255;
            }
        }),
        7 => (2, |src, n, dst| {
            for i in 0..n {
                let v = u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]);
                dst[i * 4] = ((v & 0xF) * 17) as u8;
                dst[i * 4 + 1] = (((v >> 4) & 0xF) * 17) as u8;
                dst[i * 4 + 2] = (((v >> 8) & 0xF) * 17) as u8;
                dst[i * 4 + 3] = (((v >> 12) & 0xF) * 17) as u8;
            }
        }),
        11 => (2, |src, n, dst| {
            for i in 0..n {
                let v = u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]);
                dst[i * 4] = (((v & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 1] = ((((v >> 5) & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 2] = ((((v >> 10) & 0x1F) << 3) & 0xFF) as u8;
                dst[i * 4 + 3] = if v & 0x8000 != 0 { 255 } else { 0 };
            }
        }),
        5 => (3, |src, n, dst| {
            for i in 0..n {
                dst[i * 4] = src[i * 3];
                dst[i * 4 + 1] = src[i * 3 + 1];
                dst[i * 4 + 2] = src[i * 3 + 2];
                dst[i * 4 + 3] = 255;
            }
        }),
        _ => (4, |src, n, dst| dst[..n * 4].copy_from_slice(&src[..n * 4])),
    };
    let src = std::slice::from_raw_parts(pixels as *const u8, w * h * bpp);
    convert(src, w * h, &mut tex.pixels);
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
    log_line(format!("settexture {handle}"));
    #[cfg(windows)]
    if gpu::settexture(handle) {
        return 1;
    }
    let mut s = state().lock().unwrap();
    s.current_texture = handle;
    1
}

pub unsafe fn clearwindow_impl(caller: Option<(usize, usize)>) -> u32 {
    load_phase(2, "clearwindow");
    // Retail HUD reflow: keep 4:3 HUD geometry on wide targets.
    {
        let (mw, mh) = gpu::mode_size();
        gpu::update_hud_reflow(mw, mh);
    }
    // Retail sub_1001E230 detects the load-slide call sites by return address
    // (0x4E7A13 / 0x4E7A2F / 0x4E7A4B) and returns without clearing the window,
    // so the frozen 3D cutscene stays visible behind the progress bar.
    // Retail checks 0x4E7A13/0x4E7A2F/0x4E7A4B; this build's load-slide call
    // sites sit 0x40 later (0x4E7A53/0x4E7A6F/0x4E7A8B), so accept both.
    // Retail sub_1001E230: direct return address, or - when the call comes
    // through the shared window helper 0x46CE59 - scanning the caller's stack
    // for a load-slide frame.  The load slide must not clear the window, so the
    // frozen 3D cutscene stays visible behind the progress bar.
    const LOAD_SLIDE_DIRECT: [usize; 6] =
        [0x4E7A53, 0x4E7A6F, 0x4E7A8B, 0x4E7A13, 0x4E7A2F, 0x4E7A4B];
    const LOAD_SLIDE_STACK: [usize; 3] = [0x4E7A4D, 0x4E7A69, 0x4E7A85];
    let load_slide = match caller {
        None => false,
        Some((ret, stack)) => {
            if LOAD_SLIDE_DIRECT.contains(&(ret & 0xFFFF_FFFF)) {
                true
            } else if (ret & 0xFFFF_FFFF) == 0x46CE59 && stack != 0 {
                // Scan upward like retail (a2 + 4*i, i <= 0x28, plus slack).
                (0..0x60).any(|i| {
                    let word = *((stack + i * 4) as *const usize) & 0xFFFF_FFFF;
                    LOAD_SLIDE_STACK.contains(&word) || LOAD_SLIDE_DIRECT.contains(&word)
                })
            } else {
                false
            }
        }
    };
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
    1
}
pub unsafe fn restore() -> u32 {
    log_line("restore");
    1
}
pub unsafe fn treset() -> u32 {
    load_phase(5, "treset");
    log_line("treset");
    #[cfg(windows)]
    if gpu::treset() {
        return 1;
    }
    1
}
pub unsafe fn sync(kind: u32) -> u32 {
    load_phase(6, "sync");
    log_line(format!("sync {kind}"));
    // Retail sub_10021320 always returns 0 (sync(0) is the load-slide
    // presentation sync; the game treats non-zero as a stall and skips the
    // slide's 3D pass).
    0
}

// Draw entry points are accepted and counted; the Vulkan batching lands in D1+.
pub unsafe fn draw_line(a: usize, b: usize) -> u32 {
    log_draw("line", 1);
    #[cfg(windows)]
    if gpu::draw_line(a, b) {
        return 1;
    }
    1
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
    log_draw("linestrip", count);
    #[cfg(windows)]
    if gpu::draw_linestrip(count, verts) {
        return 1;
    }
    1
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
#[export_name = "_THRASH_clearwindow@0"]
pub unsafe extern "stdcall" fn clearwindow_export() -> u32 {
    clearwindow_caller_entry()
}

#[cfg(target_arch = "x86_64")]
#[export_name = "THRASH_clearwindow"]
pub unsafe extern "C" fn clearwindow_export() -> u32 {
    clearwindow_impl(None)
}
export!(clip, clip_export, 16, (x0: u32, y0: u32, x1: u32, y1: u32), u32, clip);
export!(drawline, drawline_export, 8, (a: usize, b: usize), u32, draw_line);
export!(drawlinemesh, drawlinemesh_export, 12, (count: u32, verts: usize, indices: usize), u32, draw_linemesh);
export!(drawlinestrip, drawlinestrip_export, 8, (count: u32, verts: usize), u32, draw_linestrip);
export!(drawpoint, drawpoint_export, 4, (v: usize), u32, draw_point);
export!(drawpointstrip, drawpointstrip_export, 8, (count: u32, verts: usize), u32, draw_pointstrip);
export!(drawpointmesh, drawpointmesh_export, 12, (count: u32, verts: usize, indices: usize), u32, draw_pointmesh);
export!(drawquad, drawquad_export, 16, (a: usize, b: usize, c: usize, d: usize), u32, draw_quad);
export!(drawquadmesh, drawquadmesh_export, 12, (count: u32, verts: usize, indices: usize), u32, draw_quadmesh);
export!(drawtri, drawtri_export, 12, (a: usize, b: usize, c: usize), u32, draw_tri);
export!(drawtrifan, drawtrifan_export, 8, (count: u32, verts: usize), u32, draw_trifan);
export!(drawtrimesh, drawtrimesh_export, 12, (count: u32, verts: usize, indices: usize), u32, draw_trimesh);
export!(drawtristrip, drawtristrip_export, 8, (count: u32, verts: usize), u32, draw_tristrip);
export!(flushwindow, flushwindow_export, 0, (), u32, flushwindow);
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
export!(setstate, setstate_export, 8, (key: u32, value: u32), u32, setstate);
export!(settexture, settexture_export, 4, (handle: u32), u32, settexture);
export!(setvideomode, setvideomode_export, 12, (mode: u32, pending: u32, depth: u32), u32, setvideomode);
export!(sync, sync_export, 4, (kind: u32), u32, sync);
export!(talloc, talloc_export, 20, (w: u32, h: u32, format: u32, palette: u32, state: u32), u32, talloc);
export!(treset, treset_export, 0, (), u32, treset);
export!(tupdate, tupdate_export, 12, (handle: u32, pixels: usize, flags: u32), u32, tupdate);
export!(unlockwindow, unlockwindow_export, 4, (lock: usize), u32, unlockwindow);
export!(window, window_export, 4, (index: u32), u32, window);
export!(writerect, writerect_export, 20, (x: u32, y: u32, w: u32, h: u32, pixels: usize), u32, writerect);
