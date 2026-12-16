//! Retail vulkana.dll's exe-side patches (THRASH_about -> sub_1001D960).
//!
//! With `[Display] Widescreen=1` retail copies three 4:3 filters in nfs4.exe
//! out of the way and NOPs the VRAM resolution limit so 16:9 / 4K modes are
//! offered in the Screen Size menu:
//!   0x51A4AF  menu dropdown 4:3 check: jz target -> jmp target + nop
//!   0x51A677  mode lookup 4:3 check:   jz target -> jmp target + nop
//!   0x51A4DA  VRAM resolution limit:   jg target -> six nops
//!
//! The retail driver also clears the Z-buffer/headlights disabled bits and
//! installs config-mode tie-breakers; those patches are tracked separately.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::OnceLock;

const IMAGE_BASE: usize = 0x0040_0000;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetCurrentProcess() -> isize;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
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

unsafe fn patch(name: &str, va: usize, expected: &[u8], bytes: &[u8]) -> bool {
    let addr = (game_base() + va - IMAGE_BASE) as *mut u8;
    let current = std::slice::from_raw_parts(addr, expected.len());
    if current == bytes {
        crate::log_line(format!("retail-patch: {name} already active"));
        return true;
    }
    if current != expected {
        crate::log_line(format!(
            "retail-patch: {name} unexpected bytes {:02x?}",
            current
        ));
        return false;
    }
    let mut old = 0u32;
    if VirtualProtect(addr, bytes.len(), 0x40, &mut old) == 0 {
        crate::log_line(format!("retail-patch: {name} VirtualProtect failed"));
        return false;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr, bytes.len());
    FlushInstructionCache(GetCurrentProcess(), addr, bytes.len());
    let mut ignored = 0u32;
    let _ = VirtualProtect(addr, bytes.len(), old, &mut ignored);
    crate::log_line(format!("retail-patch: {name} at {addr:p}"));
    true
}

pub fn apply_widescreen() {
    unsafe {
        // 0x51A4AF: 0F 84 05 FF FF FF (jz 51A3BA) -> E9 06 FF FF FF 90 (jmp 51A3BA)
        patch(
            "menu dropdown 4:3 aspect check",
            0x51A4AF,
            &[0x0F, 0x84, 0x05, 0xFF, 0xFF, 0xFF],
            &[0xE9, 0x06, 0xFF, 0xFF, 0xFF, 0x90],
        );
        // 0x51A677: 0F 84 F6 FE FF FF (jz 51A573) -> E9 F7 FE FF FF 90 (jmp 51A573)
        patch(
            "mode lookup 4:3 aspect check",
            0x51A677,
            &[0x0F, 0x84, 0xF6, 0xFE, 0xFF, 0xFF],
            &[0xE9, 0xF7, 0xFE, 0xFF, 0xFF, 0x90],
        );
        // 0x51A4DA: 0F 8F 08 FF FF FF (jg 51A3E8) -> six nops
        patch(
            "VRAM resolution limit",
            0x51A4DA,
            &[0x0F, 0x8F, 0x08, 0xFF, 0xFF, 0xFF],
            &[0x90, 0x90, 0x90, 0x90, 0x90, 0x90],
        );
    }
}

// ---------------------------------------------------------------------------
// LOD redirects (retail [Misc] FixedCarLOD / FixedTrackLOD, sub_1001B4A0)
//
// Retail rewrites the game's LOD-selection calls with a 5-byte `E8 rel32` that
// points at driver-side functions (sub_1001AF80 for track objects, sub_1001B070
// for the visible car model).  Those wrappers call the original function and
// then clamp the result to the highest detail level (sub_1001AEC0), which is
// what stops the roadside models/textures from popping between LODs.
//
// We do the same: signature-verified patch, redirection into a small stub that
// calls the original and clamps via `lod_clamp`.
// ---------------------------------------------------------------------------

static LOD_ORIG_TRACK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LOD_ORIG_CAR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Force the highest detail level.  Retail refines the middle level with a
/// model-type predicate (`sub_1001AEC0` + `sub_1001AC90`); we always take the
/// maximum, which is strictly at least as detailed and stops the roadside
/// texture/model popping entirely.
extern "C" fn lod_clamp(_result: u32, _a1: u32, _a2: u32) -> u32 {
    2
}

core::arch::global_asm!(
    ".globl _thrash_lod_track_hook",
    "_thrash_lod_track_hook:",
    "push ebx",
    "push esi",
    "push edi",
    "push ebp",
    "pushfd",
    "mov esi, eax",
    "mov edi, edx",
    "mov eax, esi",
    "mov edx, edi",
    "call dword ptr [{orig}]",
    "push edi",
    "push esi",
    "push eax",
    "call {clamp}",
    "add esp, 12",
    "popfd",
    "pop ebp",
    "pop edi",
    "pop esi",
    "pop ebx",
    "ret",
    orig = sym LOD_ORIG_TRACK,
    clamp = sym lod_clamp,
);

core::arch::global_asm!(
    ".globl _thrash_lod_car_hook",
    "_thrash_lod_car_hook:",
    "push ebx",
    "push esi",
    "push edi",
    "push ebp",
    "pushfd",
    "mov esi, eax",
    "mov edi, edx",
    "mov eax, esi",
    "mov edx, edi",
    "call dword ptr [{orig}]",
    "push edi",
    "push esi",
    "push eax",
    "call {clamp}",
    "add esp, 12",
    "popfd",
    "pop ebp",
    "pop edi",
    "pop esi",
    "pop ebx",
    "ret",
    orig = sym LOD_ORIG_CAR,
    clamp = sym lod_clamp,
);

extern "C" {
    fn thrash_lod_track_hook();
    fn thrash_lod_car_hook();
}

/// Rewrite a 5-byte `E8 rel32` call so it targets `hook` instead.
unsafe fn redirect_call(name: &str, va: usize, expected: [u8; 5], hook: usize) -> bool {
    let base = game_base();
    let target = (base + va - IMAGE_BASE) as *mut u8;
    let cur = std::slice::from_raw_parts(target, 5);
    if cur[0] == 0xE8 {
        let rel = i32::from_le_bytes([cur[1], cur[2], cur[3], cur[4]]);
        let dest = (va as isize + 5 + rel as isize) as usize;
        let want = (expected[0] as isize
            + 5
            + i32::from_le_bytes([expected[1], expected[2], expected[3], expected[4]]) as isize)
            as usize;
        if dest != want && dest == hook {
            crate::log_line(format!("retail-patch: {name} already redirected"));
            return true;
        }
    }
    if cur != expected {
        crate::log_line(format!(
            "retail-patch: {name} skipped (unexpected bytes {:02x?})",
            cur
        ));
        return false;
    }
    let rel = hook as isize - (va as isize + 5);
    if rel < i32::MIN as isize || rel > i32::MAX as isize {
        crate::log_line(format!("retail-patch: {name} skipped (hook out of range)"));
        return false;
    }
    let mut bytes = [0u8; 5];
    bytes[0] = 0xE8;
    bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
    if !patch(name, va, &expected, &bytes) {
        return false;
    }
    true
}

/// Install the LOD redirects honouring the retail ini switches.
pub fn apply_lod_fixes(track: bool, car: bool) {
    unsafe {
        if track {
            // call sub_50EF80 (visible object model detail)
            LOD_ORIG_TRACK.store(
                game_base() + 0x50EF80 - IMAGE_BASE,
                std::sync::atomic::Ordering::Relaxed,
            );
            let ok = redirect_call(
                "FixedTrackLOD",
                0x50F43B,
                [0xE8, 0x40, 0xFB, 0xFF, 0xFF],
                thrash_lod_track_hook as usize,
            );
            crate::log_line(format!("retail-patch: FixedTrackLOD applied={ok}"));
        }
        if car {
            // call sub_50F5F0 (visible vehicle model detail)
            LOD_ORIG_CAR.store(
                game_base() + 0x50F5F0 - IMAGE_BASE,
                std::sync::atomic::Ordering::Relaxed,
            );
            let ok = redirect_call(
                "FixedCarLOD",
                0x50FC97,
                [0xE8, 0x54, 0xF9, 0xFF, 0xFF],
                thrash_lod_car_hook as usize,
            );
            crate::log_line(format!("retail-patch: FixedCarLOD applied={ok}"));
        }
    }
}
