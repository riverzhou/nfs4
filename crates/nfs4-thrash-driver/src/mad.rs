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
const MOVIE_PRESENT: usize = 0x54_4FC0;
const STREAM_BUFFER: usize = 0x4E_8EDA;
const STREAM_REFILL: usize = 0x4E_8EFA;
/// retail sub_1001EF50: "increase MAD stream backing buffer to 16 MiB".
const EXPECTED_STREAM_BUFFER: [u8; 5] = [0xBA, 0x00, 0x00, 0x10, 0x00];
const PATCH_STREAM_BUFFER: [u8; 5] = [0xBA, 0x00, 0x00, 0x00, 0x01];
/// retail sub_1001EF50: "increase MAD stream refill window to 16 MiB".
const EXPECTED_STREAM_REFILL: [u8; 5] = [0x68, 0x00, 0x00, 0x10, 0x00];
const PATCH_STREAM_REFILL: [u8; 5] = [0x68, 0x00, 0x00, 0x00, 0x01];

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
    // with its own presenter.  The frame source pointer arrives in EAX.
    //
    //   pushad
    //   mov eax, [esp+28]      ; saved EAX (source frame)
    //   push eax
    //   call present_movie
    //   add esp, 4
    //   popad
    //   ret
    let mut code = vec![
        0x60u8, // pushad
        0x8B, 0x44, 0x24, 0x1C, // mov eax, [esp+28]
        0x50, // push eax
        0xE8, 0, 0, 0, 0, // call helper
        0x83, 0xC4, 0x04, // add esp, 4
        0x61, // popad
        0xC3, // ret
    ];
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
    let helper_site = mem as i64 + 11; // E8 at offset 6, rel32 at 7..11
    let rel = (present_movie as usize as i64 - helper_site) as i32;
    code[7..11].copy_from_slice(&rel.to_le_bytes());
    std::ptr::copy_nonoverlapping(code.as_ptr(), mem, code.len());
    FlushInstructionCache(GetCurrentProcess(), mem, code.len());
    let _ = TRAMP.set(mem as usize);
    Some(mem as usize)
}

const GAME_MOVIE_WIDTH: usize = 0x8C_1978;
const GAME_MOVIE_HEIGHT: usize = 0x8C_197C;
const GAME_MOVIE_FORMAT: usize = 0x8C_1980;
const GAME_MOVIE_MODE: usize = 0x8C_1984;
const GAME_YUV_ROW: usize = 0x56070C;
/// sub_5559A0: builds the YUV->RGB565 lookup tables used by sub_56070C.
const GAME_YUV_INIT: usize = 0x5559A0;
/// Source bit depth the movie decoder reports (checked by sub_555C10).
const GAME_YUV_DEPTH: usize = 0x5C_448C;

unsafe fn game_u32(offset: usize) -> u32 {
    *((game_base() + offset - IMAGE_BASE) as *const u32)
}

/// Call one of the game's own routines that expects its arguments in
/// EAX/EDX/EBX (`sub_56070C`: YUV422 row -> packed RGB565 pairs).
#[allow(clippy::too_many_arguments)]
unsafe fn call_yuv_row(src: *const u8, dst: *mut u32, count: u32) {
    let f = (game_base() + GAME_YUV_ROW - IMAGE_BASE) as usize;
    std::arch::asm!(
        "push ebx",
        "push ebp",
        "push esi",
        "push edi",
        "mov ebx, {count}",
        "call {f}",
        "pop edi",
        "pop esi",
        "pop ebp",
        "pop ebx",
        inout("eax") src => _,
        inout("edx") dst => _,
        count = in(reg) count,
        f = in(reg) f,
        out("ecx") _,
        options(nostack, preserves_flags),
    );
}

static FRAME_RGB: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// The game's converter needs the lookup tables built by sub_5559A0; the call
/// that used to do it lives inside the presenter we replaced, so initialise
/// them once ourselves with the same bit depth the game checks (15/16 bpp).
unsafe fn ensure_yuv_tables() {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if DONE.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let depth = *((game_base() + GAME_YUV_DEPTH - IMAGE_BASE) as *const u8);
    let f = (game_base() + GAME_YUV_INIT - IMAGE_BASE) as usize;
    log_line(format!("mad: init YUV tables depth={depth}"));
    std::arch::asm!(
        "push ebx",
        "push ebp",
        "push esi",
        "push edi",
        "call {f}",
        "pop edi",
        "pop esi",
        "pop ebp",
        "pop ebx",
        inout("eax") depth as usize => _,
        f = in(reg) f,
        out("ecx") _,
        out("edx") _,
    );
}

/// Replacement for the game's movie present (call 0x544FC0 at 0x4E8A9D).
///
/// `src` is the frame the movie decoder just produced.  Retail converts it into
/// the locked primary surface (`sub_555C10`/`sub_56070C`) and uploads that
/// surface; we call the game's own YUV422 row converter (so the colours and the
/// packed format match retail exactly) and hand the RGB565 result to the GPU.
pub extern "C" fn present_movie(src: usize) {
    // The presenter runs inside the game's movie loop; presenting may pump
    // messages that could call back into us.  Never re-enter.
    static IN_PRESENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if IN_PRESENT.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            IN_PRESENT.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }
    let _guard = Guard;
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        let width = game_u32(GAME_MOVIE_WIDTH) as usize;
        let height = game_u32(GAME_MOVIE_HEIGHT) as usize;
        let mode = game_u32(GAME_MOVIE_MODE);
        if n < 4 || n % 1200 == 0 {
            log_line(format!(
                "mad: frame #{n} src={src:#x} {width}x{height} mode={mode} fmt={}",
                game_u32(GAME_MOVIE_FORMAT)
            ));
        }
        if src == 0 || width == 0 || height == 0 || width > 4096 || height > 4096 {
            return;
        }
        ensure_yuv_tables();
        // YUV422: four source bytes per two pixels, so one row is width*2 bytes
        // and produces width RGB565 pixels (width*2 bytes).
        let mut rgb = match FRAME_RGB.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        // sub_56070C writes one RGB565 *dword* per two pixels, so a row is
        // exactly width*2 bytes.  Allocating 4 bytes per pixel and indexing by
        // stride 4 squeezed the image into the left half of every row.
        rgb.resize(width * height * 2, 0);
        let row_bytes = width * 2;
        for y in 0..height {
            let src_row = (src + y * row_bytes) as *const u8;
            let dst_row = rgb.as_mut_ptr().add(y * row_bytes) as *mut u32;
            call_yuv_row(src_row, dst_row, (width / 2) as u32);
        }
        // RGB565 pairs -> BGRA for the GPU upload.
        let mut bgra = vec![0u8; width * height * 4];
        for i in 0..width * height {
            let v = *(rgb.as_ptr().add(i * 2) as *const u16);
            let r = ((v >> 11) & 0x1F) as u8;
            let g = ((v >> 5) & 0x3F) as u8;
            let b = (v & 0x1F) as u8;
            bgra[i * 4] = (b << 3) | (b >> 2);
            bgra[i * 4 + 1] = (g << 2) | (g >> 4);
            bgra[i * 4 + 2] = (r << 3) | (r >> 2);
            bgra[i * 4 + 3] = 255;
        }
        drop(rgb);
        // Never fall back to the CPU presenter here: it would create a second
        // Vulkan surface on the same window (ERROR_NATIVE_WINDOW_IN_USE_KHR).
        let _ = crate::gpu::present_cpu_surface(width as u32, height as u32, &bgra);
    }
}

// ---- diagnostic: log MAD file opens (no behavioural change) ----------------
static CF_ORIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static CF_LOG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
const IAT_CREATE_FILE_A: usize = 0x58_F4CC;

extern "system" fn create_file_a_hook(
    name: *const u8,
    access: u32,
    share: u32,
    sa: *mut std::ffi::c_void,
    disposition: u32,
    flags: u32,
    template: isize,
) -> isize {
    let orig = CF_ORIG.load(std::sync::atomic::Ordering::Relaxed);
    if orig == 0 {
        return -1;
    }
    let f: extern "system" fn(
        *const u8,
        u32,
        u32,
        *mut std::ffi::c_void,
        u32,
        u32,
        isize,
    ) -> isize = unsafe { std::mem::transmute(orig) };
    let h = f(name, access, share, sa, disposition, flags, template);
    if !name.is_null() {
        unsafe {
            let mut len = 0usize;
            while len < 260 && *name.add(len) != 0 {
                len += 1;
            }
            let s = std::slice::from_raw_parts(name, len);
            if s.windows(4).any(|w| w.eq_ignore_ascii_case(b".mad")) {
                let n = CF_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n < 40 {
                    log_line(format!(
                        "mad: open {} -> {h:#x}",
                        String::from_utf8_lossy(s)
                    ));
                }
            }
        }
    }
    h
}

unsafe fn install_file_probe() {
    let base = game_base();
    let iat = (base + IAT_CREATE_FILE_A - IMAGE_BASE) as *mut usize;
    let hook = create_file_a_hook as usize;
    if *iat != hook {
        let orig = *iat;
        let mut old = 0u32;
        if VirtualProtect(iat as *mut u8, 4, 0x40, &mut old) != 0 {
            CF_ORIG.store(orig, std::sync::atomic::Ordering::Relaxed);
            *iat = hook;
            let mut ignored = 0u32;
            let _ = VirtualProtect(iat as *mut u8, 4, old, &mut ignored);
            log_line("mad: CreateFileA probe installed");
        }
    }
}

pub fn install() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| unsafe {
        if std::env::var_os("THRASH_MAD_FILES").is_some() {
            install_file_probe();
        }
        // Retail forces the CPU primary surface; THRASH_MAD_GPU keeps the
        // game's own textured movie path instead (debug switch to compare).
        if std::env::var_os("THRASH_MAD_GPU").is_none() {
            patch(
                "CPU MAD presentation",
                PATCH_SELECT_CPU,
                &EXPECTED_SELECT_CPU,
                &PATCH_SELECT_CPU_BYTES,
            );
        }
        // The intro movies are larger than the stock 1 MiB stream buffer; retail
        // raises both the backing buffer and the refill window to 16 MiB.
        patch(
            "MAD stream backing buffer 16 MiB",
            STREAM_BUFFER,
            &EXPECTED_STREAM_BUFFER,
            &PATCH_STREAM_BUFFER,
        );
        patch(
            "MAD stream refill window 16 MiB",
            STREAM_REFILL,
            &EXPECTED_STREAM_REFILL,
            &PATCH_STREAM_REFILL,
        );
        if std::env::var_os("THRASH_MAD_NOHOOK").is_some() {
            log_line("mad: presenter hook disabled (game path)");
            return;
        }
        let Some(tramp) = trampoline() else { return };
        // Hook the movie present *function* (0x544FC0) rather than one call
        // site: the intro sequence reaches it from more than one place (the
        // call at 0x4E8A9D only fires for the first movie).
        let site = game_base() + MOVIE_PRESENT - IMAGE_BASE;
        let current = std::slice::from_raw_parts(site as *const u8, 5);
        let rel = (tramp as i64 - (site as i64 + 5)) as i32;
        let mut bytes = [0xE9u8, 0, 0, 0, 0];
        bytes[1..5].copy_from_slice(&rel.to_le_bytes());
        log_line(format!(
            "mad: presenter entry bytes {:02x?} -> jmp {:#x}",
            current, tramp
        ));
        patch("movie presenter entry", MOVIE_PRESENT, current, &bytes);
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
