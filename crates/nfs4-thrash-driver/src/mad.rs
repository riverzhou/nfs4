//! Port of the retail driver's MAD movie patches.
//!
//! The retail driver patches `nfs4.exe` to use the CPU primary surface for MAD
//! movies and hooks the movie-present call.  We do the same:
//!
//! * 0x4E8117: `xor eax,eax; mov [0x81EB44],eax` (CPU primary surface).
//! * 0x4E8A9D: `call 0x544FC0` -> a small trampoline.
//!
//! The trampoline saves the incoming EAX (the destination surface pointer),
//! calls the original presenter, then calls our helper with that pointer.
//! 0x8C1978 / 0x8C197C are the movie width/height used by 0x544FC0.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::OnceLock;

use crate::{log_line, state};

const IMAGE_BASE: usize = 0x0040_0000;
const PATCH_SELECT_CPU: usize = 0x4E_8117;
const PATCH_MOVIE_CALL: usize = 0x4E_8A9D;
const ORIGINAL_PRESENT: usize = 0x54_4FC0;
const GAME_WIDTH: usize = 0x8C_1978;
const GAME_HEIGHT: usize = 0x8C_197C;
const GAME_FORMAT: usize = 0x8C_1980;

const EXPECTED_SELECT_CPU: [u8; 11] = [
    0x8B, 0x45, 0x14, 0xA3, 0x44, 0xEB, 0x81, 0x00, 0x8B, 0x45, 0x10,
];
const PATCH_SELECT_CPU_BYTES: [u8; 11] = [
    0x31, 0xC0, 0xA3, 0x44, 0xEB, 0x81, 0x00, 0x8B, 0x45, 0x10, 0x90,
];
const EXPECTED_MOVIE_CALL: [u8; 5] = [0xE8, 0x1E, 0xC5, 0x05, 0x00];

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetCurrentProcess() -> isize;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, allocation_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
}

fn game_base() -> usize {
    static BASE: OnceLock<usize> = OnceLock::new();
    *BASE.get_or_init(|| unsafe {
        let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
        let h = GetModuleHandleW(name.as_ptr());
        if h == 0 {
            IMAGE_BASE
        } else {
            h as usize
        }
    })
}

unsafe fn patch(name: &str, offset: usize, expected: &[u8], bytes: &[u8]) {
    let addr = (game_base() + offset - IMAGE_BASE) as *mut u8;
    let current = std::slice::from_raw_parts(addr, expected.len());
    if current == bytes {
        log_line(format!("mad: {name} already active"));
        return;
    }
    if current != expected {
        log_line(format!("mad: {name} unexpected bytes {:02x?}", current));
        return;
    }
    let mut old = 0u32;
    if VirtualProtect(addr, bytes.len(), 0x40, &mut old) == 0 {
        log_line(format!("mad: {name} VirtualProtect failed"));
        return;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr, bytes.len());
    FlushInstructionCache(GetCurrentProcess(), addr, bytes.len());
    let mut ignored = 0u32;
    let _ = VirtualProtect(addr, bytes.len(), old, &mut ignored);
    log_line(format!("mad: patched {name} at {addr:p}"));
}

unsafe fn trampoline() -> Option<usize> {
    static TRAMP: OnceLock<usize> = OnceLock::new();
    if let Some(a) = TRAMP.get() {
        return Some(*a);
    }
    // Retail replaces the game's movie present (call 0x544FC0 at 0x4E8A9D)
    // with its own CPU-surface presenter (sub_1001F340 -> sub_10029270):
    // the game has already converted the frame into the locked primary
    // surface, so the driver only has to present that surface.
    //
    //   pushad
    //   call present_movie_shadow
    //   popad
    //   ret
    let mut code = vec![0x60u8, 0xE8, 0, 0, 0, 0, 0x61, 0xC3];
    let mem = VirtualAlloc(
        std::ptr::null_mut(),
        0x1000,
        0x3000, // MEM_COMMIT | MEM_RESERVE
        0x40,   // PAGE_EXECUTE_READWRITE
    );
    if mem.is_null() {
        log_line("mad: VirtualAlloc trampoline failed");
        return None;
    }
    let helper_site = mem as i64 + 6; // next instruction after E8
    let rel = (present_movie_shadow as usize as i64 - helper_site) as i32;
    code[2..6].copy_from_slice(&rel.to_le_bytes());
    std::ptr::copy_nonoverlapping(code.as_ptr(), mem, code.len());
    FlushInstructionCache(GetCurrentProcess(), mem, code.len());
    let _ = TRAMP.set(mem as usize);
    Some(mem as usize)
}

/// Replacement for the game's movie present: present the CPU primary surface
/// the game just finished writing, exactly like retail sub_1001F340.
pub extern "C" fn present_movie_shadow() {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n < 8 || n % 240 == 0 {
        let (w, h, nonzero, first) = {
            let s = state().lock().unwrap();
            let d = &s.shadows[s.current_window];
            let nz = d.iter().filter(|b| **b != 0).count();
            let sample: Vec<u8> = d.iter().take(16).copied().collect();
            (s.width, s.height, nz, sample)
        };
        log_line(format!(
            "mad: present frame #{n} {w}x{h} nonzero={nonzero} head={first:02x?}"
        ));
    }
    unsafe {
        let (w, h, data) = {
            let mut s = state().lock().unwrap();
            s.stretch = false;
            (s.width, s.height, s.shadows[s.current_window].clone())
        };
        if !crate::gpu::present_cpu_surface(w, h, &data) {
            let s = state().lock().unwrap();
            let idx = s.current_window;
            let shadow = s.shadows[idx].clone();
            let (w, h, stretch) = (s.width, s.height, s.stretch);
            drop(s);
            crate::win32::present_shadow(&shadow, w, h, stretch);
        }
    }
}

pub fn install() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| unsafe {
        patch(
            "CPU MAD presentation",
            PATCH_SELECT_CPU,
            &EXPECTED_SELECT_CPU,
            &PATCH_SELECT_CPU_BYTES,
        );
        let Some(tramp) = trampoline() else { return };
        let call_site = game_base() + PATCH_MOVIE_CALL - IMAGE_BASE;
        let rel = (tramp as i64 - (call_site as i64 + 5)) as i32;
        let mut bytes = EXPECTED_MOVIE_CALL;
        bytes[0] = 0xE8;
        bytes[1..5].copy_from_slice(&rel.to_le_bytes());
        patch(
            "CPU MAD presenter hook",
            PATCH_MOVIE_CALL,
            &EXPECTED_MOVIE_CALL,
            &bytes,
        );
    });
}

/// Called by the trampoline with the CPU primary-surface pointer in EAX.
pub extern "C" fn movie_helper(dest: usize) -> u32 {
    unsafe {
        let base = game_base();
        let width = *((base + GAME_WIDTH - IMAGE_BASE) as *const u32);
        let height = *((base + GAME_HEIGHT - IMAGE_BASE) as *const u32);
        let format = *((base + GAME_FORMAT - IMAGE_BASE) as *const u32);
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 8 || n % 120 == 0 {
            log_line(format!(
                "mad frame #{n} dest={dest:#x} {width}x{height} fmt={format}"
            ));
        }
        if n == 0 && std::env::var("NFS4_MAD_DEBUG").is_ok() {
            let table = base + 0x81EB58 - IMAGE_BASE;
            for i in 0..16usize {
                let entry = *((table + i * 8) as *const u32);
                let extra = *((table + i * 8 + 4) as *const u32);
                if entry == dest as u32 {
                    log_line(format!("mad table[{i}] dest={entry:#x} extra={extra:#x}"));
                }
            }
            for off in [-8i32, -4, 4, 8, 12, 16, 20, 24] {
                let addr = (dest as i64 + off as i64) as usize;
                let v = *(addr as *const u32);
                log_line(format!("mad dest{off:+} {v:#x}"));
            }
        }
        if std::env::var("NFS4_MAD_OVERLAY").is_ok() {
            present_dest(dest, width, height, format);
        }
    }
    0
}

unsafe fn present_dest(dest: usize, width: u32, height: u32, format: u32) {
    if dest == 0 || width == 0 || height == 0 || width > 4096 || height > 4096 {
        return;
    }
    // The decoded movie is 320x240, but 0x555C10 writes into the game's
    // 640x480 16-bit CPU primary surface (stride 1280).  Reading it as
    // 320x240 shears every row, which was the vertical striping.
    let (width, height) = (640u32, 480u32);
    let bpp = 2usize;
    let stride = width as usize * bpp;
    let required = stride * height as usize;
    if required == 0 || required > 64 * 1024 * 1024 {
        return;
    }
    let src = std::slice::from_raw_parts(dest as *const u8, required);
    let (dw, dh) = {
        let s = state().lock().unwrap();
        (s.width, s.height)
    };
    if dw == 0 || dh == 0 {
        return;
    }
    let mut s = state().lock().unwrap();
    let idx = s.current_window;
    let shadow = &mut s.shadows[idx];
    for y in 0..dh as usize {
        let sy = (y as u64 * height as u64 / dh as u64) as usize;
        let row = &src[sy * stride..(sy + 1) * stride];
        for x in 0..dw as usize {
            let sx = (x as u64 * width as u64 / dw as u64) as usize;
            let off = (y * dw as usize + x) * 4;
            if bpp == 2 {
                let si = sx * 2;
                if si + 2 <= row.len() {
                    let v = u16::from_le_bytes([row[si], row[si + 1]]);
                    shadow[off] = (((v & 0x1F) << 3) & 0xFF) as u8;
                    shadow[off + 1] = ((((v >> 5) & 0x3F) << 2) & 0xFF) as u8;
                    shadow[off + 2] = ((((v >> 11) & 0x1F) << 3) & 0xFF) as u8;
                    shadow[off + 3] = 255;
                }
            } else {
                let si = sx;
                if si < row.len() {
                    let v = row[si];
                    shadow[off] = v;
                    shadow[off + 1] = v;
                    shadow[off + 2] = v;
                    shadow[off + 3] = 255;
                }
            }
        }
    }
    s.stretch = false;
    drop(s);
    crate::present_current();
}
