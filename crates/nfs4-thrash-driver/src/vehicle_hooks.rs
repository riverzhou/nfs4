//! Retail UncappedFPS=1 vehicle render-local interpolation hook chain
//! (`0x1001B4A0` sites 0x50DFAB / 0x50CC5C / 0x50CDC2 / 0x50EC5E /
//! 0x521E39 / 0x521ADF / 0x4D19EF and the wrappers
//! `0x10017960/0x100163D0/0x100163F0/0x100173D0/0x10017280/0x100172A0/
//! 0x10016160`).
//!
//! The hook sites and the EBP-based helpers are x86-Windows only.  On every
//! other target `install_hooks()` returns `false` and `enabled()` is `false`.

#[cfg_attr(not(all(windows, target_arch = "x86")), allow(dead_code))]
const IMAGE_BASE: usize = 0x0040_0000;

/// Original retail bytes and continuation addresses for the seven sites.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HookKind {
    /// `E9 rel32 90`; wrapper jumps to `site + 6`.
    Jump6,
    /// `E8 rel32`; wrapper jumps to the original callee (`0x509BE0`).
    Call5,
}

#[derive(Clone, Copy)]
pub(crate) struct HookSite {
    pub name: &'static str,
    pub va: usize,
    pub original: &'static [u8],
    pub kind: HookKind,
    /// Address the wrapper continues at (site+6 for 6B sites, original callee
    /// for the 5B call site).
    pub continuation: usize,
}

pub(crate) const HOOK_SITES: [HookSite; 7] = [
    HookSite {
        name: "vehicle-local pose 0x50DFAB",
        va: 0x50_DFAB,
        original: &[0x8D, 0x9D, 0xCE, 0xFE, 0xFF, 0xFF],
        kind: HookKind::Jump6,
        continuation: 0x50_DFB1,
    },
    HookSite {
        name: "vehicle-local object 0x50CC5C",
        va: 0x50_CC5C,
        original: &[0x8B, 0x4D, 0xEC, 0x83, 0xC1, 0x38],
        kind: HookKind::Jump6,
        continuation: 0x50_CC62,
    },
    HookSite {
        name: "vehicle-local matrix 0x50CDC2",
        va: 0x50_CDC2,
        original: &[0x81, 0xC2, 0x3C, 0x09, 0x00, 0x00],
        kind: HookKind::Jump6,
        continuation: 0x50_CDC8,
    },
    HookSite {
        name: "vehicle-local 0x50EC5E",
        va: 0x50_EC5E,
        original: &[0xE8, 0x7D, 0xAF, 0xFF, 0xFF],
        kind: HookKind::Call5,
        continuation: 0x50_9BE0,
    },
    HookSite {
        name: "vehicle-local cache 0x521E39",
        va: 0x52_1E39,
        original: &[0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x0C],
        kind: HookKind::Jump6,
        continuation: 0x52_1E3F,
    },
    HookSite {
        name: "vehicle-local history 0x521ADF",
        va: 0x52_1ADF,
        original: &[0x8B, 0x45, 0x0C, 0x8B, 0x4D, 0x08],
        kind: HookKind::Jump6,
        continuation: 0x52_1AE5,
    },
    HookSite {
        name: "vehicle-local render matrix 0x4D19EF",
        va: 0x4D_19EF,
        original: &[0x8B, 0x45, 0x66, 0x8D, 0x5D, 0xF6],
        kind: HookKind::Jump6,
        continuation: 0x4D_19F5,
    },
];

/// Relative displacement from `site + 5` to `target` as a signed 32-bit
/// value, or `None` when it is not encodable.
pub(crate) fn rel32(site: usize, target: usize) -> Option<i32> {
    let delta = target as i64 - (site as i64 + 5);
    if delta < i32::MIN as i64 || delta > i32::MAX as i64 {
        None
    } else {
        Some(delta as i32)
    }
}

/// Encode the replacement instruction for `site` jumping/calling `target`.
pub(crate) fn encode_patch(site: &HookSite, target: usize) -> Option<Vec<u8>> {
    let rel = rel32(site.va, target)?;
    let mut out = Vec::with_capacity(site.original.len());
    match site.kind {
        HookKind::Jump6 => {
            out.push(0xE9);
            out.extend_from_slice(&rel.to_le_bytes());
            out.push(0x90);
        }
        HookKind::Call5 => {
            out.push(0xE8);
            out.extend_from_slice(&rel.to_le_bytes());
        }
    }
    if out.len() != site.original.len() {
        return None;
    }
    Some(out)
}

/// Validate that a Call5 site's original bytes target the expected callee.
pub(crate) fn call_target(site: &HookSite) -> Option<usize> {
    if site.kind != HookKind::Call5 || site.original.len() != 5 || site.original[0] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([
        site.original[1],
        site.original[2],
        site.original[3],
        site.original[4],
    ]);
    Some((site.va as i64 + 5 + rel as i64) as usize)
}

// ---------------------------------------------------------------------------
// 0x1001B220 headlight render-pose hook (site 0x432FE0).
// ---------------------------------------------------------------------------

pub(crate) const HEADLIGHT_SITE_VA: usize = 0x432_FE0;
pub(crate) const HEADLIGHT_RETURN_VA: usize = 0x432_FE7;
pub(crate) const HEADLIGHT_ORIGINAL: [u8; 7] = [0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x70];
pub(crate) const HEADLIGHT_HASH_VA: usize = 0x44_E620;
pub(crate) const HEADLIGHT_HASH_LEN: usize = 0x7DB;
pub(crate) const HEADLIGHT_HASH_TARGET: u32 = 0xA70C_E258;
pub(crate) const HEADLIGHT_NOTIFY_VA: usize = 0x4F_02B0;
pub(crate) const HEADLIGHT_TRANSFORM_VA: usize = 0x44_E620;
/// `a1` is the headlight pose object at `module_object + 0x5F4`.
pub(crate) const HEADLIGHT_OBJECT_OFFSET: u32 = 0x5F4;
/// `a1[265]` (`+0x424`) pointer, whose `+0x58` dword is the object copy size.
pub(crate) const HEADLIGHT_OBJECT_PTR_FIELD: u32 = 0x424;
pub(crate) const HEADLIGHT_OBJECT_SIZE_FIELD: u32 = 0x58;
pub(crate) const HEADLIGHT_OBJECT_COPY_MAX: u32 = 0x40;
pub(crate) const HEADLIGHT_OBJECT_COPY_BASE: usize = 0xA74;
pub(crate) const HEADLIGHT_SITE_PATCH: [u8; 7] = [0xE9, 0, 0, 0, 0, 0x90, 0x90];

/// FNV-1a hash used by `0x1001B170` over the 0x7DB bytes at game VA 0x44E620.
pub(crate) fn headlight_hash(bytes: &[u8]) -> u32 {
    let mut hash = 0x811C_9DC5u32;
    for byte in bytes {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

pub(crate) fn headlight_hash_ok(bytes: &[u8]) -> bool {
    bytes.len() == HEADLIGHT_HASH_LEN && headlight_hash(bytes) == HEADLIGHT_HASH_TARGET
}

pub(crate) fn headlight_site_ok(bytes: &[u8]) -> bool {
    bytes.len() >= HEADLIGHT_ORIGINAL.len() && bytes[..7] == HEADLIGHT_ORIGINAL
}

/// Encode the 12-byte trampoline: original 7 bytes + `E9 rel32` to 0x432FE7.
pub(crate) fn encode_headlight_trampoline(tramp: usize) -> Option<[u8; 12]> {
    let rel = rel32(tramp + 7, HEADLIGHT_RETURN_VA)?;
    let mut out = [0u8; 12];
    out[..7].copy_from_slice(&HEADLIGHT_ORIGINAL);
    out[7] = 0xE9;
    out[8..12].copy_from_slice(&rel.to_le_bytes());
    Some(out)
}

/// Encode the 7-byte site patch at 0x432FE0: `E9 rel32 90 90`.
pub(crate) fn encode_headlight_site_patch(wrapper: usize) -> Option<[u8; 7]> {
    let rel = rel32(HEADLIGHT_SITE_VA, wrapper)?;
    let mut out = HEADLIGHT_SITE_PATCH;
    out[1..5].copy_from_slice(&rel.to_le_bytes());
    Some(out)
}

pub(crate) fn headlight_17620_eligible(a2: i32, gate: bool) -> bool {
    a2 > 0 && gate
}

pub(crate) fn headlight_17400_eligible(a1: u32, a2: u32, a3: u32, gate: bool) -> bool {
    a1 != 0 && a2 == 0 && a3 == 1 && gate && a1 >= HEADLIGHT_OBJECT_OFFSET
}

/// Pure state machine for the `byte_10095A11` one-shot gate and trampoline
/// ownership.  The x86 installer mirrors this with atomics; the test covers
/// failure rollback (gate cleared, trampoline released, disabled).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HeadlightGateState {
    pub attempted: bool,
    pub enabled: bool,
    pub trampoline: u32,
}

impl HeadlightGateState {
    /// Returns `Some(already_enabled)` when the gate was already entered.
    pub(crate) fn enter(&mut self) -> Option<bool> {
        if self.attempted {
            return Some(self.enabled);
        }
        self.attempted = true;
        None
    }

    pub(crate) fn succeed(&mut self, trampoline: u32) {
        self.attempted = true;
        self.enabled = true;
        self.trampoline = trampoline;
    }

    pub(crate) fn fail(&mut self) {
        self.attempted = false;
        self.enabled = false;
        self.trampoline = 0;
    }
}

pub(crate) fn headlight_cache_matches(snapshot: &[u8; 3448], headlight: &[u8; 136]) -> bool {
    snapshot[3444] != 0 && snapshot[3308..3444] == headlight[..]
}

/// Apply the module-pose field copies performed by `0x10017400` before calling
/// game `0x44E620`: +576/+584 from +64/+72, +620/+636/+652 from
/// +76/+92/+108, and +2096/+2112/+2128 from the same basis bytes.
pub(crate) fn headlight_apply_module_pose(snapshot: &mut [u8; 3448]) {
    let mut module_pose = [0u8; 48];
    module_pose.copy_from_slice(&snapshot[64..112]);
    snapshot[576..584].copy_from_slice(&module_pose[0..8]);
    snapshot[584..588].copy_from_slice(&module_pose[8..12]);
    snapshot[620..636].copy_from_slice(&module_pose[12..28]);
    snapshot[636..652].copy_from_slice(&module_pose[28..44]);
    snapshot[652..656].copy_from_slice(&module_pose[44..48]);
    snapshot[2096..2112].copy_from_slice(&module_pose[12..28]);
    snapshot[2112..2128].copy_from_slice(&module_pose[28..44]);
    snapshot[2128..2132].copy_from_slice(&module_pose[44..48]);
}

pub(crate) fn headlight_check_finite(snapshot: &[u8; 3448]) -> bool {
    for i in 0..24 {
        let off = 2096 + 4 * i;
        let bytes: [u8; 4] = match snapshot.get(off..off + 4) {
            Some(slice) => match slice.try_into() {
                Ok(bytes) => bytes,
                Err(_) => return false,
            },
            None => return false,
        };
        if !f32::from_le_bytes(bytes).is_finite() {
            return false;
        }
    }
    true
}

/// `0x10017710`: compare the object's three floats at `+8/+12/+16` with the
/// snapshot module position; returns the difference vector.  `None` when a
/// value is non-finite.
pub(crate) fn headlight_notify_diff(object_head: &[u8], module_pos: &[u8; 12]) -> Option<[f32; 3]> {
    let mut diff = [0.0f32; 3];
    for i in 0..3 {
        let a = f32::from_le_bytes(object_head.get(8 + 4 * i..12 + 4 * i)?.try_into().ok()?);
        let b = f32::from_le_bytes(module_pos.get(4 * i..4 * i + 4)?.try_into().ok()?);
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        diff[i] = a - b;
    }
    Some(diff)
}

// ---------------------------------------------------------------------------
// Tire-spray 3-site hook (0x1001B4A0, byte_110990FF).
// ---------------------------------------------------------------------------

pub(crate) const TIRE_SITE1_VA: usize = 0x52_7852;
pub(crate) const TIRE_SITE1_ORIGINAL: [u8; 5] = [0xE8, 0xF9, 0xFA, 0xFF, 0xFF];
pub(crate) const TIRE_SITE1_TARGET: usize = 0x52_7350;
pub(crate) const TIRE_SITE2_VA: usize = 0x52_8592;
pub(crate) const TIRE_SITE2_ORIGINAL: [u8; 6] = [0x89, 0x45, 0xFC, 0x8B, 0x7D, 0xFC];
pub(crate) const TIRE_SITE2_CONTINUE: usize = 0x52_8598;
pub(crate) const TIRE_SITE3_VA: usize = 0x52_9699;
pub(crate) const TIRE_SITE3_ORIGINAL: [u8; 6] = [0x8B, 0x45, 0x32, 0x83, 0x38, 0x00];
pub(crate) const TIRE_SITE3_CONTINUE: usize = 0x52_969F;
pub(crate) const TIRE_164E0_BASE: u32 = 0x5B_F310;

pub(crate) fn tire_site1_ok(bytes: &[u8]) -> bool {
    bytes.len() >= TIRE_SITE1_ORIGINAL.len() && bytes[..5] == TIRE_SITE1_ORIGINAL
}

pub(crate) fn tire_site2_ok(bytes: &[u8]) -> bool {
    bytes.len() >= TIRE_SITE2_ORIGINAL.len() && bytes[..6] == TIRE_SITE2_ORIGINAL
}

pub(crate) fn tire_site3_ok(bytes: &[u8]) -> bool {
    bytes.len() >= TIRE_SITE3_ORIGINAL.len() && bytes[..6] == TIRE_SITE3_ORIGINAL
}

pub(crate) fn tire_site1_call_target() -> Option<usize> {
    let rel = i32::from_le_bytes([
        TIRE_SITE1_ORIGINAL[1],
        TIRE_SITE1_ORIGINAL[2],
        TIRE_SITE1_ORIGINAL[3],
        TIRE_SITE1_ORIGINAL[4],
    ]);
    Some((TIRE_SITE1_VA as i64 + 5 + rel as i64) as usize)
}

pub(crate) fn encode_tire_call5(wrapper: usize) -> Option<[u8; 5]> {
    let rel = rel32(TIRE_SITE1_VA, wrapper)?;
    let mut out = [0u8; 5];
    out[0] = 0xE8;
    out[1..5].copy_from_slice(&rel.to_le_bytes());
    Some(out)
}

pub(crate) fn encode_tire_jump6(site_va: usize, wrapper: usize) -> Option<[u8; 6]> {
    let rel = rel32(site_va, wrapper)?;
    let mut out = [0u8; 6];
    out[0] = 0xE9;
    out[1..5].copy_from_slice(&rel.to_le_bytes());
    out[5] = 0x90;
    Some(out)
}

/// `0x100164E0` validation: `[ebp-0x1c] != 0`, `[ebp-0x18] <= 3`,
/// `v5 in 1..=15`, and `v6 == 144 * v5 + 0x5BF310`.
pub(crate) fn tire_164e0_checks(flag_1c: u32, flag_18: u32, v5: u32, v6: u32) -> bool {
    flag_1c != 0
        && flag_18 <= 3
        && (1..=15).contains(&v5)
        && v6 == 144u32.wrapping_mul(v5).wrapping_add(TIRE_164E0_BASE)
}

/// `0x100169B0` gate prefix: `None` means the gate passed and sampling
/// continues; `Some(false/true)` is the function's early return.
pub(crate) fn tire_169b0_gate_decision(v1: u32, gate: bool) -> Option<bool> {
    if v1 == 0 {
        return Some(false);
    }
    if !gate {
        return Some(true);
    }
    None
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TireGateState {
    pub attempted: bool,
    pub enabled: bool,
}

impl TireGateState {
    pub(crate) fn enter(&mut self) -> Option<bool> {
        if self.attempted {
            return Some(self.enabled);
        }
        self.attempted = true;
        None
    }

    pub(crate) fn succeed(&mut self) {
        self.attempted = true;
        self.enabled = true;
    }

    pub(crate) fn fail(&mut self) {
        self.attempted = false;
        self.enabled = false;
    }
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn install_hooks() -> bool {
    false
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn enabled() -> bool {
    false
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn install_headlight_hooks() -> bool {
    false
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn headlight_enabled() -> bool {
    false
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn install_tire_spray_hooks() -> bool {
    false
}

#[cfg(not(all(windows, target_arch = "x86")))]
pub fn tire_spray_enabled() -> bool {
    false
}

#[cfg(all(windows, target_arch = "x86"))]
mod x86 {
    use super::*;
    use crate::pose_vehicle::snapshot_offsets as so;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    static ENABLED: AtomicBool = AtomicBool::new(false);
    static ATTEMPTED: AtomicBool = AtomicBool::new(false);

    static CONT_50DFAB: AtomicU32 = AtomicU32::new(0);
    static CONT_50CC5C: AtomicU32 = AtomicU32::new(0);
    static CONT_50CDC2: AtomicU32 = AtomicU32::new(0);
    static CONT_50EC5E: AtomicU32 = AtomicU32::new(0);
    static CONT_521E39: AtomicU32 = AtomicU32::new(0);
    static CONT_521ADF: AtomicU32 = AtomicU32::new(0);
    static CONT_4D19EF: AtomicU32 = AtomicU32::new(0);
    static HEADLIGHT_ATTEMPTED: AtomicBool = AtomicBool::new(false);
    static HEADLIGHT_ENABLED: AtomicBool = AtomicBool::new(false);
    static HEADLIGHT_TRAMPOLINE: AtomicU32 = AtomicU32::new(0);
    static GAME_44E620: AtomicU32 = AtomicU32::new(0);
    static GAME_4F02B0: AtomicU32 = AtomicU32::new(0);
    static TIRE_ATTEMPTED: AtomicBool = AtomicBool::new(false);
    static TIRE_ENABLED: AtomicBool = AtomicBool::new(false);
    static CONT_528592: AtomicU32 = AtomicU32::new(0);
    static CONT_529699: AtomicU32 = AtomicU32::new(0);
    static GAME_527350: AtomicU32 = AtomicU32::new(0);

    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
        fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
        fn VirtualFree(addr: *mut u8, size: usize, free_type: u32) -> i32;
        fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
        fn GetCurrentProcess() -> isize;
    }

    fn game_loaded() -> bool {
        crate::patches::game_loaded()
    }

    fn game_va(va: usize) -> Option<usize> {
        if !game_loaded() {
            return None;
        }
        let base = crate::patches::game_module_base();
        if base == 0 || va < IMAGE_BASE {
            return None;
        }
        Some(base + va - IMAGE_BASE)
    }

    fn read_u32(addr: u32) -> Option<u32> {
        if addr < 0x10000 || !game_loaded() {
            return None;
        }
        Some(unsafe { std::ptr::read_unaligned(addr as *const u32) })
    }

    fn read_f32(addr: u32) -> Option<f32> {
        if addr < 0x10000 || !game_loaded() {
            return None;
        }
        Some(unsafe { std::ptr::read_unaligned(addr as *const f32) })
    }

    fn read_bytes(addr: u32, out: &mut [u8]) -> bool {
        if addr < 0x10000 || out.is_empty() || !game_loaded() {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(addr as *const u8, out.as_mut_ptr(), out.len());
        }
        true
    }

    fn write_bytes(addr: u32, data: &[u8]) -> bool {
        if addr < 0x10000 || data.is_empty() || !game_loaded() {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), addr as *mut u8, data.len());
        }
        true
    }

    fn read_game_va(va: usize, out: &mut [u8]) -> bool {
        let Some(addr) = game_va(va) else {
            return false;
        };
        if addr < 0x10000 {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(addr as *const u8, out.as_mut_ptr(), out.len());
        }
        true
    }

    fn write_game_va(va: usize, data: &[u8]) -> bool {
        let Some(addr) = game_va(va) else {
            return false;
        };
        if addr < 0x10000 {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), addr as *mut u8, data.len());
        }
        true
    }

    fn read_f32_snapshot(snapshot: &[u8; 3448], off: usize) -> Option<f32> {
        let bytes: [u8; 4] = snapshot.get(off..off.checked_add(4)?)?.try_into().ok()?;
        Some(f32::from_le_bytes(bytes))
    }

    fn game_u32(va: usize) -> Option<u32> {
        let addr = game_va(va)?;
        if addr < 0x10000 || !game_loaded() {
            return None;
        }
        Some(unsafe { std::ptr::read_unaligned(addr as *const u32) })
    }

    fn ensure_game_slots() {
        if GAME_44E620.load(Ordering::SeqCst) == 0 {
            if let Some(addr) = game_va(HEADLIGHT_TRANSFORM_VA) {
                GAME_44E620.store(addr as u32, Ordering::SeqCst);
            }
        }
        if GAME_4F02B0.load(Ordering::SeqCst) == 0 {
            if let Some(addr) = game_va(HEADLIGHT_NOTIFY_VA) {
                GAME_4F02B0.store(addr as u32, Ordering::SeqCst);
            }
        }
    }

    #[unsafe(naked)]
    unsafe extern "C" fn call_game_44e620(_ptr: u32) -> u32 {
        core::arch::naked_asm!(
            "mov eax, [esp + 4]",
            "mov ecx, eax",
            "call dword ptr [{slot}]",
            "ret",
            slot = sym GAME_44E620,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn call_game_4f02b0(_ptr: u32) -> u32 {
        core::arch::naked_asm!(
            "push ebx",
            "push esi",
            "push edi",
            "push ebp",
            "mov eax, [esp + 20]",
            "mov ecx, eax",
            "call dword ptr [{slot}]",
            "pop ebp",
            "pop edi",
            "pop esi",
            "pop ebx",
            "ret",
            slot = sym GAME_4F02B0,
        );
    }

    /// `0x10017620`: conditionally replace the headlight pose with the
    /// snapshot-backed `0x10017400` result.
    extern "C" fn headlight_17620(a1: u32, a2: u32) -> u32 {
        if !headlight_17620_eligible(a2 as i32, crate::pose_runtime::vehicle_hooks_gate()) {
            return a1;
        }
        ensure_game_slots();
        let Some(a2_global) = game_u32(0x828_FE8) else {
            return a1;
        };
        let Some(a3_global) = game_u32(0x7C_3D4C) else {
            return a1;
        };
        headlight_17400(a1, a2_global, a3_global)
    }

    /// `0x10017400`: headlight pose snapshot/cache update.
    fn headlight_17400(a1: u32, a2: u32, a3: u32) -> u32 {
        if !headlight_17400_eligible(a1, a2, a3, crate::pose_runtime::vehicle_hooks_gate()) {
            return a1;
        }
        let object = a1.wrapping_sub(HEADLIGHT_OBJECT_OFFSET);
        let Some(slot) = crate::pose_runtime::module_snapshot_for_object(object) else {
            return a1;
        };
        let Some(mut snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return a1;
        };
        let mut headlight = [0u8; so::HEADLIGHT_COPY_BYTES];
        if !read_bytes(a1, &mut headlight) {
            return a1;
        }
        if headlight_cache_matches(&snapshot, &headlight) {
            return crate::pose_runtime::module_snapshot_pointer(slot, so::HEADLIGHT_CACHE)
                .map(|p| p as u32)
                .unwrap_or(a1);
        }
        let Some(ptr) = read_u32(a1.wrapping_add(HEADLIGHT_OBJECT_PTR_FIELD)) else {
            return a1;
        };
        if ptr == 0 {
            return a1;
        }
        let Some(size) = read_u32(ptr.wrapping_add(HEADLIGHT_OBJECT_SIZE_FIELD)) else {
            return a1;
        };
        if size > HEADLIGHT_OBJECT_COPY_MAX {
            return a1;
        }
        snapshot[so::RENDER_VALID] = 0;
        let copy_len = (size as usize).saturating_add(HEADLIGHT_OBJECT_COPY_BASE);
        if copy_len > so::OBJECT_COPY_BYTES {
            return a1;
        }
        let mut object_copy = vec![0u8; copy_len];
        if !read_bytes(object, &mut object_copy) {
            return a1;
        }
        snapshot[so::OBJECT_COPY..so::OBJECT_COPY + copy_len].copy_from_slice(&object_copy);
        headlight_apply_module_pose(&mut snapshot);
        ensure_game_slots();
        let base_ptr = snapshot.as_mut_ptr() as u32;
        if GAME_44E620.load(Ordering::SeqCst) != 0 {
            let arg = base_ptr.wrapping_add(so::OBJECT_COPY as u32);
            let _ = unsafe { call_game_44e620(arg) };
            if read_u32(a1) == Some(2) {
                let _ = unsafe { call_game_44e620(arg) };
            }
        }
        if !headlight_check_finite(&snapshot) {
            let _ = crate::pose_runtime::module_snapshot_write(slot, &snapshot);
            return a1;
        }
        snapshot[so::HEADLIGHT_COPY..so::HEADLIGHT_COPY + so::HEADLIGHT_COPY_BYTES]
            .copy_from_slice(&headlight);
        snapshot[so::RENDER_VALID] = 1;
        let _ = crate::pose_runtime::module_snapshot_write(slot, &snapshot);
        crate::pose_runtime::module_snapshot_pointer(slot, so::HEADLIGHT_CACHE)
            .map(|p| p as u32)
            .unwrap_or(a1)
    }

    /// `0x10016450`: clear the 600x184 entry addressed by the game pointer in
    /// EAX (no extra gate in retail).
    extern "C" fn tire_16450(eax: u32) {
        if eax != 0 {
            let _ = crate::pose_vehicle::clear_table_600_by_va(eax);
        }
    }

    /// `0x100164E0`: validate the game stack fields and reset the 600x184
    /// entry addressed by the EAX argument.
    extern "C" fn tire_164e0(ebp: u32, eax: u32) {
        if ebp == 0
            || eax == 0
            || !crate::pose_runtime::tire_spray_enabled()
            || !crate::pose_runtime::vehicle_hooks_vehicle_enabled()
            || !crate::pose_runtime::vehicle_hooks_simulation_enabled()
        {
            return;
        }
        if crate::pose_vehicle::table_600_index_for_va(eax).is_none() {
            return;
        }
        let Some(flag_1c) = read_u32(ebp.wrapping_sub(0x1C)) else {
            return;
        };
        let Some(flag_18) = read_u32(ebp.wrapping_sub(0x18)) else {
            return;
        };
        let Some(v5) = read_u32(ebp.wrapping_sub(0x14)) else {
            return;
        };
        let Some(v6) = read_u32(eax.wrapping_add(0x7C)) else {
            return;
        };
        if tire_164e0_checks(flag_1c, flag_18, v5, v6) {
            let _ = crate::pose_vehicle::reset_table_600_by_va(eax, v6);
        }
    }

    /// `0x100169B0`: sample the 600x184 entry for the object pointer at
    /// `[ebp+0x32]` and write the 3-float position to `ebp-0x12`.
    extern "C" fn tire_169b0(ebp: u32) -> u32 {
        if ebp == 0 {
            return 0;
        }
        let Some(ptr) = read_u32(ebp.wrapping_add(0x32)) else {
            return 0;
        };
        if ptr == 0 {
            return 0;
        }
        let Some(v1) = read_u32(ptr) else {
            return 0;
        };
        let gate =
            crate::pose_runtime::tire_spray_enabled() && crate::pose_runtime::vehicle_hooks_gate();
        if let Some(result) = tire_169b0_gate_decision(v1, gate) {
            return result as u32;
        }
        let Some(index) = crate::pose_vehicle::table_600_index_for_va(ptr) else {
            return 1;
        };
        let Some(entry) = crate::pose_vehicle::table_600_entry(index) else {
            return 1;
        };
        let entry_object = u32::from_le_bytes(entry[0..4].try_into().unwrap_or([0; 4]));
        if entry_object == 0 {
            return 1;
        }
        let Some(object) = read_u32(ptr.wrapping_add(0x7C)) else {
            return 1;
        };
        if object != entry_object {
            return 1;
        }
        let tick = crate::pose_runtime::vehicle_hooks_tick_interval();
        let v7 = crate::pose_runtime::vehicle_hooks_visual_timestamp().wrapping_sub(tick);
        let start = i64::from_le_bytes(entry[8..16].try_into().unwrap_or([0; 8]));
        if start == 0 || v7 < start {
            return 0;
        }
        let count = u32::from_le_bytes(entry[16..20].try_into().unwrap_or([0; 4]));
        if count == 0 || count > 8 {
            return 1;
        }
        if let Some(pos) = crate::pose_vehicle::table_600_sample(index, v7) {
            let mut bytes = [0u8; 12];
            for (i, value) in pos.iter().enumerate() {
                bytes[4 * i..4 * i + 4].copy_from_slice(&value.to_le_bytes());
            }
            let _ = write_bytes(ebp.wrapping_sub(0x12), &bytes);
        }
        1
    }

    // -----------------------------------------------------------------------
    // Callback implementations (the retail wrapper targets).
    // -----------------------------------------------------------------------

    /// `0x100177E0` (wrapper 0x10017960 at 0x50DFAB).
    extern "C" fn hook_177e0(ebp: u32) -> u32 {
        if ebp == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return 0;
        }
        let Some(v1) = read_u32(ebp.wrapping_add(70)) else {
            return 0;
        };
        if v1 == 0 || read_u32(v1).unwrap_or(2) > 1 {
            return 0;
        }
        let Some(object) = read_u32(ebp.wrapping_add(62)) else {
            return 0;
        };
        let Some(slot) = crate::pose_runtime::module_snapshot_for_object(object) else {
            return 0;
        };
        let Some(snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return 0;
        };
        let mut matrix = [0.0f32; 9];
        for (i, slot_value) in matrix.iter_mut().enumerate() {
            let Some(value) = read_f32(ebp.wrapping_sub(198).wrapping_add((4 * i) as u32)) else {
                return 0;
            };
            *slot_value = value;
        }
        let mut pos1 = [0.0f32; 3];
        let mut pos2 = [0.0f32; 3];
        for i in 0..3 {
            let Some(value) = read_f32(ebp.wrapping_sub(18).wrapping_add((4 * i) as u32)) else {
                return 0;
            };
            pos1[i] = value;
            let Some(value) = read_f32(ebp.wrapping_add(18).wrapping_add((4 * i) as u32)) else {
                return 0;
            };
            pos2[i] = value;
        }
        let Some(out1) = crate::pose_vehicle::transform_15900(&matrix, pos1, &snapshot) else {
            return 0;
        };
        let Some(out2) = crate::pose_vehicle::transform_15900(&matrix, pos2, &snapshot) else {
            return 0;
        };
        for i in 0..9 {
            let _ = write_bytes(
                ebp.wrapping_sub(198).wrapping_add((4 * i) as u32),
                &out1.0[3 + i].to_le_bytes(),
            );
        }
        for i in 0..3 {
            let _ = write_bytes(
                ebp.wrapping_sub(18).wrapping_add((4 * i) as u32),
                &out1.0[i].to_le_bytes(),
            );
            let _ = write_bytes(
                ebp.wrapping_add(18).wrapping_add((4 * i) as u32),
                &out2.0[i].to_le_bytes(),
            );
        }
        // 0x10017710: compare the object's position with the snapshot's module
        // position; on a non-zero finite difference call 0x10017700
        // (game 0x4F02B0) with ECX/EAX pointing at the 3-float delta.
        if read_u32(v1) == Some(0) && read_u32(ebp.wrapping_add(78)).unwrap_or(0) != 0 {
            let mut object_head = [0u8; 20];
            let module_pos: Option<[u8; 12]> = snapshot
                .get(so::MODULE_POSE..so::MODULE_POSE + 12)
                .and_then(|s| s.try_into().ok());
            if let (true, Some(module_pos)) = (read_bytes(v1, &mut object_head), module_pos) {
                if let Some(diff) = headlight_notify_diff(&object_head, &module_pos) {
                    if diff.iter().any(|v| *v != 0.0) {
                        ensure_game_slots();
                        if GAME_4F02B0.load(Ordering::SeqCst) != 0 {
                            let _ = unsafe { call_game_4f02b0(diff.as_ptr() as u32) };
                        }
                    }
                }
            }
        }
        crate::pose_runtime::frame_probe_note_177e0();
        1
    }

    /// `0x10016180` (wrapper 0x100163D0 at 0x50CC5C).
    extern "C" fn hook_16180(ebp: u32) -> u32 {
        if ebp == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return 0;
        }
        let Some(v1) = read_u32(ebp.wrapping_sub(20)) else {
            return 0;
        };
        if v1 == 0 || read_u32(v1).unwrap_or(1) != 0 {
            return 0;
        }
        let Some(object) = read_u32(ebp.wrapping_sub(4)) else {
            return 0;
        };
        let Some(slot) = crate::pose_runtime::module_snapshot_for_object(object) else {
            return 0;
        };
        let Some(mut snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return 0;
        };
        if snapshot[so::ADJUSTED_VALID] == 0 {
            return 0;
        }
        let mut basis = [0u8; 36];
        if let Some(src) = snapshot.get(208..244) {
            basis.copy_from_slice(src);
        } else {
            return 0;
        }
        if let Some(dst) = snapshot.get_mut(so::BASIS_MATRIX..so::BASIS_MATRIX + 36) {
            dst.copy_from_slice(&basis);
        }
        let mut pos = [0u8; 12];
        if let Some(src) = snapshot.get(so::ADJUSTED_POSE..so::ADJUSTED_POSE + 12) {
            pos.copy_from_slice(src);
        } else {
            return 0;
        }
        let _ = write_bytes(ebp.wrapping_sub(60), &pos[0..8]);
        let _ = write_bytes(ebp.wrapping_sub(52), &pos[8..12]);
        snapshot[so::CALLER_FRAME..so::CALLER_FRAME + 4].copy_from_slice(&ebp.to_le_bytes());
        let _ = crate::pose_runtime::module_snapshot_write(slot, &snapshot);
        1
    }

    /// `0x10016290` (wrapper 0x100163F0 at 0x50CDC2).
    extern "C" fn hook_16290(ebp: u32) -> u32 {
        if ebp == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return 0;
        }
        let Some(v1) = read_u32(ebp.wrapping_sub(20)) else {
            return 0;
        };
        if v1 == 0 || read_u32(v1).unwrap_or(1) != 0 {
            return 0;
        }
        let Some(object) = read_u32(ebp.wrapping_sub(4)) else {
            return 0;
        };
        let Some(slot) = crate::pose_runtime::module_slot_for_object(object) else {
            return 0;
        };
        let Some(snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return 0;
        };
        if snapshot[so::VALID] == 0
            || u32::from_le_bytes(
                snapshot[so::OBJECT..so::OBJECT + 4]
                    .try_into()
                    .unwrap_or([0; 4]),
            ) != object
            || i64::from_le_bytes(
                snapshot[so::TIMESTAMP..so::TIMESTAMP + 8]
                    .try_into()
                    .unwrap_or([0; 8]),
            ) != crate::pose_runtime::vehicle_hooks_visual_timestamp()
            || u32::from_le_bytes(
                snapshot[so::CALLER_FRAME..so::CALLER_FRAME + 4]
                    .try_into()
                    .unwrap_or([0; 4]),
            ) != ebp
        {
            return 0;
        }
        crate::pose_runtime::module_snapshot_pointer(slot, so::BASIS_MATRIX)
            .map(|p| p as u32)
            .unwrap_or(0)
    }

    /// `0x100172C0` (wrapper 0x100173D0 at 0x50EC5E).
    extern "C" fn hook_172c0(a1: u32, a2: u32) -> u32 {
        if a1 == 0 || a2 == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return a1;
        }
        if read_u32(a2).unwrap_or(2) > 1 {
            return a1;
        }
        let Some(slot) = crate::pose_runtime::module_snapshot_for_object(a1) else {
            return a1;
        };
        let Some(mut snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return a1;
        };
        if !read_bytes(
            a1,
            &mut snapshot[so::CACHED_OBJECT..so::CACHED_OBJECT + so::CACHED_OBJECT_BYTES],
        ) {
            return a1;
        }
        let ts = snapshot[so::TIMESTAMP..so::TIMESTAMP + 8].to_vec();
        if let Some(dst) = snapshot.get_mut(260..268) {
            dst.copy_from_slice(&ts);
        }
        let module_pos2 = snapshot[so::MODULE_POSE + 8..so::MODULE_POSE + 12].to_vec();
        if let Some(dst) = snapshot.get_mut(268..272) {
            dst.copy_from_slice(&module_pos2);
        }
        let m0 = snapshot[so::MODULE_POSE + 12..so::MODULE_POSE + 28].to_vec();
        if let Some(dst) = snapshot.get_mut(304..320) {
            dst.copy_from_slice(&m0);
        }
        let m1 = snapshot[so::MODULE_POSE + 28..so::MODULE_POSE + 44].to_vec();
        if let Some(dst) = snapshot.get_mut(320..336) {
            dst.copy_from_slice(&m1);
        }
        let m2 = snapshot[so::MODULE_POSE + 44..so::MODULE_POSE + 48].to_vec();
        if let Some(dst) = snapshot.get_mut(336..340) {
            dst.copy_from_slice(&m2);
        }
        let _ = crate::pose_runtime::module_snapshot_write(slot, &snapshot);
        crate::pose_runtime::module_snapshot_pointer(slot, so::CACHED_OBJECT)
            .map(|p| p as u32)
            .unwrap_or(a1)
    }

    /// `0x10016D90` (wrapper 0x10017280 at 0x521E39).
    extern "C" fn hook_16d90(ebp: u32) -> u32 {
        if ebp == 0
            || !crate::pose_runtime::vehicle_hooks_vehicle_enabled()
            || !crate::pose_runtime::vehicle_hooks_simulation_enabled()
        {
            return 0;
        }
        if read_u32(ebp.wrapping_add(12)).unwrap_or(0) != 5_479_492 {
            return 0;
        }
        let Some(v2) = read_u32(ebp.wrapping_sub(4)) else {
            return 0;
        };
        let Some(v3) = read_u32(v2.wrapping_add(12)) else {
            return 0;
        };
        let Some(saved_ebp) = read_u32(ebp) else {
            return 0;
        };
        let Some(v4) = read_u32(saved_ebp.wrapping_sub(12)) else {
            return 0;
        };
        let v4 = v4.wrapping_sub(9_102_212);
        if v3 >= 0x200 || v4 >= 0xD00 || v4 % 0x34 != 0 {
            return 0;
        }
        let index = v4 / 0x34;
        let base = v2.wrapping_add(24u32.wrapping_mul(v3));
        let mut payload = [0u8; 24];
        if !read_bytes(base.wrapping_add(20), &mut payload[0..16])
            || !read_bytes(base.wrapping_add(36), &mut payload[16..24])
        {
            return 0;
        }
        if crate::pose_vehicle::insert_cache_entry(v2, index, &payload) {
            v3.wrapping_mul(3)
        } else {
            0
        }
    }

    /// `0x100171D0` (wrapper 0x100172A0 at 0x521ADF).
    extern "C" fn hook_171d0(ebp: u32) -> u32 {
        if ebp == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return 0;
        }
        let Some(v2) = read_u32(ebp.wrapping_sub(0x20)) else {
            return 0;
        };
        let Some(v3) = read_u32(ebp.wrapping_sub(0x28)) else {
            return 0;
        };
        if v3 & 3 != 0 || v3 > 0x800 {
            return 0;
        }
        let tick = crate::pose_runtime::vehicle_hooks_tick_interval();
        if tick <= 0 {
            return 0;
        }
        let timestamp = crate::pose_runtime::vehicle_hooks_visual_timestamp().wrapping_sub(tick);
        crate::pose_vehicle::cache_scan_16f20(v2, v3 >> 2, timestamp, read_game_va, write_game_va);
        0
    }

    /// `0x10016030` (wrapper 0x10016160 at 0x4D19EF).
    extern "C" fn hook_16030(ebp: u32) -> u32 {
        if ebp == 0 || !crate::pose_runtime::vehicle_hooks_gate() {
            return 0;
        }
        let Some(v1) = read_u32(ebp.wrapping_add(102)) else {
            return 0;
        };
        if v1 == 0 || read_u32(v1).unwrap_or(1) != 0 {
            return 0;
        }
        let Some(object) = read_u32(ebp.wrapping_add(114)) else {
            return 0;
        };
        let Some(slot) = crate::pose_runtime::module_snapshot_for_object(object) else {
            return 0;
        };
        let Some(snapshot) = crate::pose_runtime::module_snapshot_read(slot) else {
            return 0;
        };
        let mut matrix = [0.0f32; 9];
        for i in 0..3 {
            for j in 0..3 {
                let Some(v7) = read_f32_snapshot(&snapshot, so::MODULE_POSE + 12 + 12 * j + 4 * i)
                else {
                    return 0;
                };
                if !v7.is_finite() {
                    return 0;
                }
                matrix[3 * i + j] = v7;
            }
        }
        let mut bytes = [0u8; 36];
        for (i, value) in matrix.iter().enumerate() {
            bytes[4 * i..4 * i + 4].copy_from_slice(&value.to_le_bytes());
        }
        if !write_bytes(ebp.wrapping_add(26), &bytes) {
            return 0;
        }
        1
    }

    // -----------------------------------------------------------------------
    // Naked wrappers.  They preserve EFLAGS/all registers around the Rust
    // callback and reproduce the replaced game instructions.
    // -----------------------------------------------------------------------

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_50dfab() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "lea ebx, [ebp - 0x132]",
            "jmp dword ptr [{cont}]",
            cb = sym hook_177e0,
            cont = sym CONT_50DFAB,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_50cc5c() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "mov ecx, [ebp - 0x14]",
            "add ecx, 0x38",
            "jmp dword ptr [{cont}]",
            cb = sym hook_16180,
            cont = sym CONT_50CC5C,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_50cdc2() {
        core::arch::naked_asm!(
            "add edx, 0x93c",
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "test eax, eax",
            "jz 2f",
            "mov [esp + 0x14], eax",
            "2:",
            "popad",
            "popfd",
            "jmp dword ptr [{cont}]",
            cb = sym hook_16290,
            cont = sym CONT_50CDC2,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_50ec5e() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push edx",
            "push eax",
            "call {cb}",
            "add esp, 8",
            "mov [esp + 0x1c], eax",
            "popad",
            "popfd",
            "jmp dword ptr [{cont}]",
            cb = sym hook_172c0,
            cont = sym CONT_50EC5E,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_521e39() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "mov eax, [ebp - 4]",
            "mov edx, [eax + 0xc]",
            "jmp dword ptr [{cont}]",
            cb = sym hook_16d90,
            cont = sym CONT_521E39,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_521adf() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "mov eax, [ebp + 0xc]",
            "mov ecx, [ebp + 8]",
            "jmp dword ptr [{cont}]",
            cb = sym hook_171d0,
            cont = sym CONT_521ADF,
        );
    }

    #[unsafe(naked)]
    unsafe extern "C" fn wrapper_4d19ef() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "mov eax, [ebp + 0x66]",
            "lea ebx, [ebp - 0xa]",
            "jmp dword ptr [{cont}]",
            cb = sym hook_16030,
            cont = sym CONT_4D19EF,
        );
    }

    /// `0x100176C0` replacement at game site 0x432FE0.
    ///
    /// Saves EFLAGS/registers, FXSAVE+FNINIT, calls `0x10017620(a1@eax,
    /// a2@edx)`, replaces the saved EAX slot with its result, FXRSTOR, restores
    /// EFLAGS/registers, and jumps through `dword_110CF304` (the 7-byte
    /// original-prologue trampoline).  The original function's RET returns to
    /// the original caller.
    #[unsafe(naked)]
    unsafe extern "C" fn headlight_wrapper() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "mov ebp, esp",
            "sub esp, 0x210",
            "and esp, 0xfffffff0",
            "fxsave [esp]",
            "fninit",
            "fldcw word ptr [esp]",
            "push edx",
            "push eax",
            "call {cb}",
            "add esp, 8",
            "mov [ebp + 0x1c], eax",
            "fxrstor [esp]",
            "mov esp, ebp",
            "popad",
            "popfd",
            "jmp dword ptr [{tramp}]",
            cb = sym headlight_17620,
            tramp = sym HEADLIGHT_TRAMPOLINE,
        );
    }

    /// `0x10016B80`: call the original 0x527350, then `0x10016450(eax)`, and
    /// return to the call site continuation.
    #[unsafe(naked)]
    unsafe extern "C" fn tire_wrapper_527852() {
        core::arch::naked_asm!(
            "call dword ptr [{game}]",
            "pushfd",
            "pushad",
            "push eax",
            "call {cb}",
            "add esp, 4",
            "popad",
            "popfd",
            "ret",
            game = sym GAME_527350,
            cb = sym tire_16450,
        );
    }

    /// `0x10016BA0`: `0x100164E0(ebp, eax)`, simulate the replaced two movs
    /// and continue at 0x528598.
    #[unsafe(naked)]
    unsafe extern "C" fn tire_wrapper_528592() {
        core::arch::naked_asm!(
            "pushfd",
            "pushad",
            "push eax",
            "push ebp",
            "call {cb}",
            "add esp, 8",
            "popad",
            "popfd",
            "mov [ebp - 4], eax",
            "mov edi, [ebp - 4]",
            "jmp dword ptr [{cont}]",
            cb = sym tire_164e0,
            cont = sym CONT_528592,
        );
    }

    /// `0x10016BC0`: if `[ebp+0x32]` points at a non-zero dword, call
    /// `0x100169B0(ebp)` and use its result for the continuation's TEST flags;
    /// the zero branch preserves the original CMP flags.
    #[unsafe(naked)]
    unsafe extern "C" fn tire_wrapper_529699() {
        core::arch::naked_asm!(
            "mov eax, [ebp + 0x32]",
            "cmp dword ptr [eax], 0",
            "je 2f",
            "pushfd",
            "pushad",
            "push ebp",
            "call {cb}",
            "add esp, 4",
            "mov [esp + 0x1c], eax",
            "popad",
            "popfd",
            "test eax, eax",
            "mov eax, [ebp + 0x32]",
            "jmp dword ptr [{cont}]",
            "2:",
            "jmp dword ptr [{cont}]",
            cb = sym tire_169b0,
            cont = sym CONT_529699,
        );
    }

    fn wrapper_for(index: usize) -> usize {
        match index {
            0 => wrapper_50dfab as *const () as usize,
            1 => wrapper_50cc5c as *const () as usize,
            2 => wrapper_50cdc2 as *const () as usize,
            3 => wrapper_50ec5e as *const () as usize,
            4 => wrapper_521e39 as *const () as usize,
            5 => wrapper_521adf as *const () as usize,
            _ => wrapper_4d19ef as *const () as usize,
        }
    }

    fn continuation_slot(index: usize) -> &'static AtomicU32 {
        match index {
            0 => &CONT_50DFAB,
            1 => &CONT_50CC5C,
            2 => &CONT_50CDC2,
            3 => &CONT_50EC5E,
            4 => &CONT_521E39,
            5 => &CONT_521ADF,
            _ => &CONT_4D19EF,
        }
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

    fn fail_install() {
        ENABLED.store(false, Ordering::SeqCst);
        crate::pose_runtime::set_vehicle_render_local_interpolation(false);
        crate::pose_runtime::reset_all();
        crate::pose_runtime::set_vehicle_render_local_interpolation(false);
    }

    pub(super) fn install_hooks() -> bool {
        if ENABLED.load(Ordering::SeqCst) {
            return true;
        }
        if ATTEMPTED.swap(true, Ordering::SeqCst) {
            return false;
        }
        if !crate::pose_runtime::vehicle_hooks_vehicle_enabled()
            || !crate::pose_runtime::vehicle_hooks_simulation_enabled()
        {
            crate::log_line(
                "vehicle hooks: gate closed (vehicle/simulation interpolation disabled).",
            );
            fail_install();
            return false;
        }
        let base = crate::patches::game_module_base();
        if base == 0 {
            crate::log_line("vehicle hooks: nfs4.exe not loaded.");
            fail_install();
            return false;
        }
        // Validate every site before writing anything.
        for site in HOOK_SITES.iter() {
            let Some(addr) = game_va(site.va) else {
                crate::log_line("vehicle hooks: game VA translation failed.");
                fail_install();
                return false;
            };
            let current =
                unsafe { std::slice::from_raw_parts(addr as *const u8, site.original.len()) };
            if current != site.original {
                crate::log_line(format!(
                    "vehicle hooks: {} site bytes changed; install aborted.",
                    site.name
                ));
                fail_install();
                return false;
            }
            if let Some(target) = call_target(site) {
                if target != site.continuation {
                    crate::log_line(format!(
                        "vehicle hooks: {} call target {target:#x} != {:#x}.",
                        site.name, site.continuation
                    ));
                    fail_install();
                    return false;
                }
            }
        }
        // Publish continuations before any patch becomes live.
        for (index, site) in HOOK_SITES.iter().enumerate() {
            let Some(addr) = game_va(site.continuation) else {
                fail_install();
                return false;
            };
            continuation_slot(index).store(addr as u32, Ordering::SeqCst);
        }
        let mut patches: Vec<(usize, Vec<u8>)> = Vec::with_capacity(HOOK_SITES.len());
        for (index, site) in HOOK_SITES.iter().enumerate() {
            let wrapper = wrapper_for(index);
            let Some(patch) = encode_patch(site, wrapper) else {
                crate::log_line(format!(
                    "vehicle hooks: {} wrapper is out of rel32 range.",
                    site.name
                ));
                fail_install();
                return false;
            };
            patches.push((site.va, patch));
        }
        let mut installed = 0usize;
        for (index, (site_va, patch)) in patches.iter().enumerate() {
            if unsafe { write_protected(*site_va, patch) } {
                installed += 1;
            } else {
                // Roll back the sites already patched.
                for (done_index, site) in HOOK_SITES.iter().enumerate().take(installed) {
                    let _ = done_index;
                    unsafe {
                        let _ = write_protected(site.va, site.original);
                    }
                }
                let _ = index;
                crate::log_line("vehicle hooks: patch write failed; rolled back.");
                fail_install();
                return false;
            }
        }
        ENABLED.store(true, Ordering::SeqCst);
        crate::pose_runtime::set_vehicle_render_local_interpolation(true);
        crate::log_line(
            "NFS4 vehicle-local interpolation hooks installed (7 sites: 50DFAB/50CC5C/50CDC2/50EC5E/521E39/521ADF/4D19EF).",
        );
        true
    }

    pub(super) fn enabled() -> bool {
        ENABLED.load(Ordering::SeqCst)
    }

    unsafe fn alloc_headlight_trampoline() -> *mut u8 {
        const HINTS: [usize; 9] = [
            0,
            0x0100_0000,
            0x0200_0000,
            0x0300_0000,
            0x0400_0000,
            0x0500_0000,
            0x0600_0000,
            0x0700_0000,
            0x1000_0000,
        ];
        for hint in HINTS {
            let ptr = VirtualAlloc(hint as *mut u8, 0x10, 0x3000, 0x40);
            if ptr.is_null() {
                continue;
            }
            if encode_headlight_trampoline(ptr as usize).is_some() {
                return ptr;
            }
            let _ = VirtualFree(ptr, 0, 0x8000);
        }
        std::ptr::null_mut()
    }

    fn headlight_fail() {
        HEADLIGHT_ATTEMPTED.store(false, Ordering::SeqCst);
        HEADLIGHT_ENABLED.store(false, Ordering::SeqCst);
        HEADLIGHT_TRAMPOLINE.store(0, Ordering::SeqCst);
    }

    pub(super) fn install_headlight_hooks() -> bool {
        if HEADLIGHT_ATTEMPTED.load(Ordering::SeqCst) {
            return HEADLIGHT_ENABLED.load(Ordering::SeqCst);
        }
        HEADLIGHT_ATTEMPTED.store(true, Ordering::SeqCst);
        let Some(hash_addr) = game_va(HEADLIGHT_HASH_VA) else {
            headlight_fail();
            return false;
        };
        let mut hash_bytes = vec![0u8; HEADLIGHT_HASH_LEN];
        unsafe {
            std::ptr::copy_nonoverlapping(
                hash_addr as *const u8,
                hash_bytes.as_mut_ptr(),
                HEADLIGHT_HASH_LEN,
            );
        }
        if !headlight_hash_ok(&hash_bytes) {
            crate::log_line("headlight hooks: 0x1001B170 game hash mismatch.");
            headlight_fail();
            return false;
        }
        let Some(site_addr) = game_va(HEADLIGHT_SITE_VA) else {
            headlight_fail();
            return false;
        };
        let mut site_bytes = [0u8; 7];
        unsafe {
            std::ptr::copy_nonoverlapping(site_addr as *const u8, site_bytes.as_mut_ptr(), 7);
        }
        if !headlight_site_ok(&site_bytes) {
            crate::log_line("headlight hooks: 0x432FE0 site bytes changed.");
            headlight_fail();
            return false;
        }
        let Some(transform_addr) = game_va(HEADLIGHT_TRANSFORM_VA) else {
            headlight_fail();
            return false;
        };
        let Some(notify_addr) = game_va(HEADLIGHT_NOTIFY_VA) else {
            headlight_fail();
            return false;
        };
        GAME_44E620.store(transform_addr as u32, Ordering::SeqCst);
        GAME_4F02B0.store(notify_addr as u32, Ordering::SeqCst);
        let tramp = unsafe { alloc_headlight_trampoline() };
        if tramp.is_null() {
            crate::log_line("headlight hooks: VirtualAlloc trampoline failed.");
            headlight_fail();
            return false;
        }
        let Some(tramp_code) = encode_headlight_trampoline(tramp as usize) else {
            unsafe {
                let _ = VirtualFree(tramp, 0, 0x8000);
            }
            headlight_fail();
            return false;
        };
        let wrapper = headlight_wrapper as *const () as usize;
        let Some(site_patch) = encode_headlight_site_patch(wrapper) else {
            unsafe {
                let _ = VirtualFree(tramp, 0, 0x8000);
            }
            headlight_fail();
            return false;
        };
        unsafe {
            std::ptr::copy_nonoverlapping(tramp_code.as_ptr(), tramp, 12);
            let _ = FlushInstructionCache(GetCurrentProcess(), tramp, 12);
        }
        HEADLIGHT_TRAMPOLINE.store(tramp as u32, Ordering::SeqCst);
        if !unsafe { write_protected(HEADLIGHT_SITE_VA, &site_patch) } {
            HEADLIGHT_TRAMPOLINE.store(0, Ordering::SeqCst);
            unsafe {
                let _ = VirtualFree(tramp, 0, 0x8000);
            }
            crate::log_line("headlight hooks: 0x432FE0 patch failed; rolled back.");
            headlight_fail();
            return false;
        }
        HEADLIGHT_ENABLED.store(true, Ordering::SeqCst);
        crate::log_line(
            "NFS4 headlight render pose hook installed at 0x432FE0 (trampoline 0x110CF304).",
        );
        true
    }

    pub(super) fn headlight_enabled() -> bool {
        HEADLIGHT_ENABLED.load(Ordering::SeqCst)
    }

    fn tire_fail() {
        TIRE_ATTEMPTED.store(false, Ordering::SeqCst);
        TIRE_ENABLED.store(false, Ordering::SeqCst);
        // byte_110990FF: failure leaves the tire-spray gate closed but does
        // not clear the vehicle-local interpolation flag.
        crate::pose_runtime::set_tire_spray_enabled(false);
    }

    pub(super) fn install_tire_spray_hooks() -> bool {
        if TIRE_ATTEMPTED.load(Ordering::SeqCst) {
            return TIRE_ENABLED.load(Ordering::SeqCst);
        }
        TIRE_ATTEMPTED.store(true, Ordering::SeqCst);
        if !crate::pose_runtime::vehicle_hooks_vehicle_enabled()
            || !crate::pose_runtime::vehicle_hooks_simulation_enabled()
        {
            crate::log_line("tire-spray hooks: vehicle/simulation gate closed.");
            tire_fail();
            return false;
        }
        let Some(site1) = game_va(TIRE_SITE1_VA) else {
            tire_fail();
            return false;
        };
        let Some(site2) = game_va(TIRE_SITE2_VA) else {
            tire_fail();
            return false;
        };
        let Some(site3) = game_va(TIRE_SITE3_VA) else {
            tire_fail();
            return false;
        };
        let mut b1 = [0u8; 5];
        let mut b2 = [0u8; 6];
        let mut b3 = [0u8; 6];
        unsafe {
            std::ptr::copy_nonoverlapping(site1 as *const u8, b1.as_mut_ptr(), 5);
            std::ptr::copy_nonoverlapping(site2 as *const u8, b2.as_mut_ptr(), 6);
            std::ptr::copy_nonoverlapping(site3 as *const u8, b3.as_mut_ptr(), 6);
        }
        if !tire_site1_ok(&b1) || !tire_site2_ok(&b2) || !tire_site3_ok(&b3) {
            crate::log_line("tire-spray hooks: site bytes changed; install aborted.");
            tire_fail();
            return false;
        }
        if tire_site1_call_target() != Some(TIRE_SITE1_TARGET) {
            crate::log_line("tire-spray hooks: 0x527852 call target mismatch.");
            tire_fail();
            return false;
        }
        let Some(target) = game_va(TIRE_SITE1_TARGET) else {
            tire_fail();
            return false;
        };
        let Some(cont2) = game_va(TIRE_SITE2_CONTINUE) else {
            tire_fail();
            return false;
        };
        let Some(cont3) = game_va(TIRE_SITE3_CONTINUE) else {
            tire_fail();
            return false;
        };
        GAME_527350.store(target as u32, Ordering::SeqCst);
        CONT_528592.store(cont2 as u32, Ordering::SeqCst);
        CONT_529699.store(cont3 as u32, Ordering::SeqCst);
        let Some(p1) = encode_tire_call5(tire_wrapper_527852 as *const () as usize) else {
            tire_fail();
            return false;
        };
        let Some(p2) = encode_tire_jump6(TIRE_SITE2_VA, tire_wrapper_528592 as *const () as usize)
        else {
            tire_fail();
            return false;
        };
        let Some(p3) = encode_tire_jump6(TIRE_SITE3_VA, tire_wrapper_529699 as *const () as usize)
        else {
            tire_fail();
            return false;
        };
        if !unsafe { write_protected(TIRE_SITE1_VA, &p1) } {
            tire_fail();
            return false;
        }
        if !unsafe { write_protected(TIRE_SITE2_VA, &p2) } {
            unsafe {
                let _ = write_protected(TIRE_SITE1_VA, &TIRE_SITE1_ORIGINAL);
            }
            tire_fail();
            return false;
        }
        if !unsafe { write_protected(TIRE_SITE3_VA, &p3) } {
            unsafe {
                let _ = write_protected(TIRE_SITE1_VA, &TIRE_SITE1_ORIGINAL);
                let _ = write_protected(TIRE_SITE2_VA, &TIRE_SITE2_ORIGINAL);
            }
            tire_fail();
            crate::log_line("tire-spray hooks: patch failed; rolled back.");
            return false;
        }
        TIRE_ENABLED.store(true, Ordering::SeqCst);
        crate::pose_runtime::set_tire_spray_enabled(true);
        crate::log_line(
            "NFS4 tire-spray timing hooks installed (527852/528592/529699); byte_110990FF=1.",
        );
        true
    }

    pub(super) fn tire_spray_enabled() -> bool {
        TIRE_ENABLED.load(Ordering::SeqCst)
    }
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn install_hooks() -> bool {
    x86::install_hooks()
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn enabled() -> bool {
    x86::enabled()
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn install_headlight_hooks() -> bool {
    x86::install_headlight_hooks()
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn headlight_enabled() -> bool {
    x86::headlight_enabled()
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn install_tire_spray_hooks() -> bool {
    x86::install_tire_spray_hooks()
}

#[cfg(all(windows, target_arch = "x86"))]
pub fn tire_spray_enabled() -> bool {
    x86::tire_spray_enabled()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_count_and_lengths() {
        assert_eq!(HOOK_SITES.len(), 7);
        for site in HOOK_SITES.iter() {
            let expected = match site.kind {
                HookKind::Jump6 => 6,
                HookKind::Call5 => 5,
            };
            assert_eq!(site.original.len(), expected, "{}", site.name);
            if site.kind == HookKind::Jump6 {
                assert_eq!(site.continuation, site.va + 6);
            }
        }
    }

    #[test]
    fn call_site_target_is_509be0() {
        let site = HOOK_SITES
            .iter()
            .find(|s| s.kind == HookKind::Call5)
            .unwrap();
        assert_eq!(call_target(site), Some(0x50_9BE0));
        assert_eq!(site.va, 0x50_EC5E);
        assert_eq!(site.continuation, 0x50_9BE0);
    }

    #[test]
    fn jump_site_continuations_match_retail() {
        let expected = [
            (0x50_DFAB, 0x50_DFB1),
            (0x50_CC5C, 0x50_CC62),
            (0x50_CDC2, 0x50_CDC8),
            (0x52_1E39, 0x52_1E3F),
            (0x52_1ADF, 0x52_1AE5),
            (0x4D_19EF, 0x4D_19F5),
        ];
        for (site_va, cont) in expected {
            let site = HOOK_SITES.iter().find(|s| s.va == site_va).unwrap();
            assert_eq!(site.continuation, cont);
            assert_eq!(cont, site_va + 6);
        }
    }

    #[test]
    fn rel32_encoding_roundtrips_and_rejects_overflow() {
        for site in HOOK_SITES.iter() {
            let target = site.va + 0x1234;
            let patch = encode_patch(site, target).unwrap();
            let rel = i32::from_le_bytes([patch[1], patch[2], patch[3], patch[4]]);
            let resolved = (site.va as i64 + 5 + rel as i64) as usize;
            assert_eq!(resolved, target);
            assert_eq!(
                patch[0],
                if site.kind == HookKind::Jump6 {
                    0xE9
                } else {
                    0xE8
                }
            );
            if site.kind == HookKind::Jump6 {
                assert_eq!(patch[5], 0x90);
            }
        }
        assert!(rel32(0x50_0000, 0x9000_0000).is_none());
        assert!(rel32(0xFFFF_FFFF, 0).is_none());
    }

    #[test]
    fn host_install_is_disabled() {
        #[cfg(not(all(windows, target_arch = "x86")))]
        {
            assert!(!install_hooks());
            assert!(!enabled());
            assert!(!install_headlight_hooks());
            assert!(!headlight_enabled());
        }
    }

    #[test]
    fn headlight_hash_known_vectors() {
        assert_eq!(headlight_hash(b""), 0x811C_9DC5);
        assert_eq!(headlight_hash(b"a"), 0xE40C_292C);
        assert_eq!(headlight_hash(b"foobar"), 0xBF9C_F968);
        assert!(!headlight_hash_ok(&[]));
        assert!(!headlight_hash_ok(&[0u8; HEADLIGHT_HASH_LEN]));
    }

    #[test]
    fn headlight_site_and_trampoline_encoding() {
        assert!(headlight_site_ok(&HEADLIGHT_ORIGINAL));
        let mut bad = HEADLIGHT_ORIGINAL;
        bad[6] = 0x71;
        assert!(!headlight_site_ok(&bad));
        assert!(!headlight_site_ok(&HEADLIGHT_ORIGINAL[..6]));

        let tramp = 0x1000_0000usize;
        let code = encode_headlight_trampoline(tramp).unwrap();
        assert_eq!(&code[..7], &HEADLIGHT_ORIGINAL);
        assert_eq!(code[7], 0xE9);
        let rel = i32::from_le_bytes([code[8], code[9], code[10], code[11]]);
        assert_eq!(
            (tramp as i64 + 12 + rel as i64) as usize,
            HEADLIGHT_RETURN_VA
        );
        assert_eq!(
            i32::from_le_bytes(code[8..12].try_into().unwrap()) as i64,
            0x432FDBi64 - tramp as i64
        );
        // Out-of-range trampoline is rejected.
        assert!(encode_headlight_trampoline(0x9000_0000).is_none());

        let wrapper = 0x1001_76C0usize;
        let patch = encode_headlight_site_patch(wrapper).unwrap();
        assert_eq!(patch[0], 0xE9);
        assert_eq!(&patch[5..7], &[0x90, 0x90]);
        let rel = i32::from_le_bytes(patch[1..5].try_into().unwrap());
        assert_eq!(
            (HEADLIGHT_SITE_VA as i64 + 5 + rel as i64) as usize,
            wrapper
        );
        assert!(encode_headlight_site_patch(0x9000_0000).is_none());
    }

    #[test]
    fn headlight_gate_failure_clears_gate_and_trampoline() {
        let mut state = HeadlightGateState::default();
        assert_eq!(state.enter(), None);
        assert!(state.attempted);
        state.succeed(0x2000_0000);
        assert!(state.enabled);
        assert_eq!(state.trampoline, 0x2000_0000);
        assert_eq!(state.enter(), Some(true));

        state.fail();
        assert!(!state.attempted);
        assert!(!state.enabled);
        assert_eq!(state.trampoline, 0);
        // A failed install may be retried after the gate flag is cleared.
        assert_eq!(state.enter(), None);
        state.succeed(0x3000_0000);
        assert!(state.enabled);
        assert_eq!(state.trampoline, 0x3000_0000);
    }

    #[test]
    fn headlight_conditions_and_cache_match() {
        assert!(headlight_17620_eligible(1, true));
        assert!(!headlight_17620_eligible(0, true));
        assert!(!headlight_17620_eligible(1, false));
        assert!(headlight_17400_eligible(0x600, 0, 1, true));
        assert!(!headlight_17400_eligible(0, 0, 1, true));
        assert!(!headlight_17400_eligible(0x600, 1, 1, true));
        assert!(!headlight_17400_eligible(0x600, 0, 0, true));
        assert!(!headlight_17400_eligible(0x600, 0, 1, false));
        assert!(!headlight_17400_eligible(0x5F3, 0, 1, true));

        let mut snapshot = [0u8; 3448];
        let mut headlight = [0u8; 136];
        for (i, b) in headlight.iter_mut().enumerate() {
            *b = i as u8;
        }
        snapshot[3308..3444].copy_from_slice(&headlight);
        assert!(!headlight_cache_matches(&snapshot, &headlight));
        snapshot[3444] = 1;
        assert!(headlight_cache_matches(&snapshot, &headlight));
        headlight[135] ^= 0xFF;
        assert!(!headlight_cache_matches(&snapshot, &headlight));
    }

    #[test]
    fn headlight_snapshot_module_pose_and_finite_check() {
        let mut snapshot = [0u8; 3448];
        // Module pose at +64: position (1,2,3), basis row-major identity.
        let pose = [
            1.0f32, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0,
        ];
        for (i, v) in pose.iter().enumerate() {
            snapshot[64 + 4 * i..68 + 4 * i].copy_from_slice(&v.to_le_bytes());
        }
        // Ensure the 24-float region starts finite.
        for i in 0..24 {
            let off = 2096 + 4 * i;
            snapshot[off..off + 4].copy_from_slice(&0.0f32.to_le_bytes());
        }
        headlight_apply_module_pose(&mut snapshot);
        assert_eq!(&snapshot[576..584], &snapshot[64..72]);
        assert_eq!(&snapshot[584..588], &snapshot[72..76]);
        assert_eq!(&snapshot[620..636], &snapshot[76..92]);
        assert_eq!(&snapshot[636..652], &snapshot[92..108]);
        assert_eq!(&snapshot[652..656], &snapshot[108..112]);
        assert_eq!(&snapshot[2096..2112], &snapshot[76..92]);
        assert_eq!(&snapshot[2112..2128], &snapshot[92..108]);
        assert_eq!(&snapshot[2128..2132], &snapshot[108..112]);
        assert!(headlight_check_finite(&snapshot));
        snapshot[2096..2100].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(!headlight_check_finite(&snapshot));
    }

    #[test]
    fn headlight_notify_diff_zero_nonzero_and_nonfinite() {
        let module_pos = [1.0f32, 2.0, 3.0];
        let mut module_bytes = [0u8; 12];
        for (i, v) in module_pos.iter().enumerate() {
            module_bytes[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut object = [0u8; 20];
        for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            object[8 + 4 * i..12 + 4 * i].copy_from_slice(&v.to_le_bytes());
        }
        assert_eq!(
            headlight_notify_diff(&object, &module_bytes),
            Some([0.0, 0.0, 0.0])
        );
        object[8..12].copy_from_slice(&4.0f32.to_le_bytes());
        let diff = headlight_notify_diff(&object, &module_bytes).unwrap();
        assert_eq!(diff, [3.0, 0.0, 0.0]);
        object[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(headlight_notify_diff(&object, &module_bytes).is_none());
    }

    #[test]
    fn tire_sites_bytes_and_rel32() {
        assert!(tire_site1_ok(&TIRE_SITE1_ORIGINAL));
        assert!(tire_site2_ok(&TIRE_SITE2_ORIGINAL));
        assert!(tire_site3_ok(&TIRE_SITE3_ORIGINAL));
        let mut bad = TIRE_SITE2_ORIGINAL;
        bad[5] = 0;
        assert!(!tire_site2_ok(&bad));
        assert!(!tire_site1_ok(&TIRE_SITE1_ORIGINAL[..4]));
        assert_eq!(tire_site1_call_target(), Some(TIRE_SITE1_TARGET));

        let wrapper = 0x1001_6B80usize;
        let call = encode_tire_call5(wrapper).unwrap();
        assert_eq!(call[0], 0xE8);
        let rel = i32::from_le_bytes(call[1..5].try_into().unwrap());
        assert_eq!((TIRE_SITE1_VA as i64 + 5 + rel as i64) as usize, wrapper);
        for (site_va, cont) in [
            (TIRE_SITE2_VA, TIRE_SITE2_CONTINUE),
            (TIRE_SITE3_VA, TIRE_SITE3_CONTINUE),
        ] {
            let patch = encode_tire_jump6(site_va, wrapper).unwrap();
            assert_eq!(patch[0], 0xE9);
            assert_eq!(patch[5], 0x90);
            let rel = i32::from_le_bytes(patch[1..5].try_into().unwrap());
            assert_eq!((site_va as i64 + 5 + rel as i64) as usize, wrapper);
            assert_eq!(cont, site_va + 6);
        }
        assert!(encode_tire_call5(0x9000_0000).is_none());
        assert!(encode_tire_jump6(TIRE_SITE2_VA, 0x9000_0000).is_none());
    }

    #[test]
    fn tire_164e0_condition_checks() {
        let v5 = 1u32;
        let v6 = 144 * v5 + TIRE_164E0_BASE;
        assert!(tire_164e0_checks(1, 3, v5, v6));
        assert!(tire_164e0_checks(
            0xFFFFFFFF,
            0,
            15,
            144 * 15 + TIRE_164E0_BASE
        ));
        assert!(!tire_164e0_checks(0, 3, v5, v6));
        assert!(!tire_164e0_checks(1, 4, v5, v6));
        assert!(!tire_164e0_checks(1, 3, 0, v6));
        assert!(!tire_164e0_checks(1, 3, 16, 144 * 16 + TIRE_164E0_BASE));
        assert!(!tire_164e0_checks(1, 3, v5, v6 + 1));
    }

    #[test]
    fn tire_169b0_gate_decisions() {
        assert_eq!(tire_169b0_gate_decision(0, true), Some(false));
        assert_eq!(tire_169b0_gate_decision(0, false), Some(false));
        assert_eq!(tire_169b0_gate_decision(5, false), Some(true));
        assert_eq!(tire_169b0_gate_decision(5, true), None);
    }

    #[test]
    fn tire_gate_state_failure_rollback() {
        let mut state = TireGateState::default();
        assert_eq!(state.enter(), None);
        assert!(state.attempted);
        state.succeed();
        assert!(state.enabled);
        assert_eq!(state.enter(), Some(true));
        state.fail();
        assert!(!state.attempted);
        assert!(!state.enabled);
        assert_eq!(state.enter(), None);
        state.succeed();
        assert!(state.enabled);
    }

    #[test]
    fn tire_spray_host_safe_paths() {
        #[cfg(not(all(windows, target_arch = "x86")))]
        {
            assert!(!install_tire_spray_hooks());
            assert!(!tire_spray_enabled());
        }
    }
}
