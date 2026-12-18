//! Retail 0x100013E0 / 0x100013B0 map-text queue producer hook.
//!
//! Retail 0x1001B4A0 installs this wrapper at game call site 0x52F782
//! (`call 0x52F420`) when Widescreen is enabled.  The caller's saved ECX
//! marker at `[EBP+8]` is compared with 0x4DDF74 after the original queue
//! append; `byte_110984C0[old_count]` records whether the appended map-text
//! item is the special 0x55B811/0x4DDF74 quad branch.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const IMAGE_BASE: usize = 0x0040_0000;
const HOOK_SITE: usize = 0x52_F782;
const ORIGINAL_TARGET: usize = 0x52_F420;
const QUEUE_COUNT_VA: usize = 0x89_A338;

static MAP_ORIG: AtomicUsize = AtomicUsize::new(0);
static MAP_COUNT: AtomicUsize = AtomicUsize::new(0);
static HOOK_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MARKERS: Mutex<[bool; 512]> = Mutex::new([false; 512]);

extern "C" fn map_text_queue_after(marker: u32, old: u32, new: u32) {
    if old < 0x200 && new == old.wrapping_add(1) {
        if let Ok(mut m) = MARKERS.lock() {
            m[old as usize] = marker == 0x4D_DF74;
        }
    }
}

core::arch::global_asm!(
    ".globl _thrash_map_text_producer",
    "_thrash_map_text_producer:",
    // Entry: [esp]=return address, [esp+4..0xC]=3 stdcall arguments,
    // ECX=caller ECX (game stores its marker in the caller frame at [EBP+8]).
    "push ecx",
    "mov eax, dword ptr [{cnt}]",
    "mov ecx, dword ptr [eax]",
    "xchg ecx, [esp]",
    "push dword ptr [esp+0x10]",
    "push dword ptr [esp+0x10]",
    "push dword ptr [esp+0x10]",
    "mov eax, dword ptr [{orig}]",
    "call eax",
    "pushfd",
    "pushad",
    "mov eax, dword ptr [{cnt}]",
    "mov eax, dword ptr [eax]",
    "mov edx, dword ptr [esp+0x24]",
    "push eax",
    "push edx",
    "push dword ptr [ebp+8]",
    "call {after}",
    "add esp, 12",
    "popad",
    "popfd",
    "add esp, 4",
    "ret 0x0C",
    orig = sym MAP_ORIG,
    cnt = sym MAP_COUNT,
    after = sym map_text_queue_after,
);

extern "C" {
    fn thrash_map_text_producer();
}

pub fn marker(index: u32) -> bool {
    if index >= 0x200 {
        return false;
    }
    MARKERS.lock().map(|m| m[index as usize]).unwrap_or(false)
}

pub fn clear_marker(index: u32) {
    if index >= 0x200 {
        return;
    }
    if let Ok(mut m) = MARKERS.lock() {
        m[index as usize] = false;
    }
}

/// Retail `_THRASH_drawquadmesh@12` stack validation for caller 0x55B811
/// (0x1001E6F0 lines 0x1001E705..0x1001E78C).  Returns the queue index when
/// `byte_110984C0[idx]` is set.  The caller must be the EBP value at entry to
/// the wrapper (the saved EBP chain is `[EBP]`, and `[ [EBP] ] - 8` holds the
/// map-text queue index).
pub unsafe fn lookup_drawquadmesh_marker(caller: u32, ebp: usize) -> Option<u32> {
    if caller != 0x55B8_11 || !HOOK_ACTIVE.load(Ordering::Relaxed) || ebp == 0 {
        return None;
    }
    let low: usize;
    let high: usize;
    core::arch::asm!("mov {}, fs:[8]", out(reg) low);
    core::arch::asm!("mov {}, fs:[4]", out(reg) high);
    // `ebp` is the game's EBP captured at wrapper entry; retail 0x1001E6F0
    // compares this value (`savedregs = [ebp]` after its own push ebp) against
    // the stack range, then walks `v6 = *savedregs` one level deeper.
    let savedregs = ebp;
    if savedregs & 3 != 0
        || savedregs < low
        || savedregs >= high
        || high.wrapping_sub(savedregs) < 0x18
    {
        return None;
    }
    if *((savedregs + 0x14) as *const u32) != 0x52F8E7 {
        return None;
    }
    let edx = *(savedregs as *const u32) as usize;
    if edx & 3 != 0 || edx <= savedregs || edx >= high || edx.wrapping_sub(low) < 8 {
        return None;
    }
    let idx = *((edx - 8) as *const u32);
    if idx >= 0x200 || !marker(idx) {
        return None;
    }
    Some(idx)
}

pub fn hook_active() -> bool {
    HOOK_ACTIVE.load(Ordering::Relaxed)
}

pub fn install_hook() -> bool {
    static ATTEMPTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ATTEMPTED.swap(true, Ordering::SeqCst) {
        return true;
    }
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return false;
        }
        let site = (base + HOOK_SITE - IMAGE_BASE) as *mut u8;
        let bytes = std::slice::from_raw_parts(site, 5);
        if bytes[0] != 0xE8 {
            crate::log_line("[DISPLAY] map-text queue producer hook skipped: not CALL.");
            return false;
        }
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let target = (site as usize + 5).wrapping_add(rel as isize as usize);
        let original = base + ORIGINAL_TARGET - IMAGE_BASE;
        if target != original {
            crate::log_line(format!(
                "[DISPLAY] map-text queue producer hook skipped: target {:#x} != {:#x}.",
                target, original
            ));
            return false;
        }
        MAP_ORIG.store(original, Ordering::Relaxed);
        MAP_COUNT.store(base + QUEUE_COUNT_VA - IMAGE_BASE, Ordering::Relaxed);
        let hook = thrash_map_text_producer as usize;
        let rel_hook = (hook as i64 - (site as i64 + 5)) as i32;
        let mut patch = [0xE8u8, 0, 0, 0, 0];
        patch[1..5].copy_from_slice(&rel_hook.to_le_bytes());
        let mut old = 0u32;
        if VirtualProtect(site, 5, 0x40, &mut old) == 0 {
            crate::log_line("[DISPLAY] map-text queue producer hook: VirtualProtect failed.");
            return false;
        }
        std::ptr::copy_nonoverlapping(patch.as_ptr(), site, 5);
        let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
        let mut ignored = 0u32;
        let _ = VirtualProtect(site, 5, old, &mut ignored);
        HOOK_ACTIVE.store(true, Ordering::Relaxed);
        crate::log_line("NFS4 map-text queue producer hook installed at 0x0052F782.");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{clear_marker, map_text_queue_after, marker, HOOK_SITE, ORIGINAL_TARGET};

    #[test]
    fn hook_site_call_target_matches_retail_bytes() {
        let bytes = [0xE8u8, 0x99, 0xFC, 0xFF, 0xFF];
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        assert_eq!(
            (HOOK_SITE as isize + 5 + rel as isize) as usize,
            ORIGINAL_TARGET
        );
    }

    #[test]
    fn queue_marker_records_only_contiguous_in_range_items() {
        clear_marker(3);
        assert!(!marker(3));
        map_text_queue_after(0x4D_DF74, 3, 4);
        assert!(marker(3));
        map_text_queue_after(0x4D_DF74, 3, 5);
        assert!(marker(3));
        clear_marker(3);
        map_text_queue_after(0x4D_DF74, 3, 5);
        assert!(!marker(3));
        map_text_queue_after(0x1234, 2, 3);
        assert!(!marker(2));
        map_text_queue_after(0x4D_DF74, 0x200, 0x201);
        assert!(!marker(0x200));
    }
}
