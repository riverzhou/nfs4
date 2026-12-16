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

#[allow(dead_code)]
pub mod replay;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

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
        // 1..20: 32-bit; 21..40: 16-bit; 41..43: ultrawide 32/16-bit.
        const SIZES: [(u32, u32); 20] = [
            (640, 480),
            (800, 600),
            (1024, 768),
            (1280, 720),
            (1280, 960),
            (1280, 1024),
            (1366, 768),
            (1600, 900),
            (1600, 1200),
            (1920, 1080),
            (1920, 1200),
            (1920, 1440),
            (2560, 1080),
            (2560, 1440),
            (2560, 1600),
            (3440, 1440),
            (3456, 2160),
            (3840, 2160),
            (5120, 2880),
            (7680, 4320),
        ];
        for (i, (w, h)) in SIZES.iter().enumerate() {
            modes[i + 1] = Mode {
                width: *w,
                height: *h,
                bits: 32,
                format: 6,
                is_active: 1,
                unk: [3, 2, 0, 0, 0],
            };
            modes[i + 21] = Mode {
                width: *w,
                height: *h,
                bits: 16,
                format: 4,
                is_active: 1,
                unk: [3, 2, 0, 0, 0],
            };
        }
        modes[41] = Mode {
            width: 3840,
            height: 1080,
            bits: 32,
            format: 6,
            is_active: 1,
            unk: [3, 2, 0, 0, 0],
        };
        modes[42] = Mode {
            width: 5120,
            height: 1440,
            bits: 32,
            format: 6,
            is_active: 1,
            unk: [3, 2, 0, 0, 0],
        };
        modes[43] = Mode {
            width: 3840,
            height: 1080,
            bits: 16,
            format: 4,
            is_active: 1,
            unk: [3, 2, 0, 0, 0],
        };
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
    _format: u32,
    pixels: Vec<u8>,
}

struct State {
    initialized: bool,
    version: u32,
    width: u32,
    height: u32,
    format: i32,
    shadow: Vec<u8>,
    lock: Option<Box<WindowLock>>,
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
            shadow: vec![0u8; (width * height * 4) as usize],
            lock: None,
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
        self.shadow.resize((width * height * 4) as usize, 0);
        self.clip = (0, 0, width, height);
        if let Some(lock) = &mut self.lock {
            lock.data = self.shadow.as_mut_ptr() as usize;
            lock.stride = width * 4;
            lock.width = width;
            lock.height = height;
        }
    }

    fn make_lock(&mut self) -> *mut WindowLock {
        let data = self.shadow.as_mut_ptr() as usize;
        let stride = self.width * 4;
        let width = self.width;
        let height = self.height;
        let format = self.format;
        let lock = self.lock.get_or_insert_with(|| {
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

pub unsafe fn about() -> *const Descriptor {
    descriptor()
}

pub unsafe fn init() -> u32 {
    let mut s = state().lock().unwrap();
    s.initialized = true;
    1
}

pub unsafe fn is() -> u32 {
    1
}

pub unsafe fn setstate(key: u32, value: u32) -> u32 {
    let mut s = state().lock().unwrap();
    if key == 31 {
        s.version = value;
    }
    s.states.insert(key, value);
    1
}

pub unsafe fn setvideomode(mode: u32, _pending: u32, _depth: u32) -> u32 {
    let d = &*descriptor();
    if mode == 0 || mode >= d.mode_count {
        return 0;
    }
    let m = &*(d.modes as *const Mode).add(mode as usize);
    if m.width == 0 || m.height == 0 {
        return 0;
    }
    let mut s = state().lock().unwrap();
    s.format = m.format as i32;
    s.resize(m.width, m.height);
    1
}

pub unsafe fn window(index: u32) -> u32 {
    let mut s = state().lock().unwrap();
    s.window = index;
    1
}

pub unsafe fn selectdisplay(display: u32) -> u32 {
    let mut s = state().lock().unwrap();
    s.display = display;
    1
}

pub unsafe fn lockwindow() -> *mut WindowLock {
    let mut s = state().lock().unwrap();
    s.make_lock()
}

pub unsafe fn unlockwindow(_lock: usize) -> u32 {
    1
}

pub unsafe fn readrect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
    if pixels == 0 {
        return 0;
    }
    let s = state().lock().unwrap();
    let dst = std::slice::from_raw_parts_mut(pixels as *mut u8, (w * h * 4) as usize);
    for row in 0..h {
        let sy = y + row;
        if sy >= s.height || w > s.width || x > s.width - w {
            return 0;
        }
        let src_off = ((sy * s.width + x) * 4) as usize;
        let dst_off = (row * w * 4) as usize;
        dst[dst_off..dst_off + (w * 4) as usize]
            .copy_from_slice(&s.shadow[src_off..src_off + (w * 4) as usize]);
    }
    1
}

pub unsafe fn writerect(x: u32, y: u32, w: u32, h: u32, pixels: usize) -> u32 {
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
        s.shadow[dst_off..dst_off + (w * 4) as usize]
            .copy_from_slice(&src[src_off..src_off + (w * 4) as usize]);
    }
    1
}

pub unsafe fn clip(x0: u32, y0: u32, x1: u32, y1: u32) -> u32 {
    let mut s = state().lock().unwrap();
    s.clip = (x0, y0, x1, y1);
    1
}

pub unsafe fn talloc(width: u32, height: u32, format: u32, _palette: u32, _state: u32) -> u32 {
    let mut s = state().lock().unwrap();
    let handle = s.next_texture;
    s.next_texture = s.next_texture.wrapping_add(1).max(1);
    s.textures.insert(
        handle,
        Texture {
            width,
            height,
            _format: format,
            pixels: vec![0u8; (width * height * 4) as usize],
        },
    );
    handle
}

pub unsafe fn tupdate(handle: u32, pixels: usize, _flags: u32) -> u32 {
    let mut s = state().lock().unwrap();
    let Some(tex) = s.textures.get_mut(&handle) else {
        return 0;
    };
    if pixels == 0 {
        return 0;
    }
    let n = (tex.width * tex.height * 4) as usize;
    let src = std::slice::from_raw_parts(pixels as *const u8, n);
    tex.pixels.copy_from_slice(src);
    1
}

pub unsafe fn settexture(handle: u32) -> u32 {
    let mut s = state().lock().unwrap();
    s.current_texture = handle;
    1
}

pub unsafe fn clearwindow() -> u32 {
    1
}
pub unsafe fn flushwindow() -> u32 {
    1
}
pub unsafe fn pageflip() -> u32 {
    1
}
pub unsafe fn restore() -> u32 {
    1
}
pub unsafe fn treset() -> u32 {
    1
}
pub unsafe fn sync(_kind: u32) -> u32 {
    1
}

// Draw entry points are accepted and counted; the Vulkan batching lands in D1+.
pub unsafe fn draw_line(_count: u32, _verts: usize) -> u32 {
    1
}
pub unsafe fn draw_linemesh(_count: u32, _verts: usize, _indices: usize) -> u32 {
    1
}
pub unsafe fn draw_linestrip(_count: u32, _verts: usize) -> u32 {
    1
}
pub unsafe fn draw_point(_v: usize) -> u32 {
    1
}
pub unsafe fn draw_pointstrip(_count: u32, _verts: usize) -> u32 {
    1
}
pub unsafe fn draw_pointmesh(_count: u32, _verts: usize, _indices: usize) -> u32 {
    1
}
pub unsafe fn draw_quad(_a: usize, _b: usize, _c: usize, _d: usize) -> u32 {
    1
}
pub unsafe fn draw_quadmesh(_count: u32, _verts: usize, _indices: usize) -> u32 {
    1
}
pub unsafe fn draw_tri(_a: usize, _b: usize, _c: usize) -> u32 {
    1
}
pub unsafe fn draw_trifan(_count: u32, _verts: usize) -> u32 {
    1
}
pub unsafe fn draw_trimesh(_count: u32, _verts: usize, _indices: usize) -> u32 {
    1
}
pub unsafe fn draw_tristrip(_count: u32, _verts: usize) -> u32 {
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
export!(clearwindow, clearwindow_export, 0, (), u32, clearwindow);
export!(clip, clip_export, 16, (x0: u32, y0: u32, x1: u32, y1: u32), u32, clip);
export!(drawline, drawline_export, 8, (count: u32, verts: usize), u32, draw_line);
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
