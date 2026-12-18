//! Retail 0x10019D60 pre-context wrapper: the only part that affects the
//! final build's pacing state is 0x10019CC0, which - when mode index is 1 and
//! game global MEMORY[0x828FE8]==0 - clears dword_110B3894 and sets
//! dword_11098320.  The rest of the wrapper (camera-pose interpolation,
//! HUD/race viewport reset) is inert when UncappedFPS=0; the original
//! 0x43A6F0 is called with all registers/flags preserved.

use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const IMAGE_BASE: usize = 0x0040_0000;
const HOOK_SITE: usize = 0x511_14B;
const ORIGINAL_TARGET: usize = 0x43A_6F0;
const HUD_STAGE_SITE: usize = 0x511_4DE;
const HUD_STAGE_TARGET: usize = 0x511_320;
/// Retail 0x10019EC0 scene-restore hook install sites (0x1001AB00).
const SCENE_RESTORE_SITES: [(usize, usize, [u8; 5]); 2] = [
    // Both call sites resolve to sub_510E30 (the second site has a
    // different rel32 because the call site address differs).
    (0x511_1A9, 0x510_E30, [0xE8, 0x82, 0xFC, 0xFF, 0xFF]),
    (0x511_1CF, 0x510_E30, [0xE8, 0x5C, 0xFC, 0xFF, 0xFF]),
];

extern "C" fn observe() {
    crate::gpu::pre_context_observe();
}

extern "C" fn observe_post(context: usize) {
    crate::gpu::post_context_pose(context);
}

extern "C" fn scene_restore_after() {
    crate::gpu::scene_restore_after();
}

extern "C" fn hud_stage_before() {
    crate::gpu::hud_stage();
}

/// Retail 0x10019E60 installed at 0x5114DE: run 0x1002A930 before the
/// original HUD stage (`call 0x511320`).
pub fn install_hud_stage_hook() {
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return;
        }
        let site = (base + HUD_STAGE_SITE - IMAGE_BASE) as *mut u8;
        let bytes = std::slice::from_raw_parts(site, 5);
        let expected = [0xE8u8, 0x3D, 0xFE, 0xFF, 0xFF];
        if bytes != expected {
            crate::log_line("[DISPLAY] HUD stage hook skipped: call bytes at 0x5114DE changed.");
            return;
        }
        let original = (base + HUD_STAGE_TARGET - IMAGE_BASE) as usize;
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let target = (site as usize + 5).wrapping_add(rel as isize as usize);
        if target != original {
            crate::log_line(format!(
                "[DISPLAY] HUD stage hook skipped: target {target:#x} != {original:#x}."
            ));
            return;
        }
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x100, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[DISPLAY] HUD stage hook: VirtualAlloc failed.");
            return;
        }
        let mut code = vec![
            0x9C, // pushfd
            0x60, // pushad
            0xE8, 0, 0, 0, 0,    // call hud_stage_before
            0x61, // popad
            0x9D, // popfd
            0xE8, 0, 0, 0, 0,    // call original 0x511320
            0xC3, // ret
        ];
        let rel_before = (hud_stage_before as usize as i64 - (tramp as i64 + 7)) as i32;
        code[3..7].copy_from_slice(&rel_before.to_le_bytes());
        let rel_orig = (original as i64 - (tramp as i64 + 14)) as i32;
        code[10..14].copy_from_slice(&rel_orig.to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());
        let mut old = 0u32;
        if VirtualProtect(site, 5, 0x40, &mut old) == 0 {
            crate::log_line("[DISPLAY] HUD stage hook: VirtualProtect failed.");
            return;
        }
        let new_rel = (tramp as i64 - (site as i64 + 5)) as i32;
        let mut patch = [0xE8u8, 0, 0, 0, 0];
        patch[1..5].copy_from_slice(&new_rel.to_le_bytes());
        std::ptr::copy_nonoverlapping(patch.as_ptr(), site, 5);
        let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
        let mut ignored = 0u32;
        let _ = VirtualProtect(site, 5, old, &mut ignored);
        crate::log_line(format!(
            "[DISPLAY] HUD stage hook installed at 0x5114DE -> {:#x}.",
            tramp as usize
        ));
    }
}

unsafe fn install_scene_restore_hooks(base: usize) {
    let mut patched = 0u32;
    for (site_va, target_va, expected) in SCENE_RESTORE_SITES {
        let site = (base + site_va - IMAGE_BASE) as *mut u8;
        let bytes = std::slice::from_raw_parts(site, 5);
        if bytes != expected {
            crate::log_line(format!(
                "[DISPLAY] scene restore hook skipped: bytes at {site_va:#x} changed."
            ));
            continue;
        }
        let original = (base + target_va - IMAGE_BASE) as usize;
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x100, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[DISPLAY] scene restore hook: VirtualAlloc failed.");
            continue;
        }
        let mut code = vec![
            0xE8, 0, 0, 0, 0,    // call original
            0x9C, // pushfd
            0x60, // pushad
            0xE8, 0, 0, 0, 0,    // call scene_restore_after
            0x61, // popad
            0x9D, // popfd
            0xC3, // ret
        ];
        let rel_orig = (original as i64 - (tramp as i64 + 5)) as i32;
        code[1..5].copy_from_slice(&rel_orig.to_le_bytes());
        let rel_after = (scene_restore_after as usize as i64 - (tramp as i64 + 12)) as i32;
        code[8..12].copy_from_slice(&rel_after.to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());
        let mut old = 0u32;
        if VirtualProtect(site, 5, 0x40, &mut old) == 0 {
            crate::log_line("[DISPLAY] scene restore hook: VirtualProtect failed.");
            continue;
        }
        let new_rel = (tramp as i64 - (site as i64 + 5)) as i32;
        let mut patch = [0xE8u8, 0, 0, 0, 0];
        patch[1..5].copy_from_slice(&new_rel.to_le_bytes());
        std::ptr::copy_nonoverlapping(patch.as_ptr(), site, 5);
        let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
        let mut ignored = 0u32;
        let _ = VirtualProtect(site, 5, old, &mut ignored);
        patched += 1;
    }
    if patched != 0 {
        crate::log_line(format!(
            "[DISPLAY] scene restore hooks installed at {patched}/2 sites."
        ));
    }
}

pub fn install_hook() {
    static ATTEMPTED: AtomicBool = AtomicBool::new(false);
    if ATTEMPTED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return;
        }
        let original = (base + ORIGINAL_TARGET - IMAGE_BASE) as usize;
        let site = (base + HOOK_SITE - IMAGE_BASE) as *mut u8;
        let bytes = std::slice::from_raw_parts(site, 5);
        if bytes[0] != 0xE8 {
            crate::log_line("[DISPLAY] pre-context hook skipped: site is not CALL.");
            return;
        }
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let target = (site as usize + 5).wrapping_add(rel as isize as usize);
        if target != original {
            crate::log_line(format!(
                "[DISPLAY] pre-context hook skipped: target {target:#x} != {original:#x}."
            ));
            return;
        }
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x100, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[DISPLAY] pre-context hook: VirtualAlloc failed.");
            return;
        }
        let mut code: Vec<u8> = vec![
            0x9C, // pushfd
            0x60, // pushad
            0xE8, 0, 0, 0, 0,    // call observe
            0x61, // popad
            0x9D, // popfd
            0x50, // push eax (retail saves the a1 argument &dword_828FE8)
            0xE8, 0, 0, 0, 0,    // call original 0x43A6F0
            0x9C, // pushfd
            0x60, // pushad
            0xFF, 0x74, 0x24, 0x24, // push dword [esp+0x24] (saved a1)
            0xE8, 0, 0, 0, 0, // call observe_post (retail 0x10014210)
            0x83, 0xC4, 0x04, // add esp, 4
            0x61, // popad
            0x9D, // popfd
            0x8D, 0x64, 0x24, 0x04, // lea esp,[esp+4] (does not touch EFLAGS)
            0xC3, // ret
        ];
        let rel_obs = (observe as usize as i64 - (tramp as i64 + 7)) as i32;
        code[3..7].copy_from_slice(&rel_obs.to_le_bytes());
        let rel_orig = (original as i64 - (tramp as i64 + 15)) as i32;
        code[11..15].copy_from_slice(&rel_orig.to_le_bytes());
        let rel_post = (observe_post as usize as i64 - (tramp as i64 + 26)) as i32;
        code[22..26].copy_from_slice(&rel_post.to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());

        let mut old = 0u32;
        if VirtualProtect(site, 5, 0x40, &mut old) == 0 {
            crate::log_line("[DISPLAY] pre-context hook: VirtualProtect failed.");
            return;
        }
        let new_rel = (tramp as i64 - (site as i64 + 5)) as i32;
        let mut patch = [0xE8u8, 0, 0, 0, 0];
        patch[1..5].copy_from_slice(&new_rel.to_le_bytes());
        std::ptr::copy_nonoverlapping(patch.as_ptr(), site, 5);
        let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
        let mut ignored = 0u32;
        let _ = VirtualProtect(site, 5, old, &mut ignored);
        crate::gpu::mark_precontext_hook_active();
        crate::log_line(format!(
            "[DISPLAY] pre-context observe hook installed at 0x51114B -> {:#x}.",
            tramp as usize
        ));
        install_scene_restore_hooks(base);
    }
}

#[cfg(test)]
mod tests {
    use super::SCENE_RESTORE_SITES;

    #[test]
    fn scene_restore_call_targets_match_bytes() {
        for (site, target, bytes) in SCENE_RESTORE_SITES {
            assert_eq!(bytes[0], 0xE8);
            let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
            assert_eq!(
                (site as isize + 5 + rel as isize) as usize,
                target,
                "site {site:#x}"
            );
        }
        assert_eq!(SCENE_RESTORE_SITES[0].1, 0x510_E30);
        assert_eq!(SCENE_RESTORE_SITES[1].1, 0x510_E30);
    }

    #[test]
    fn hud_stage_call_target_matches_retail_bytes() {
        let bytes = [0xE8u8, 0x3D, 0xFE, 0xFF, 0xFF];
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        assert_eq!(
            (super::HUD_STAGE_SITE as isize + 5 + rel as isize) as usize,
            super::HUD_STAGE_TARGET
        );
    }
}
