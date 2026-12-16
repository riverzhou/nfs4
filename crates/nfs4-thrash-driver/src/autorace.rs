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

fn poll() {
    unsafe {
        let b = base();
        let menu_reg = (b + MENU_GLOBAL - IMAGE_BASE) as *const u32;
        if IsBadReadPtr(menu_reg as *const u8, 4) != 0 {
            static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !ONCE.swap(true, std::sync::atomic::Ordering::Relaxed) {
                log_line("autorace: menu global unreadable");
            }
            return;
        }
        let menu = std::ptr::read_volatile(menu_reg);
        static ONCE2: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !ONCE2.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log_line(format!("autorace: raw menu={menu:#x}"));
        }
        if menu < 0x40_0000 || menu > 0x2000_0000 {
            return;
        }
        if IsBadReadPtr(menu as *const u8, 0x100) != 0 {
            return;
        }
        static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !LOADED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log_line(format!("autorace: loading main (menu={menu:#x})"));
            let name = c"main";
            let r = load_menu(name);
            std::ptr::write_volatile((b + MENU_ID - IMAGE_BASE) as *mut u32, 1);
            std::ptr::write_volatile((b + MENU_PREV - IMAGE_BASE) as *mut u32, 1);
            log_line(format!("autorace: load_menu returned {r}"));
            let c = configure_menu();
            log_line(format!("autorace: load_menu={r} configure={c}"));
            return;
        }
        let btn = find_button(b + FIND_BUTTON - IMAGE_BASE, menu, b + RACENOW - IMAGE_BASE);
        if btn == 0 {
            // TEST: switch the frontend to the single-race menu state directly.
            static FORCED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !FORCED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                let target = b + 0x3C4B94;
                std::ptr::write_volatile(menu_reg as *mut u32, target);
                log_line(format!("autorace: forced menu {target:#x}"));
            }
            return;
        }
        if btn != 0 {
            log_line(format!("autorace: racenow button={btn:#x} menu={menu:#x}"));
            let r = key_action(b + KEY_ACTION - IMAGE_BASE, btn);
            log_line(format!("autorace: key_action returned {r}"));
        }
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
