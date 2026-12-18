//! Retail universal race projection FOV hook (0x10019E00 / 0x10007530).
//!
//! The game call site 0x51A2EF calls sub_539E60 with an integer FOV degree in
//! its first stack argument.  Retail replaces it with 0x10019E00 which:
//!   pushfd/pushad
//!   push [esp+arg0]  -> call sub_10007530 -> modifed FOV
//!   store modified FOV back to arg0
//!   popad/popfd
//!   jmp original 0x539E60
//!
//! sub_10007530 converts horizontal FOV for a >4:3 race aspect:
//!   half = (fov*0.5)*pi/180; scaled = tan(half)*(w*3)/(h*4);
//!   new = 2*atan(scaled) in degrees, clamped [30,150] and rounded.
//! When game global 0x7C3D5C is set, 90/105 are first reduced by 15.

use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const FOV_HOOK_SITE: usize = 0x51_A2EF;
const FOV_ORIGINAL: usize = 0x53_9E60;
const IMAGE_BASE: usize = 0x0040_0000;

/// Pure portion of sub_10007530.  Inputs are the horizontal FOV in degrees,
/// logical width/height, and whether game global 0x7C3D5C is nonzero.
pub(crate) fn adjust_fov(a1: i32, w: u32, h: u32, pc_7c3d5c_nonzero: bool) -> i32 {
    let mut fov = a1;
    if pc_7c3d5c_nonzero && (fov == 90 || fov == 105) {
        fov -= 15;
    }
    if !(30..=140).contains(&fov) {
        return a1;
    }
    let half = (fov as f32) * 0.5f32 * 0.017453292f32;
    let tan_half = (half as f64).tan() as f32;
    let ratio = (w as f32 * 3.0) / (h as f32 * 4.0);
    let scaled = (tan_half * ratio) as f64;
    let atan = scaled.atan() as f32;
    let deg = (atan * 2.0 * 57.29578f32).clamp(30.0, 150.0);
    (deg + 0.5) as i32
}

extern "C" fn fov_reflow_hook(a1: i32) -> i32 {
    let race = crate::gpu::race_mouse_mapping();
    let (w, h) = crate::gpu::mode_size();
    let out = if !race || w == 0 || h == 0 || 3u64 * w as u64 <= 4u64 * h as u64 {
        a1
    } else {
        let opt = crate::patches::game_global_u32(0x7C_3D5C).unwrap_or(0) != 0;
        adjust_fov(a1, w, h, opt)
    };
    static LOGS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let g = |va: usize| crate::patches::game_global_u32(va).unwrap_or(0);
    let rect = (
        g(0x853A70 + 16),
        g(0x853A70 + 20),
        g(0x853A70 + 24),
        g(0x853A70 + 28),
    );
    static LAST_RECT: std::sync::Mutex<Option<(u32, u32, u32, u32, u32, u32)>> =
        std::sync::Mutex::new(None);
    let mut first = false;
    let mut changed = false;
    if let Ok(mut last) = LAST_RECT.lock() {
        let cur = (rect.0, rect.1, rect.2, rect.3, w, h);
        if last.is_none() {
            first = true;
        } else if *last != Some(cur) {
            changed = true;
        }
        *last = Some(cur);
    }
    if n < 3 || (first && n < 200) || (changed && n < 200) {
        crate::diag_line(format!(
            "[DISPLAY][FOV] n={n} in={a1} out={out} mode={w}x{h} race={race} rect={},{},{},{} screen={}x{} vp={}x{} projH={} projV={}",
            rect.0,
            rect.1,
            rect.2,
            rect.3,
            g(0x8539F8),
            g(0x8539FC),
            g(0x853A08),
            g(0x853A0C),
            f32::from_bits(g(0x5B0950)),
            f32::from_bits(g(0x5B0954))
        ));
    }
    // Also periodically report the time-dependent state while the race runs.
    if n % 120 == 0 && n < 100000 {
        crate::diag_line(format!(
            "[DISPLAY][FOV] tick n={n} in={a1} out={out} rect={},{},{},{}",
            rect.0, rect.1, rect.2, rect.3
        ));
    }
    out
}

static FOV_HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);

/// True when the retail universal projection FOV hook is active (retail
/// byte_110990FC); camera lens scaling skips when this is set.
pub fn installed() -> bool {
    FOV_HOOK_INSTALLED.load(Ordering::SeqCst)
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
        let site = (base + FOV_HOOK_SITE - IMAGE_BASE) as *mut u8;
        let original = (base + FOV_ORIGINAL - IMAGE_BASE) as usize;
        let bytes = std::slice::from_raw_parts(site, 5);
        if bytes[0] != 0xE8 {
            crate::log_line("[DISPLAY] universal projection FOV hook skipped: not CALL.");
            return;
        }
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let target = (site as usize + 5).wrapping_add(rel as isize as usize);
        if target != original {
            crate::log_line(format!(
                "[DISPLAY] universal projection FOV hook skipped: target {:#x} changed.",
                target
            ));
            return;
        }
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x1000, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[DISPLAY] universal projection FOV hook: VirtualAlloc failed.");
            return;
        }
        let mut code: Vec<u8> = vec![
            0x9C, // pushfd
            0x60, // pushad
            0xFF, 0x74, 0x24, 0x28, // push dword [esp+0x28]
            0xE8, 0, 0, 0, 0, // call fov_reflow_hook
            0x83, 0xC4, 0x04, // add esp,4
            0x89, 0x44, 0x24, 0x28, // mov [esp+0x28],eax
            0x61, // popad
            0x9D, // popfd
            0xE9, 0, 0, 0, 0, // jmp original
        ];
        let helper_site = tramp as i64 + 11;
        let rel_hook = (fov_reflow_hook as usize as i64 - helper_site) as i32;
        code[7..11].copy_from_slice(&rel_hook.to_le_bytes());
        let jmp_site = tramp as i64 + 25;
        let rel_jmp = (original as i64 - jmp_site) as i32;
        code[21..25].copy_from_slice(&rel_jmp.to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());
        let mut old = 0u32;
        if VirtualProtect(site, 5, 0x40, &mut old) != 0 {
            let new_rel = (tramp as i64 - (site as i64 + 5)) as i32;
            let mut patch_bytes = [0xE8u8, 0, 0, 0, 0];
            patch_bytes[1..5].copy_from_slice(&new_rel.to_le_bytes());
            std::ptr::copy_nonoverlapping(patch_bytes.as_ptr(), site, 5);
            let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
            let mut ignored = 0u32;
            let _ = VirtualProtect(site, 5, old, &mut ignored);
            FOV_HOOK_INSTALLED.store(true, Ordering::SeqCst);
            crate::log_line(format!(
                "[DISPLAY] universal projection FOV hook installed at 0x51A2EF -> {:#x}.",
                tramp as usize
            ));
        } else {
            crate::log_line("[DISPLAY] universal projection FOV hook: VirtualProtect failed.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::adjust_fov;

    #[test]
    fn fov_projection_matches_sub_10007530() {
        // 4:3 native aspect leaves the angle unchanged.
        assert_eq!(adjust_fov(90, 640, 480, false), 90);
        // 16:9 tan(half)*4/3 -> atan*2 rounded to nearest degree.
        assert_eq!(adjust_fov(90, 1920, 1080, false), 106);
        assert_eq!(adjust_fov(60, 1920, 1080, false), 75);
        // Game global 0x7C3D5C reduces 90/105 by 15 first.
        assert_eq!(adjust_fov(90, 1920, 1080, true), 91);
        assert_eq!(adjust_fov(105, 1920, 1080, true), 106);
        // Out-of-range FOV is returned unchanged (before the 90/105 option).
        assert_eq!(adjust_fov(20, 1920, 1080, false), 20);
        assert_eq!(adjust_fov(141, 1920, 1080, false), 141);
    }
}
