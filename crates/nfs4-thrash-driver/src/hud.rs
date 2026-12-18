//! HUD 4:3 reflow / native constant scaling (retail 0x10004490..0x10004F30).
//!
//! Retail installs a hook at game call site 0x4CE7AB which calls
//! sub_10004F30(1) after the HUD layout load, scaling the native tach needle
//! constants, speedometer dial width, event-text auto scale, font unit metrics
//! and the 16x5 font metric table for a >4:3 logical resolution.  We invoke
//! the same scaling at pageflip with force=false, so it runs once per logical
//! resolution change and restores when widescreen is disabled.

use std::sync::Mutex;

use crate::patches::{game_global_u32, game_set_u32, game_set_u32_protected};

const TACH_INNER: usize = 0x59_9953;
const TACH_LENGTH: usize = 0x59_9997;
const TACH_NEEDLE: usize = 0x59_999B;
const SPEED_DIAL: usize = 0x59_98CB;
const EVENT_AUTO: usize = 0x59_F8D6;
const HUD_NATIVE_W: usize = 0x85_3A98;
const HUD_NATIVE_H: usize = 0x85_3A9C;
const SPEED_SIG1: usize = 0x4D_3458;
const SPEED_SIG2: usize = 0x4D_345C;
const FONT_X: usize = 0x7C_B084;
const FONT_Y: usize = 0x7C_B088;
const FONT_TABLE: usize = 0x7C_B0BC;

const EXPECT_INNER: f32 = 0.0015625;
const EXPECT_LENGTH: f32 = 21.333334;
const EXPECT_NEEDLE: f32 = 4.0;

#[derive(Default)]
struct HudState {
    tach_captured: bool,
    tach_inner: f32,
    tach_length: f32,
    tach_needle: f32,
    speed_captured: bool,
    speed_orig: f32,
    speed_written: f32,
    event_orig: f32,
    event_w: u32,
    event_h: u32,
    font_w: u32,
    font_units_orig: Option<[f32; 5]>,
    font_h: u32,
    layout_w: u32,
    layout_h: u32,
}

static HUD: Mutex<Option<HudState>> = Mutex::new(None);

fn rd_f32(va: usize) -> Option<f32> {
    game_global_u32(va).map(f32::from_bits)
}

fn wr_f32(va: usize, v: f32) {
    game_set_u32(va, v.to_bits());
}

fn wr_f32_protected(va: usize, v: f32) {
    let _ = game_set_u32_protected(va, v.to_bits());
}

fn finite(v: f32) -> bool {
    v.is_finite()
}

fn approx(a: f32, b: f32, tol: f32) -> bool {
    finite(a) && (a - b).abs() <= tol
}

fn tach_values_match_expected(v: (f32, f32, f32)) -> bool {
    approx(v.0, EXPECT_INNER, 0.00001)
        && approx(v.1, EXPECT_LENGTH, 0.02)
        && approx(v.2, EXPECT_NEEDLE, 0.02)
}

fn read_tach() -> (f32, f32, f32) {
    (
        rd_f32(TACH_INNER).unwrap_or(0.0),
        rd_f32(TACH_LENGTH).unwrap_or(0.0),
        rd_f32(TACH_NEEDLE).unwrap_or(0.0),
    )
}

/// Retail 0x100047E0: scale only the inner tach width; the length and needle
/// width are preserved but written back.
fn tach_reflow(st: &mut HudState, scale: f32) {
    let cur = read_tach();
    if !finite(cur.0) || !finite(cur.1) || !finite(cur.2) {
        return;
    }
    if !st.tach_captured {
        if !tach_values_match_expected(cur) {
            crate::log_line("[HUD][TACH] Native needle signature mismatch; reflow skipped.");
            return;
        }
        st.tach_inner = cur.0;
        st.tach_length = cur.1;
        st.tach_needle = cur.2;
        st.tach_captured = true;
    }
    let target = (st.tach_inner * scale, st.tach_length, st.tach_needle);
    if !approx(cur.0, target.0, 0.00001)
        || !approx(cur.1, target.1, 0.02)
        || !approx(cur.2, target.2, 0.02)
    {
        wr_f32_protected(TACH_INNER, target.0);
        wr_f32_protected(TACH_LENGTH, target.1);
        wr_f32_protected(TACH_NEEDLE, target.2);
    }
}

fn speed_reflow(st: &mut HudState, scale: f32) -> bool {
    let Some(cur) = rd_f32(SPEED_DIAL) else {
        return false;
    };
    if !finite(cur) || cur <= 0.0 || cur > 1.0 {
        return false;
    }
    if scale == 1.0 && !st.speed_captured {
        return true;
    }
    if !st.speed_captured {
        let sig1 = game_global_u32(SPEED_SIG1).unwrap_or(0);
        let sig2 = game_global_u32(SPEED_SIG2).unwrap_or(0) & 0xFF;
        if sig1 != 0x98CB_05D9 || sig2 != 0x59 || !approx(cur, EXPECT_INNER, 0.00000001) {
            crate::log_line("[HUD][SPEEDOMETER] Unsupported dial width data.");
            return false;
        }
        st.speed_orig = cur;
        st.speed_written = cur;
        st.speed_captured = true;
    }
    let target = if scale == 1.0 {
        st.speed_orig
    } else {
        st.speed_orig * scale
    };
    let matches_orig_or_written =
        approx(cur, st.speed_orig, 1.0e-8) || approx(cur, st.speed_written, 1.0e-8);
    if !matches_orig_or_written {
        crate::log_line("[HUD][SPEEDOMETER] Dial width changed outside HUD reflow.");
        return false;
    }
    if !approx(cur, target, 1.0e-8) {
        wr_f32_protected(SPEED_DIAL, target);
        st.speed_written = target;
    }
    true
}

fn event_reflow(st: &mut HudState, w: u32, h: u32, scale: f32, force: bool) {
    let Some(cur) = rd_f32(EVENT_AUTO) else {
        return;
    };
    if !finite(cur) || cur <= 0.0 || cur > 1.0 {
        crate::log_line("[HUD][EVENT_TEXT] Native auto-text scale unavailable.");
        return;
    }
    if st.event_orig <= 0.0 {
        st.event_orig = cur;
    }
    if force || st.event_w != w || st.event_h != h {
        let target = if scale == 1.0 {
            st.event_orig
        } else {
            st.event_orig * scale
        };
        wr_f32_protected(EVENT_AUTO, target);
        st.event_w = w;
        st.event_h = h;
    }
}

fn reflow_scale(w: u32, h: u32) -> Option<f32> {
    if w == 0 || h == 0 || 3u64 * w as u64 <= 4u64 * h as u64 {
        return None;
    }
    let scale = (h as f32 * 4.0) / (w as f32 * 3.0);
    if finite(scale) && scale > 0.0 && scale < 1.0 {
        Some(scale)
    } else {
        None
    }
}

fn remap_font_segment(b: f32, d: f32, scale: f32) -> (f32, f32) {
    let center = (d + b) * 0.5;
    if center >= 0.33 {
        if center <= 0.67 {
            ((b - 0.5) * scale + 0.5, (d - 0.5) * scale + 0.5)
        } else {
            (1.0 - (1.0 - b) * scale, 1.0 - (1.0 - d) * scale)
        }
    } else {
        (b * scale, d * scale)
    }
}

/// Retail 0x10004F30 also scales the five HUD font-unit constants at
/// 0x7CB068..0x7CB078 (flt_7CB068..78) before the 16x5 glyph table.
/// They are initialized by sub_4CE5E0 from the logical width and used by the
/// HUD layout functions (0x4D3250 etc.) when sizing/positioning text runs.
const FONT_UNITS: [usize; 5] = [0x7C_B068, 0x7C_B06C, 0x7C_B070, 0x7C_B074, 0x7C_B078];

fn font_reflow(st: &mut HudState, w: u32, h: u32, scale: f32, force: bool) {
    // Retail gate: `a1 != 0 || dword_110B389C != w || dword_11098314 != h`.
    // With force (the 0x4CE7AB hook's a1=1) the scaling must run even when the
    // same w/h was seen before: sub_4CE720/sub_4D0310 just reloaded FONT_X/Y
    // and the glyph table from the native HUD files, so the cached "already
    // done" state must not skip them again (that was the HUD-still-stretched
    // bug).
    if !force && st.font_w == w && st.font_h == h {
        return;
    }
    if let (Some(xu), Some(yu)) = (rd_f32(FONT_X), rd_f32(FONT_Y)) {
        if finite(xu) && finite(yu) && xu > 0.0 && yu > 0.0 {
            // These font tables may live in read-only pages; use the
            // VirtualProtect-wrapped writer like the tach/speed/event paths.
            wr_f32_protected(FONT_X, xu * scale);
            wr_f32_protected(FONT_Y, yu * scale);
        }
    }
    // The five font-unit constants are NOT reloaded by sub_4CE720 (only
    // FONT_X/Y and the glyph table are); a forced reflow would scale them a
    // second time (0.75 -> 0.5625).  Capture the native values once and always
    // write orig*scale so the reflow is idempotent.
    if st.font_units_orig.is_none() {
        let mut orig = [0.0f32; 5];
        let mut ok = true;
        for (i, va) in FONT_UNITS.iter().enumerate() {
            match rd_f32(*va) {
                Some(u) if finite(u) && u > 0.0 => orig[i] = u,
                _ => ok = false,
            }
        }
        if ok {
            st.font_units_orig = Some(orig);
        }
    }
    if let Some(orig) = st.font_units_orig {
        for i in 0..5 {
            wr_f32_protected(FONT_UNITS[i], orig[i] * scale);
        }
    }
    for row in 0..16usize {
        for col in 0..5usize {
            let base = FONT_TABLE + 32 * (5 * row + col);
            let a = rd_f32(base).unwrap_or(f32::NAN);
            let b = rd_f32(base + 4).unwrap_or(f32::NAN);
            let c = rd_f32(base + 8).unwrap_or(f32::NAN);
            let d = rd_f32(base + 12).unwrap_or(f32::NAN);
            if !(finite(a) && finite(b) && finite(c) && finite(d)) {
                continue;
            }
            if b < d && b >= -0.02 && d <= 1.02 {
                let (nb, nd) = remap_font_segment(b, d, scale);
                wr_f32_protected(base + 4, nb);
                wr_f32_protected(base + 12, nd);
            }
        }
    }
    st.font_w = w;
    st.font_h = h;
}

/// Run the HUD reflow if needed.  `widescreen`/logical dimensions come from
/// the driver Display state; `force` corresponds to retail's a1 argument.
pub fn reflow(widescreen: bool, w: u32, h: u32, force: bool) {
    let mut guard = match HUD.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let st = guard.get_or_insert_with(HudState::default);
    let qualify = widescreen && w != 0 && h != 0 && 3u64 * w as u64 > 4u64 * h as u64;
    if qualify {
        if !(force || st.layout_w != w || st.layout_h != h) {
            return;
        }
        let native_w = game_global_u32(HUD_NATIVE_W).unwrap_or(0);
        let native_h = game_global_u32(HUD_NATIVE_H).unwrap_or(0);
        if native_w != w || native_h != h {
            return;
        }
        let Some(scale) = reflow_scale(w, h) else {
            return;
        };
        tach_reflow(st, scale);
        let _ = speed_reflow(st, scale);
        font_reflow(st, w, h, scale, force);
        event_reflow(st, w, h, scale, force);
        st.layout_w = w;
        st.layout_h = h;
        crate::log_line(format!(
            "[HUD][4X3_REFLOW] logical={}x{} scale={:.6}",
            w, h, scale
        ));
    } else {
        // Restore native 4:3 constants when leaving widescreen.
        if st.tach_captured {
            let cur = read_tach();
            if tach_values_match_expected((st.tach_inner, st.tach_length, st.tach_needle))
                || approx(cur.0, st.tach_inner * 0.75, 0.01)
                || approx(cur.0, st.tach_inner, 0.00001)
            {
                wr_f32_protected(TACH_INNER, st.tach_inner);
                wr_f32_protected(TACH_LENGTH, st.tach_length);
                wr_f32_protected(TACH_NEEDLE, st.tach_needle);
            }
            st.tach_captured = false;
        }
        if st.speed_captured {
            let _ = speed_reflow(st, 1.0);
            st.speed_captured = false;
        }
        if st.event_orig > 0.0 && (st.event_w != 0 || st.event_h != 0) {
            wr_f32_protected(EVENT_AUTO, st.event_orig);
            st.event_w = 0;
            st.event_h = 0;
        }
        st.font_w = 0;
        st.font_h = 0;
        st.layout_w = 0;
        st.layout_h = 0;
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

const HUD_HOOK_SITE: usize = 0x4C_E7AB;
const HUD_ORIGINAL: usize = 0x4D_0310;
const IMAGE_BASE: usize = 0x0040_0000;

extern "C" fn hud_reflow_hook() {
    let (w, h) = crate::gpu::mode_size();
    reflow(crate::gpu::widescreen_enabled(), w, h, true);
}

/// Install the retail HUD reflow call-site hook at 0x4CE7AB (call 0x4D0310).
/// The trampoline calls the original game function, then our reflow with
/// force=true while preserving all registers and EFLAGS, matching retail
/// 0x10019E70.
pub fn install_hook() {
    static INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if INSTALLED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    unsafe {
        let base = crate::patches::game_module_base();
        if base == 0 {
            return;
        }
        let site = (base + HUD_HOOK_SITE - IMAGE_BASE) as *mut u8;
        let original = (base + HUD_ORIGINAL - IMAGE_BASE) as usize;
        let bytes = std::slice::from_raw_parts(site, 5);
        if bytes[0] != 0xE8 {
            crate::log_line("[HUD] reflow hook skipped: call site is not E8.");
            return;
        }
        let rel = i32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let current_target = (site as usize + 5).wrapping_add(rel as isize as usize);
        if current_target != original {
            crate::log_line(format!(
                "[HUD] reflow hook skipped: target {:#x} != {:#x}.",
                current_target, original
            ));
            return;
        }
        let tramp = VirtualAlloc(std::ptr::null_mut(), 0x1000, 0x3000, 0x40);
        if tramp.is_null() {
            crate::log_line("[HUD] reflow hook: VirtualAlloc failed.");
            return;
        }
        let mut code = Vec::with_capacity(15);
        // call original
        code.push(0xE8);
        let rel_orig = (original as i64 - (tramp as i64 + 5)) as i32;
        code.extend_from_slice(&rel_orig.to_le_bytes());
        code.push(0x9C); // pushfd
        code.push(0x60); // pushad
        code.push(0xE8);
        let hook = hud_reflow_hook as usize as i64;
        let rel_hook = (hook - (tramp as i64 + code.len() as i64 + 4)) as i32;
        code.extend_from_slice(&rel_hook.to_le_bytes());
        code.push(0x61); // popad
        code.push(0x9D); // popfd
        code.push(0xC3); // ret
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
            crate::log_line(format!(
                "[HUD] reflow hook installed at 0x4CE7AB -> trampoline {:#x}.",
                tramp as usize
            ));
        } else {
            crate::log_line("[HUD] reflow hook: VirtualProtect failed.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{reflow_scale, remap_font_segment};

    #[test]
    fn hud_scale_and_font_segment_match_sub_10004f30() {
        assert_eq!(reflow_scale(1920, 1080), Some(0.75));
        assert_eq!(reflow_scale(1280, 720), Some(0.75));
        assert_eq!(reflow_scale(640, 480), None);
        assert_eq!(reflow_scale(0, 1080), None);
        // scale = 0.75; left (<0.33), centered [0.33,0.67], right (>0.67).
        let (a, b) = remap_font_segment(0.0, 0.2, 0.75);
        assert!((a - 0.0).abs() < 1e-6 && (b - 0.15).abs() < 1e-6);
        let (a, b) = remap_font_segment(0.4, 0.6, 0.75);
        assert!((a - 0.425).abs() < 1e-6 && (b - 0.575).abs() < 1e-6);
        let (a, b) = remap_font_segment(0.8, 1.0, 0.75);
        assert!((a - 0.85).abs() < 1e-6 && (b - 1.0).abs() < 1e-6);
    }
}
