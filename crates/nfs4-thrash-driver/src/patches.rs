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
