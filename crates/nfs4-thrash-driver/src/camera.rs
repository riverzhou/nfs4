//! Retail camera projection wrappers (0x10019DA0 / 0x10006F40 / 0x10007260
//! / 0x100074A0 / 0x100068D0).
//!
//! At five camera-projection call sites (0x43A644, 0x43A65E, 0x4D24A8,
//! 0x5449D5, 0x544AB7) the game calls sub_539F80 with an EAX argument.
//! Retail replaces each call with 0x10019DA0:
//!   - pre: 0x10006DD0 (trace) and 0x10007260 (lens scale, only when the
//!     universal projection clamp (byte_110990FC) is off);
//!   - call original 0x539F80;
//!   - post: 0x10006F40 (lens projection normalize), 0x100070A0 (trace),
//!     0x100074A0 (restore lens), 0x100068D0 (FOV after camera setup).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use crate::patches::{game_read_u32_addr, game_write_u32_addr};

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const IMAGE_BASE: usize = 0x0040_0000;
const ORIGINAL_PROJECTION: usize = 0x53_9F80;
const CAMERA_HOOK_SITES: [usize; 5] = [0x43_A644, 0x43_A65E, 0x4D_24A8, 0x54_49D5, 0x54_4AB7];
const SLOT_PRIMARY: usize = 0x66_1950;
const SLOT_SECONDARY: usize = 0x66_1958;
const LENS_OFFSET: usize = 84;
const PROJ_H: usize = 0x5B_0950;
const PROJ_V: usize = 0x5B_0954;

static SAVED_LENS: Mutex<Option<(usize, f32)>> = Mutex::new(None);

fn read_f32(addr: usize) -> Option<f32> {
    game_read_u32_addr(addr).map(f32::from_bits)
}

fn write_f32(addr: usize, value: f32) -> bool {
    game_write_u32_addr(addr, value.to_bits())
}

/// 0x10007260: clamp(0.35, 1.5, (h*4)/(w*3)); w/h zero -> 1.0.
fn camera_lens_scale(w: u32, h: u32) -> f32 {
    if w == 0 || h == 0 {
        return 1.0;
    }
    ((h as f32 * 4.0) / (w as f32 * 3.0)).clamp(0.35, 1.5)
}

fn camera_object(arg: usize) -> Option<(usize, usize)> {
    let slot = game_read_u32_addr(arg + 4)? as usize;
    if slot >= 2 {
        return None;
    }
    let mut obj = game_read_u32_addr(SLOT_SECONDARY + 4 * slot).unwrap_or(0) as usize;
    if obj == 0 {
        obj = game_read_u32_addr(SLOT_PRIMARY + 4 * slot).unwrap_or(0) as usize;
    }
    if obj == 0 {
        None
    } else {
        Some((slot, obj))
    }
}

extern "C" fn camera_pre(arg: usize) {
    if !crate::patches::game_loaded() || arg == 0 || crate::fov::installed() {
        return;
    }
    if !crate::gpu::race_mouse_mapping() {
        return;
    }
    if game_read_u32_addr(arg) == Some(1) {
        return;
    }
    let (mut w, mut h) = crate::gpu::mode_size();
    if w == 0 || h == 0 {
        if let Some((cw, ch)) = crate::win32::client_size() {
            w = cw;
            h = ch;
        }
    }
    let scale = camera_lens_scale(w, h);
    if !(scale <= 0.999_899_98 || scale >= 1.000_1) {
        return;
    }
    let Some((_slot, obj)) = camera_object(arg) else {
        return;
    };
    if game_read_u32_addr(obj) == Some(8) {
        return;
    }
    let Some(lens) = read_f32(obj + LENS_OFFSET) else {
        return;
    };
    if !(lens >= 0.000099999997 && lens <= 100000.0) {
        return;
    }
    if let Ok(mut saved) = SAVED_LENS.lock() {
        *saved = Some((obj, lens));
    }
    write_f32(obj + LENS_OFFSET, lens * scale);
}

extern "C" fn camera_post(arg: usize) {
    if !crate::patches::game_loaded() {
        return;
    }
    {
        static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 8 {
            let obj = camera_object(arg);
            let lens = obj
                .and_then(|(_, o)| read_f32(o + LENS_OFFSET))
                .unwrap_or(f32::NAN);
            crate::diag_line(format!(
                "diag: camerapost #{n} arg={arg:#x} race={} obj={obj:?} lens={lens} H={:?} V={:?}",
                crate::gpu::race_mouse_mapping(),
                read_f32(PROJ_H),
                read_f32(PROJ_V)
            ));
        }
    }
    // 0x10006F40: normalize projection H magnitude to |V| with H's sign.
    // Retail only requires a1 != 0 && sub_10004420(); it is NOT gated by
    // byte_110984B6 (that flag gates the separate 0x100068D0 helper).
    if arg != 0 && crate::gpu::race_mouse_mapping() {
        if let Some((_slot, obj)) = camera_object(arg) {
            if let Some(lens) = read_f32(obj + LENS_OFFSET) {
                if lens.abs() >= 0.000099999997 {
                    if let (Some(h), Some(v)) = (read_f32(PROJ_H), read_f32(PROJ_V)) {
                        let ah = h.abs();
                        let av = v.abs();
                        if ah > 0.000099999997
                            && av > 0.000099999997
                            && ah <= 100000.0
                            && av <= 100000.0
                        {
                            let new_h = if h < 0.0 { -av } else { av };
                            write_f32(PROJ_H, new_h);
                            static LOGS: std::sync::atomic::AtomicU32 =
                                std::sync::atomic::AtomicU32::new(0);
                            if LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6 {
                                crate::diag_line(format!(
                                    "[DISPLAY][CAMH] H {h} -> {new_h} V={v} race={} mode={:?}",
                                    crate::gpu::race_mouse_mapping(),
                                    crate::gpu::mode_size()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    // Retail 0x100068D0 is gated by byte_110984B6 && sub_10004420(); for
    // wide (>4:3) modes its computed clamp is 1.0 and the FOV globals remain
    // unchanged, so only the 0x10006F40 normalization above has observable
    // projection effects.
    // 0x100074A0: restore a lens scaled by camera_pre.
    if let Ok(mut saved) = SAVED_LENS.lock() {
        if let Some((obj, lens)) = saved.take() {
            write_f32(obj + LENS_OFFSET, lens);
        }
    }
    // 0x100068D0: for >4:3 the computed clamp is <=0, so v6=v7=1.0; its only
    // effect is bookkeeping of the post-camera FOV globals, which remain
    // unchanged.  (The branch below the 4:3 check is unreachable here.)
}

/// Build and install the shared 0x10019DA0-equivalent trampoline at the five
/// camera projection call sites.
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
        let original = (base + ORIGINAL_PROJECTION - IMAGE_BASE) as usize;
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x1000, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[DISPLAY] camera projection hook: VirtualAlloc failed.");
            return;
        }
        let mut code: Vec<u8> = vec![
            0x9C, // pushfd
            0x60, // pushad
            0xFF, 0x74, 0x24, 0x1C, // push [esp+0x1c] (saved EAX arg)
            0xE8, 0, 0, 0, 0, // call camera_pre
            0x83, 0xC4, 0x04, // add esp,4
            0x61, // popad
            0x9D, // popfd
            0x50, // push eax (arg copy; original ignores stack args)
            0xE8, 0, 0, 0, 0,    // call original 0x539F80
            0x9C, // pushfd
            0x60, // pushad
            0xFF, 0x74, 0x24, 0x24, // push [esp+0x24] (saved arg copy)
            0xE8, 0, 0, 0, 0, // call camera_post
            0x83, 0xC4, 0x04, // add esp,4
            0x61, // popad
            0x9D, // popfd
            0x83, 0xC4, 0x04, // add esp,4 (drop saved arg copy)
            0xC3, // ret
        ];
        let rel_pre = (camera_pre as usize as i64 - (tramp as i64 + 11)) as i32;
        code[7..11].copy_from_slice(&rel_pre.to_le_bytes());
        let rel_orig = (original as i64 - (tramp as i64 + 22)) as i32;
        code[18..22].copy_from_slice(&rel_orig.to_le_bytes());
        let rel_post = (camera_post as usize as i64 - (tramp as i64 + 33)) as i32;
        code[29..33].copy_from_slice(&rel_post.to_le_bytes());
        std::ptr::copy_nonoverlapping(code.as_ptr(), tramp, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), tramp, code.len());

        let mut patched = 0u32;
        for va in CAMERA_HOOK_SITES {
            let site = (base + va - IMAGE_BASE) as *mut u8;
            let bytes = std::slice::from_raw_parts(site, 5);
            if bytes[0] != 0xE8 {
                continue;
            }
            let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
            let target = (site as usize + 5).wrapping_add(rel as isize as usize);
            if target != original {
                continue;
            }
            let mut old = 0u32;
            if VirtualProtect(site, 5, 0x40, &mut old) != 0 {
                let new_rel = (tramp as i64 - (site as i64 + 5)) as i32;
                let mut patch = [0xE8u8, 0, 0, 0, 0];
                patch[1..5].copy_from_slice(&new_rel.to_le_bytes());
                std::ptr::copy_nonoverlapping(patch.as_ptr(), site, 5);
                let _ = FlushInstructionCache(GetCurrentProcess(), site, 5);
                let mut ignored = 0u32;
                let _ = VirtualProtect(site, 5, old, &mut ignored);
                patched += 1;
            }
        }
        if patched != 0 {
            crate::log_line(format!(
                "[DISPLAY] camera projection hooks installed at {patched}/5 sites -> {:#x}.",
                tramp as usize
            ));
        } else {
            crate::log_line("[DISPLAY] camera projection hooks skipped (no matching sites).");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::camera_lens_scale;

    #[test]
    fn camera_lens_scale_matches_sub_10007260() {
        assert_eq!(camera_lens_scale(0, 1080), 1.0);
        assert_eq!(camera_lens_scale(1920, 0), 1.0);
        assert!((camera_lens_scale(1920, 1080) - 0.75).abs() < 1e-6);
        assert!((camera_lens_scale(1080, 1920) - 1.5).abs() < 1e-6);
        assert!((camera_lens_scale(4096, 100) - 0.35).abs() < 1e-6);
    }
}
