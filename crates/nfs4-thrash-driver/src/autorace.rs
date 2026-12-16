//! Test-only: trigger the retail menu's `racenow` action without DirectInput.
//!
//! The menu stores its current object in `dword_661A0C`; `sub_47EE80(menu,
//! "racenow")` returns the Race Now button and `sub_4ACA70(button, 13, 13)`
//! is the menu's Enter handler.  We call both with their usercall registers.

#![cfg(all(windows, target_arch = "x86"))]

use std::ffi::CStr;
use std::sync::OnceLock;

use crate::log_line;

const IMAGE_BASE: u32 = 0x0040_0000;
const MENU_GLOBAL: u32 = 0x0066_1A0C;
const FIND_BUTTON: u32 = 0x0047_EE80;
const KEY_ACTION: u32 = 0x004A_CA70;
const RACENOW: u32 = 0x0059_2F85;
const LOAD_MENU: u32 = 0x0048_F190;
const CONFIGURE_MENU: u32 = 0x0044_3FE0;
const MENU_STRUCT: u32 = 0x007C_4B40;
const MENU_ID: u32 = 0x0066_1A08;
const MENU_PREV: u32 = 0x0066_1A04;
const BUTTON_TABLE: u32 = 0x0068_DB34;
const BUTTON_LINK: u32 = 0x0068_DB4C;
const BUTTON_STRIDE: u32 = 280;
const MENU_TABLE: u32 = 0x0068_C870;
const MENU_NAME_PTR: u32 = 0x0068_C884;
const MENU_COUNT: u32 = 0x0068_DB30;
const CURRENT_MENU: u32 = 0x0072_939C;
const INIT_MENU: u32 = 0x0049_20F0;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn IsBadReadPtr(ptr: *const u8, size: usize) -> i32;
}

fn base() -> u32 {
    static BASE: OnceLock<u32> = OnceLock::new();
    *BASE.get_or_init(|| unsafe {
        let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
        let h = GetModuleHandleW(name.as_ptr());
        if h == 0 {
            IMAGE_BASE
        } else {
            h as u32
        }
    })
}

unsafe fn find_button(f: u32, menu: u32, link: u32) -> u32 {
    let mut eax = menu;
    let mut edx = link;
    std::arch::asm!(
        "call {f}",
        f = in(reg) f as usize,
        inout("eax") eax,
        inout("edx") edx,
        out("ecx") _,
        out("ebx") _,
        clobber_abi("C"),
    );
    eax
}

unsafe fn key_action(f: u32, button: u32) -> u32 {
    let mut eax = button;
    let mut ecx = 13u32;
    let mut ebx = 13u32;
    std::arch::asm!(
        "call {f}",
        f = in(reg) f as usize,
        inout("eax") eax,
        inout("ecx") ecx,
        inout("ebx") ebx,
        out("edx") _,
        clobber_abi("C"),
    );
    eax
}

unsafe fn load_menu(name: &CStr) -> u32 {
    let b = base();
    let mut buf = vec![0u8; 0x2000];
    let mut eax = name.as_ptr() as u32;
    let mut edx = 1u32;
    let mut ecx = buf.as_mut_ptr() as u32;
    let mut ebx = 1u32;
    std::arch::asm!(
        "call {f}",
        f = in(reg) (b + LOAD_MENU - IMAGE_BASE) as usize,
        inout("eax") eax,
        inout("edx") edx,
        inout("ecx") ecx,
        inout("ebx") ebx,
        clobber_abi("C"),
    );
    eax
}

unsafe fn init_menu(menu_obj: u32) -> u32 {
    let b = base();
    let mut eax = menu_obj;
    let mut ecx = 1u32;
    std::arch::asm!(
        "call {f}",
        f = in(reg) (b + INIT_MENU - IMAGE_BASE) as usize,
        inout("eax") eax,
        inout("ecx") ecx,
        clobber_abi("C"),
    );
    eax
}

unsafe fn find_main_menu() -> Option<u32> {
    let b = base();
    let count = std::ptr::read_volatile((b + MENU_COUNT - IMAGE_BASE) as *const u32);
    for i in 0..count.min(200) {
        let name_slot = b + MENU_NAME_PTR - IMAGE_BASE + i * 48;
        if IsBadReadPtr(name_slot as *const u8, 4) != 0 {
            return None;
        }
        let name = std::ptr::read_volatile(name_slot as *const u32);
        if cstr_eq(name, b"main") {
            return Some(b + MENU_TABLE - IMAGE_BASE + i * 48);
        }
    }
    None
}

unsafe fn configure_menu() -> u32 {
    let b = base();
    let mut eax = b + MENU_STRUCT;
    std::arch::asm!(
        "call {f}",
        f = in(reg) (b + CONFIGURE_MENU - IMAGE_BASE) as usize,
        inout("eax") eax,
        clobber_abi("C"),
    );
    eax
}

fn cstr_eq(ptr: u32, needle: &[u8]) -> bool {
    if ptr == 0 || unsafe { IsBadReadPtr(ptr as *const u8, needle.len() + 1) } != 0 {
        return false;
    }
    unsafe {
        let s = std::slice::from_raw_parts(ptr as *const u8, needle.len() + 1);
        &s[..needle.len()] == needle && s[needle.len()] == 0
    }
}

fn scan_and_trigger() -> bool {
    unsafe {
        let b = base();
        for i in 0..2000u32 {
            let base_addr = b + BUTTON_TABLE - IMAGE_BASE + i * BUTTON_STRIDE;
            let link_addr = b + BUTTON_LINK - IMAGE_BASE + i * BUTTON_STRIDE;
            if IsBadReadPtr(base_addr as *const u8, 4) != 0
                || IsBadReadPtr(link_addr as *const u8, 4) != 0
            {
                return false;
            }
            let kind = std::ptr::read_volatile(base_addr as *const u32);
            if kind == 0 {
                continue;
            }
            let link = std::ptr::read_volatile(link_addr as *const u32);
            if cstr_eq(link, b"racenow") {
                static TRIED: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                if TRIED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    return true;
                }
                log_line(format!(
                    "autorace: table racenow at {base_addr:#x} kind={kind}"
                ));
                // Pretend two players are present so racenow takes the start path
                // instead of returning 6.
                std::ptr::write_volatile((b + 0x7C4BEC - IMAGE_BASE) as *mut u32, 2);
                let r = key_action(b + KEY_ACTION - IMAGE_BASE, base_addr);
                log_line(format!("autorace: table key_action returned {r}"));
                return true;
            }
        }
    }
    false
}

fn poll() {
    static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !LOADED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let name = c"main";
        let r = unsafe { load_menu(name) };
        log_line(format!("autorace: load_menu(main) returned {r}"));
        unsafe {
            if let Some(m) = find_main_menu() {
                std::ptr::write_volatile((base() + CURRENT_MENU - IMAGE_BASE) as *mut u32, m);
                let c = init_menu(m);
                log_line(format!("autorace: main menu={m:#x} init={c}"));
            } else {
                log_line("autorace: main menu object not found");
            }
        }
        // Do not call key_action directly after switching; that aborts the
        // game.  Let the normal menu loop render MAIN and use real input.
        return;
    }
}

pub fn start() {
    std::thread::spawn(|| {
        log_line("autorace: thread started");
        for _ in 0..120 {
            poll();
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        log_line("autorace: thread stopped");
    });
}
