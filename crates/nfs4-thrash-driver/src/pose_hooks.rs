//! F56/F89/F93 hook installation for the retail camera/pose sampling chain.
//! x86 Windows only; all trampolines preserve the retail register/EFLAGS/stack
//! contracts documented in docs/DRIVER_AUDIT.md.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const IMAGE_BASE: usize = 0x0040_0000;
const SIM_TICK_SITE: usize = 0x51_BD74;
const SIM_TICK_CONTINUE: usize = 0x51_BD7A;
const CAMERA_SOURCE_SITE: usize = 0x51_BD38;
const CAMERA_SOURCE_ORIGINAL: usize = 0x45_D680;
const CAMERA_PATH_SITE: usize = 0x44_1086;
const CAMERA_PATH_CONTINUE: usize = 0x44_108C;
const OBJECT_UPDATE_SITE: usize = 0x44_166A;

static TRACKING_ATTEMPTED: AtomicBool = AtomicBool::new(false);
static SIM_ATTEMPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn sim_tick_callback() {
    crate::pose_runtime::on_sim_tick();
}

extern "C" fn camera_source_window_callback() {
    crate::pose_runtime::on_camera_source_window();
}

extern "C" fn camera_path_done_callback(obj: usize) {
    crate::pose_runtime::on_camera_path_done(obj);
}

extern "C" fn object_update_done_callback(obj: u32, pose_type: u32, slot: u32) {
    crate::pose_runtime::on_object_update_done(obj as usize, pose_type, slot);
}

unsafe fn game_bytes(base: usize, va: usize, len: usize) -> &'static [u8] {
    std::slice::from_raw_parts((base + va - IMAGE_BASE) as *const u8, len)
}

unsafe fn write_protected(site_va: usize, bytes: &[u8]) -> bool {
    let base = crate::patches::game_module_base();
    if base == 0 {
        return false;
    }
    let site = (base + site_va - IMAGE_BASE) as *mut u8;
    let mut old = 0u32;
    if VirtualProtect(site, bytes.len(), 0x40, &mut old) == 0 {
        return false;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), site, bytes.len());
    let _ = FlushInstructionCache(GetCurrentProcess(), site, bytes.len());
    let mut ignored = 0u32;
    let _ = VirtualProtect(site, bytes.len(), old, &mut ignored);
    true
}

unsafe fn alloc_trampoline() -> *mut u8 {
    VirtualAlloc(std::ptr::null_mut(), 0x100, 0x3000, 0x40)
}

/// 0x51BD74: inc dword [0x853B5C]; pushf; pusha; call 0x1000ADB0;
/// popa; popf; jmp 0x51BD7A.  The instruction at the site is replaced by
/// E9 rel32 + NOP (6 bytes).
pub fn install_sim_timing_hook() -> bool {
    if SIM_ATTEMPTED.swap(true, Ordering::SeqCst) {
        return true;
    }
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return false;
        }
        let expected = [0xFFu8, 0x05, 0x5C, 0x3B, 0x85, 0x00];
        if game_bytes(base, SIM_TICK_SITE, 6) != expected {
            crate::log_line("retail-patch: simulation timing hook skipped (site bytes changed).");
            return false;
        }
        let tramp = alloc_trampoline();
        if tramp.is_null() {
            return false;
        }
        let sim_tick_addr = (base + 0x853B5C - IMAGE_BASE) as u32;
        // Replicate the replaced `inc dword ptr [0x853B5C]` (FF 05 abs32)
        // exactly so EFLAGS and the continuation at 0x51BD7A match retail
        // 0x1001A860.
        let mut code: Vec<u8> = vec![
            0xFF, 0x05, 0, 0, 0, 0,    // inc dword ptr [sim tick global]
            0x9C, // pushfd
            0x60, // pushad
            0xE8, 0, 0, 0, 0,    // call sim_tick_callback
            0x61, // popad
            0x9D, // popfd
            0xE9, 0, 0, 0, 0, // jmp continuation 0x51BD7A
        ];
        code[2..6].copy_from_slice(&sim_tick_addr.to_le_bytes());
        let cb = (sim_tick_callback as usize as i64 - (tramp as i64 + 13)) as i32;
        code[9..13].copy_from_slice(&cb.to_le_bytes());
        let cont = (base + SIM_TICK_CONTINUE - IMAGE_BASE) as i64 - (tramp as i64 + 20);
        code[16..20].copy_from_slice(&(cont as i32).to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());
        let site = (base + SIM_TICK_SITE - IMAGE_BASE) as usize;
        let rel = tramp as i64 - (site as i64 + 5);
        let mut patch = [0xE9u8, 0, 0, 0, 0, 0x90];
        patch[1..5].copy_from_slice(&(rel as i32).to_le_bytes());
        if !write_protected(SIM_TICK_SITE, &patch) {
            return false;
        }
        crate::log_line("NFS4 simulation timing hook installed at 0x0051BD74.");
        true
    }
}

/// Install retail 0x10009040/0x100095A0/0x100095B0-equivalent hooks at the
/// three camera tracking sites.  All site bytes are validated before patching.
pub fn install_tracking_hooks() -> bool {
    if TRACKING_ATTEMPTED.swap(true, Ordering::SeqCst) {
        return true;
    }
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return false;
        }
        let e_source = [0xE8u8, 0x43, 0x19, 0xF4, 0xFF];
        let e_path = [0xD9u8, 0x58, 0x18, 0x89, 0xEC, 0x5D];
        let e_update = [0x89u8, 0xEC, 0x5D, 0xC3, 0x8B, 0xC0];
        if game_bytes(base, CAMERA_SOURCE_SITE, 5) != e_source
            || game_bytes(base, CAMERA_PATH_SITE, 6) != e_path
            || game_bytes(base, OBJECT_UPDATE_SITE, 6) != e_update
        {
            crate::log_line(
                "retail-patch: camera tracking sites changed; camera transitions use the previous sampling path.",
            );
            return false;
        }

        // 0x51BD38 call wrapper: pushfd/pushad; call 8F30; popad/popfd;
        // jmp original 0x45D680.
        let t1 = alloc_trampoline();
        if t1.is_null() {
            return false;
        }
        let mut c1: Vec<u8> = vec![0x9C, 0x60, 0xE8, 0, 0, 0, 0, 0x61, 0x9D, 0xE9, 0, 0, 0, 0];
        c1[3..7].copy_from_slice(
            &((camera_source_window_callback as usize as i64 - (t1 as i64 + 7)) as i32)
                .to_le_bytes(),
        );
        let orig1 = (base + CAMERA_SOURCE_ORIGINAL - IMAGE_BASE) as i64 - (t1 as i64 + 14);
        c1[10..14].copy_from_slice(&(orig1 as i32).to_le_bytes());
        std::ptr::copy_nonoverlapping(c1.as_ptr(), t1, c1.len());
        let site1 = base + CAMERA_SOURCE_SITE - IMAGE_BASE;
        let mut p1 = [0xE8u8, 0, 0, 0, 0];
        p1[1..5].copy_from_slice(&((t1 as i64 - (site1 as i64 + 5)) as i32).to_le_bytes());

        // 0x441086 jmp wrapper: fstp [eax+18h]; pushf; pusha; push eax;
        // call 8FB0; add esp,4; popa; popf; mov esp,ebp; pop ebp;
        // jmp 0x44108C.
        let t2 = alloc_trampoline();
        if t2.is_null() {
            return false;
        }
        let mut c2: Vec<u8> = vec![
            0xD9, 0x58, 0x18, // fstp dword ptr [eax+18h]
            0x9C, 0x60, 0x50, // pushfd; pushad; push eax
            0xE8, 0, 0, 0, 0, // call camera_path_done_callback
            0x83, 0xC4, 0x04, // add esp,4
            0x61, 0x9D, // popad; popfd
            0x8B, 0xE5, 0x5D, // mov esp,ebp; pop ebp
            0xE9, 0, 0, 0, 0, // jmp continuation
        ];
        c2[7..11].copy_from_slice(
            &((camera_path_done_callback as usize as i64 - (t2 as i64 + 11)) as i32).to_le_bytes(),
        );
        let orig2 = (base + CAMERA_PATH_CONTINUE - IMAGE_BASE) as i64 - (t2 as i64 + 24);
        c2[20..24].copy_from_slice(&(orig2 as i32).to_le_bytes());
        std::ptr::copy_nonoverlapping(c2.as_ptr(), t2, c2.len());
        let site2 = base + CAMERA_PATH_SITE - IMAGE_BASE;
        let mut p2 = [0xE9u8, 0, 0, 0, 0, 0x90];
        p2[1..5].copy_from_slice(&((t2 as i64 - (site2 as i64 + 5)) as i32).to_le_bytes());

        // 0x44166A jmp wrapper: pushfd; pushad; push [ebp-10h];
        // push [ebp-14h]; push [ebp-0Ch]; call 9060; add esp,0Ch;
        // popad; popfd; mov esp,ebp; pop ebp; ret.
        let t3 = alloc_trampoline();
        if t3.is_null() {
            return false;
        }
        let mut c3: Vec<u8> = vec![
            0x9C, 0x60, 0xFF, 0x75, 0xF0, 0xFF, 0x75, 0xEC, 0xFF, 0x75, 0xF4, 0xE8, 0, 0, 0, 0,
            0x83, 0xC4, 0x0C, 0x61, 0x9D, 0x8B, 0xE5, 0x5D, 0xC3,
        ];
        c3[12..16].copy_from_slice(
            &((object_update_done_callback as usize as i64 - (t3 as i64 + 16)) as i32)
                .to_le_bytes(),
        );
        std::ptr::copy_nonoverlapping(c3.as_ptr(), t3, c3.len());
        let site3 = base + OBJECT_UPDATE_SITE - IMAGE_BASE;
        let mut p3 = [0xE9u8, 0, 0, 0, 0, 0x90];
        p3[1..5].copy_from_slice(&((t3 as i64 - (site3 as i64 + 5)) as i32).to_le_bytes());

        let _ = FlushInstructionCache(GetCurrentProcess(), t1, c1.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), t2, c2.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), t3, c3.len());
        if !write_protected(CAMERA_SOURCE_SITE, &p1)
            || !write_protected(CAMERA_PATH_SITE, &p2)
            || !write_protected(OBJECT_UPDATE_SITE, &p3)
        {
            return false;
        }
        crate::pose_runtime::set_tracking_installed(true);
        crate::pose_runtime::set_camera_tracking_armed(false);
        crate::log_line("NFS4 camera pose tracking hooks installed (51BD38/441086/44166A).");
        true
    }
}
