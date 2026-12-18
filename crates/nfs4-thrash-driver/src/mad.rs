//! Port of the retail driver's MAD movie patches.
//!
//! The retail driver patches `nfs4.exe` to use the CPU primary surface for MAD
//! movies and hooks the movie-present call.  We do the same:
//!
//! * 0x4E8117: `xor eax,eax; mov [0x81EB44],eax` (CPU primary surface).
//! * 0x4E8A9D: `call 0x544FC0` -> a small trampoline (call-site hook, the
//!   same location retail 0x1001F3F0 uses).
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

const EXPECTED_SELECT_CPU: [u8; 11] = [
    0x8B, 0x45, 0x14, 0xA3, 0x44, 0xEB, 0x81, 0x00, 0x8B, 0x45, 0x10,
];
const PATCH_SELECT_CPU_BYTES: [u8; 11] = [
    0x31, 0xC0, 0xA3, 0x44, 0xEB, 0x81, 0x00, 0x8B, 0x45, 0x10, 0x90,
];
const EXPECTED_MOVIE_CALL: [u8; 5] = [0xE8, 0x1E, 0xC5, 0x05, 0x00];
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
    fn GetLastError() -> u32;
    fn SetLastError(error: u32);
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
    // Retail 0x1001F3F0 has no extra stack argument around the original
    // presenter: it calls the original, then pushf/pusha around the upload
    // helper, popa/popf, and returns with the original's EFLAGS/return value
    // intact.  Keep the raw source pointer in a static (the original presenter
    // uses it only during the call) so the original sees the retail stack
    // shape and no post-popfd stack adjustment can clobber EFLAGS:
    //
    //   mov [MAD_SOURCE], eax
    //   call 0x544FC0          ; original game presenter (EAX=source)
    //   pushfd
    //   pushad
    //   mov eax, [MAD_SOURCE]
    //   push eax
    //   call present_movie     ; our YUY2->GPU upload
    //   add esp, 4
    //   popad
    //   popfd
    //   ret
    static MAD_SOURCE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mut code = vec![
        0xA3u8, 0, 0, 0, 0, // mov [MAD_SOURCE], eax
        0xE8, 0, 0, 0, 0,    // call original presenter (offset 5, next ip 10)
        0x9C, // pushfd
        0x60, // pushad
        0xA1, 0, 0, 0, 0,    // mov eax, [MAD_SOURCE]
        0x50, // push eax
        0xE8, 0, 0, 0, 0, // call present_movie (offset 18, next ip 23)
        0x83, 0xC4, 0x04, // add esp, 4
        0x61, // popad
        0x9D, // popfd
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
    let source_addr = std::ptr::addr_of!(MAD_SOURCE) as usize as u32;
    code[1..5].copy_from_slice(&source_addr.to_le_bytes());
    code[13..17].copy_from_slice(&source_addr.to_le_bytes());
    let orig_site = mem as i64 + 10; // call opcode at 5, next ip at 10
    let rel_orig = (game_base() + ORIGINAL_PRESENT - IMAGE_BASE) as i64 - orig_site;
    code[6..10].copy_from_slice(&(rel_orig as i32).to_le_bytes());
    let helper_site = mem as i64 + 23; // call opcode at 18, next ip at 23
    let rel = (present_movie as usize as i64 - helper_site) as i32;
    code[19..23].copy_from_slice(&rel.to_le_bytes());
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
/// sub_5607DF: 2x horizontal pixel-replicated YUV row -> RGB565.
const GAME_YUV_ROW_SCALE1: usize = 0x5607DF;
/// sub_5608A6: vertical row average + 2x horizontal replication.
const GAME_YUV_ROW_SCALE2_AVG: usize = 0x5608A6;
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
    call_yuv_fn(GAME_YUV_ROW, src, dst, count);
}

unsafe fn call_yuv_fn(va: usize, src: *const u8, dst: *mut u32, count: u32) {
    let f = (game_base() + va - IMAGE_BASE) as usize;
    std::arch::asm!(
        "push ebx",
        "push ebp",
        "push esi",
        "push edi",
        "call ecx",
        "pop edi",
        "pop esi",
        "pop ebp",
        "pop ebx",
        inout("eax") src => _,
        inout("edx") dst => _,
        in("ebx") count,
        inout("ecx") f => _,
    );
}

/// sub_5608A6 signature: EAX=rowA, EDX=rowB, ECX=count, EBX=dest.
unsafe fn call_yuv_pair_avg(va: usize, a: *const u8, b: *const u8, dst: *mut u32, count: u32) {
    let f = (game_base() + va - IMAGE_BASE) as usize;
    std::arch::asm!(
        "push ebx",
        "push ebp",
        "push esi",
        "push edi",
        "call edi",
        "pop edi",
        "pop esi",
        "pop ebp",
        "pop ebx",
        inout("eax") a => _,
        inout("edx") b => _,
        inout("ecx") count => _,
        in("ebx") dst,
        inout("edi") f => _,
    );
}

static FRAME_RGB: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// Retail sub_560982: horizontal 2x interpolation of one YUV422 row
/// (count source dword pairs - 1) into 2*count YUV422 dwords.  Exact
/// carry-free 7-bit byte blending from the game's bit-twiddling routine.
fn movie_hscale_row_982(src: &[u32], out: &mut [u32], count: usize) {
    for i in 0..count {
        let esi = src[i];
        let edi = src[i + 1];
        let ecx = (esi.wrapping_shl(8)) & 0x7F00_0000;
        let merged = (edi & 0x7F7F) | ecx | ((edi >> 8) & 0x007F_0000);
        let avg = merged.wrapping_add(esi) >> 1;
        out[i * 2] = (esi & 0x7F00_7F7F) | ((avg >> 8) & 0x007F_0000);
        out[i * 2 + 1] = ecx | (avg & 0x007F_7F7F);
    }
}

/// Retail sub_5609DE: average two source YUV422 rows and apply the same
/// horizontal 2x interpolation, writing 2*count YUV422 dwords.
fn movie_hscale_row_avg_9de(a: &[u32], b: &[u32], out: &mut [u32], count: usize) {
    let mut prev = (a[0].wrapping_add(b[0]) >> 1) & 0x7F7F_7F7F;
    for i in 0..count {
        let cur = (a[i + 1].wrapping_add(b[i + 1]) >> 1) & 0x7F7F_7F7F;
        let esi = prev;
        let edi = cur;
        let ecx = esi.wrapping_shl(8) & 0x7F00_0000;
        let merged = (edi & 0x7F7F) | ecx | ((edi >> 8) & 0x007F_0000);
        let avg = merged.wrapping_add(esi) >> 1;
        out[i * 2] = (esi & 0x7F00_7F7F) | ((avg >> 8) & 0x007F_0000);
        out[i * 2 + 1] = ecx | (avg & 0x007F_7F7F);
        prev = cur;
    }
}

/// The game's converter needs the lookup tables built by sub_5559A0; the call
/// that used to do it lives inside the presenter we replaced, so initialise
/// them once ourselves with the same bit depth the game checks (15/16 bpp).
unsafe fn ensure_yuv_tables() {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if DONE.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let depth = *((game_base() + GAME_YUV_DEPTH - IMAGE_BASE) as *const u8);
    // Retail sub_555C10 only rebuilds the tables when byte_5C448C differs
    // from dword_9EA9A8; after Fix-066 the original presenter runs first, so
    // normally the tables are already current.
    if game_u32(0x9E_A9A8) == depth as u32 {
        log_line(format!("mad: YUV tables ready depth={depth}"));
        return;
    }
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
    // Retail sub_555C10 stores the depth it just initialized back into
    // dword_9EA9A8 (only after accepting 15/16); mirror that so subsequent
    // calls can skip the rebuild.
    if depth == 15 || depth == 16 {
        std::ptr::write_volatile(
            (game_base() + 0x9E_A9A8 - IMAGE_BASE) as *mut u32,
            depth as u32,
        );
    }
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
        let fmt = game_u32(GAME_MOVIE_FORMAT);
        // Retail sub_555C10 (called after the original presenter when mode==2):
        // fmt 3 performs 2x horizontal interpolation plus vertical row
        // interpolation from the source frame into the 640x480 CPU surface.
        // Reproduce the exact sub_560982/sub_5609DE bit formulas and use the
        // game's sub_56070C for the final YUV->RGB565 conversion.
        let format3 = mode == 2
            && fmt == 3
            && width % 2 == 0
            && width >= 4
            && height >= 2
            && width <= 2048
            && height <= 2048;
        let format12 = mode == 2
            && (fmt == 1 || fmt == 2)
            && width % 2 == 0
            && width >= 2
            && height >= 2
            && width <= 2048
            && height <= 2048;
        let (out_w, out_h) = if format3 || format12 {
            (width * 2, height * 2)
        } else {
            (width, height)
        };
        let mut rgb = match FRAME_RGB.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        rgb.resize(out_w * out_h * 2, 0);
        if format3 {
            let src_dwords = width / 2;
            let count = src_dwords - 1;
            let mut scratch = vec![0u32; src_dwords * 2];
            let src_row_bytes = width * 2;
            let dst_row_bytes = out_w * 2;
            for row in 0..height {
                let src_u32 = (src + row * src_row_bytes) as *const u32;
                let src_slice = std::slice::from_raw_parts(src_u32, src_dwords);
                movie_hscale_row_982(src_slice, &mut scratch, count);
                let dst_even = rgb.as_mut_ptr().add((row * 2) * dst_row_bytes) as *mut u32;
                call_yuv_row(scratch.as_ptr() as *const u8, dst_even, count as u32 * 2);
                if row + 1 < height {
                    let next_u32 = (src + (row + 1) * src_row_bytes) as *const u32;
                    let next_slice = std::slice::from_raw_parts(next_u32, src_dwords);
                    movie_hscale_row_avg_9de(src_slice, next_slice, &mut scratch, count);
                    let dst_odd = rgb.as_mut_ptr().add((row * 2 + 1) * dst_row_bytes) as *mut u32;
                    call_yuv_row(scratch.as_ptr() as *const u8, dst_odd, count as u32 * 2);
                }
            }
        } else if format12 {
            // Retail sub_555C10 a6==1/2 (16bpp destination, 2x scale):
            //   even rows 0..2*height-2 -> sub_5607DF (2x horizontal);
            //   a6==2 odd rows 1..2*height-3 -> sub_5608A6 (vertical row
            //   average + 2x horizontal);
            //   a6==1 leaves odd rows untouched (persistent surface).
            let count = (width / 2) as u32;
            let src_row_bytes = width * 2;
            let dst_row_bytes = out_w * 2;
            for row in 0..height {
                let src_row = (src + row * src_row_bytes) as *const u8;
                let dst_even = rgb.as_mut_ptr().add((row * 2) * dst_row_bytes) as *mut u32;
                call_yuv_fn(GAME_YUV_ROW_SCALE1, src_row, dst_even, count);
                if fmt == 2 && row + 1 < height {
                    let next_row = (src + (row + 1) * src_row_bytes) as *const u8;
                    let dst_odd = rgb.as_mut_ptr().add((row * 2 + 1) * dst_row_bytes) as *mut u32;
                    call_yuv_pair_avg(GAME_YUV_ROW_SCALE2_AVG, src_row, next_row, dst_odd, count);
                }
            }
        } else {
            // YUV422: four source bytes per two pixels, so one row is width*2
            // bytes and produces width RGB565 pixels (width*2 bytes).
            let row_bytes = width * 2;
            for y in 0..height {
                let src_row = (src + y * row_bytes) as *const u8;
                let dst_row = rgb.as_mut_ptr().add(y * row_bytes) as *mut u32;
                call_yuv_row(src_row, dst_row, (width / 2) as u32);
            }
        }
        // RGB565 pairs -> BGRA for the GPU upload.
        let mut bgra = vec![0u8; out_w * out_h * 4];
        for i in 0..out_w * out_h {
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
        let _ = crate::gpu::present_cpu_surface(out_w as u32, out_h as u32, &bgra);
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
    let last_error = unsafe { GetLastError() };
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
    unsafe { SetLastError(last_error) };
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

#[cfg(test)]
mod movie_scale_tests {
    use super::{movie_hscale_row_982, movie_hscale_row_avg_9de};

    #[test]
    fn format3_transform_lengths_and_determinism() {
        let src: Vec<u32> = (0..16)
            .map(|i| 0x1122_3344u32.wrapping_add(i * 0x0101_0101))
            .collect();
        let mut out = vec![0u32; 30];
        movie_hscale_row_982(&src, &mut out, 15);
        assert!(out.iter().all(|v| *v != 0));
        let mut avg = vec![0u32; 30];
        movie_hscale_row_avg_9de(&src, &src, &mut avg, 15);
        let mut again = vec![0u32; 30];
        movie_hscale_row_avg_9de(&src, &src, &mut again, 15);
        assert_eq!(avg, again);
    }

    #[test]
    fn format3_interpolation_clears_each_byte_msb() {
        let src: Vec<u32> = (0..32u32)
            .map(|i| {
                let b = i.wrapping_mul(37).wrapping_add(11);
                b | (b.rotate_left(8) << 8) | (b.rotate_left(16) << 16) | (b.rotate_left(24) << 24)
            })
            .collect();
        let mut out = vec![0u32; 62];
        movie_hscale_row_982(&src, &mut out, 31);
        assert!(out.iter().all(|v| (v & 0x8080_8080) == 0));
        let mut avg = vec![0u32; 62];
        movie_hscale_row_avg_9de(&src, &src, &mut avg, 31);
        assert!(avg.iter().all(|v| (v & 0x8080_8080) == 0));
    }
}

pub fn install() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| unsafe {
        if !crate::patches::game_loaded() {
            log_line("mad: nfs4.exe not loaded; presenter patches skipped");
            return;
        }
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
        // Retail 0x1001F3F0 hooks the *call site* 0x4E8A9D (call 0x544FC0),
        // not the presenter function entry.  Keep 0x544FC0 intact for any
        // other caller and retain retail's EAX source-frame convention.
        let site = game_base() + PATCH_MOVIE_CALL - IMAGE_BASE;
        let rel = (tramp as i64 - (site as i64 + 5)) as i32;
        let mut bytes = [0xE8u8, 0, 0, 0, 0];
        bytes[1..5].copy_from_slice(&rel.to_le_bytes());
        patch(
            "movie presenter call site",
            PATCH_MOVIE_CALL,
            &EXPECTED_MOVIE_CALL,
            &bytes,
        );
    });
}
