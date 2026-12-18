//! Minimal Win32 + Vulkan presenter for the retail driver.
//!
//! D1: find the game HWND, create a Win32 surface/swapchain, upload the
//! THRASH window-lock shadow buffer and blit it to the swapchain (4:3
//! letterbox). Draw/texture batching is added in D2+.

use std::ptr;
use std::sync::{Mutex, OnceLock};

use ash::{vk, Device, Entry, Instance};

type HWND = isize;
type HINSTANCE = isize;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct MonitorInfoEx {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: u32,
    sz_device: [u8; 32],
}

static WINDOW_MODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(3);
static WINDOW_MONITOR: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static WINDOWED_WIDTH: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1280);
static WINDOWED_HEIGHT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(720);
static WINDOWED_X: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
static WINDOWED_Y: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
static WINDOW_MODE_APPLIED_HWND: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(0);

pub fn window_mode() -> i32 {
    WINDOW_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_window_config(mode: i32, monitor: i32, width: i32, height: i32, x: i32, y: i32) {
    WINDOW_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
    WINDOW_MONITOR.store(monitor, std::sync::atomic::Ordering::Relaxed);
    WINDOWED_WIDTH.store(width.clamp(640, 7680), std::sync::atomic::Ordering::Relaxed);
    WINDOWED_HEIGHT.store(
        height.clamp(640, 7680),
        std::sync::atomic::Ordering::Relaxed,
    );
    WINDOWED_X.store(x, std::sync::atomic::Ordering::Relaxed);
    WINDOWED_Y.store(y, std::sync::atomic::Ordering::Relaxed);
    WINDOW_MODE_APPLIED_HWND.store(0, std::sync::atomic::Ordering::Relaxed);
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(cb: extern "system" fn(HWND, isize) -> i32, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn IsWindow(hwnd: HWND) -> i32;
    fn GetClientRect(hwnd: HWND, rect: *mut Rect) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn ScreenToClient(hwnd: HWND, point: *mut Point) -> i32;
    fn ClientToScreen(hwnd: HWND, point: *mut Point) -> i32;
    fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    fn SetWindowLongW(hwnd: HWND, index: i32, value: i32) -> i32;
    fn CallWindowProcW(prev: isize, hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, exstyle: u32) -> i32;
    fn GetMonitorInfoA(hmonitor: isize, info: *mut MonitorInfoEx) -> i32;
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> isize;
    fn EnumDisplayMonitors(
        hdc: isize,
        clip: *const Rect,
        cb: extern "system" fn(isize, isize, *mut Rect, isize) -> i32,
        lparam: isize,
    ) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetForegroundWindow() -> HWND;
    fn IsIconic(hwnd: HWND) -> i32;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: isize, base: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

// ---------------------------------------------------------------- input
//
// Retail input layer, ported from vulkana.dll (see
// docs/VULKANA_SOURCE_REPORT.md §5.2):
//
//   sub_10005E30  samples the game's native cursor each THRASH_clearwindow and
//                 installs the hooks below while race widescreen is active.
//   sub_10005D30  hooks IDirectInputDevice8::GetDeviceData (vtable +40).
//   sub_10005900  wrapper: calls the real GetDeviceData, then rescales the
//                 relative axes by physical/logical content rect (race only).
//   sub_10005860  swaps the game's DirectInput mouse callback (0x689528).
//   sub_100065B0  SetCursorPos IAT hook (0x58F7EC): pass-through in the front
//                 end, physical->logical warp only in legacy race mode.
//
// The front end itself has no coordinate remapping at all: the game reads the
// native cursor from dword_689510/689514 (sub_46D730) for every menu, so the
// driver must not invent a cursor or feed these values.

const GAME_NATIVE_X: usize = 0x689510;
const GAME_NATIVE_Y: usize = 0x689514;
const GAME_MOUSE_X: usize = 0x9EDAD4;
const GAME_MOUSE_Y: usize = 0x9EDAD0;
const GAME_DINPUT_DEVICE: usize = 0x689440;
const IMAGE_BASE: usize = 0x0040_0000;

static INPUT_HOOKS: OnceLock<()> = OnceLock::new();
static INPUT_DEBUG: OnceLock<bool> = OnceLock::new();
static DEVICE_DATA_ORIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DINPUT_FRAC: OnceLock<Mutex<(f64, f64)>> = OnceLock::new();
static NATIVE_X: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static NATIVE_Y: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static NATIVE_LOG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Retail byte_11095A9D: set once a valid native cursor coordinate has been
/// sampled (0x10005E30); coordinates stay at the last valid value when the
/// new sample is outside [-64, canvas+64].
static NATIVE_VALID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Retail dword_1008C110/dword_1008BB54: map/UI pan offsets updated by
/// sub_1003B120 from sub_10005E30; default when out of range is (7, 1).
static MAP_OFFSET_X: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(7);
static MAP_OFFSET_Y: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);

const GAME_MAP_INDEX: usize = 0x8ADBF4;
const GAME_MAP_FLAG: usize = 0x729284;
const GAME_MAP_TABLE: usize = 0x8ADC04;

pub fn native_cursor_valid() -> bool {
    NATIVE_VALID.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn map_offsets() -> (i32, i32) {
    (
        MAP_OFFSET_X.load(std::sync::atomic::Ordering::Relaxed),
        MAP_OFFSET_Y.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Port of sub_1003B120 as called from sub_10005E30 (the map offset table
/// lookup); updates the map offset globals used by 0x1003A560/0x1003ABD0.
unsafe fn update_map_offsets() {
    let index = game_i32(GAME_MAP_INDEX);
    let flag = game_i32(GAME_MAP_FLAG);
    let mut ox = 7i32;
    let mut oy = 1i32;
    if flag != 0 {
        if (index as u32).wrapping_sub(8) <= 3 {
            ox = 16;
            oy = 16;
        }
    } else if (index as u32) <= 8 {
        let offset = GAME_MAP_TABLE + 80 * index.max(0) as usize;
        let x = game_i32(offset);
        let y = game_i32(offset + 4);
        if (-32..=32).contains(&x) && (-32..=32).contains(&y) {
            ox = x;
            oy = y;
        }
    }
    MAP_OFFSET_X.store(ox, std::sync::atomic::Ordering::Relaxed);
    MAP_OFFSET_Y.store(oy, std::sync::atomic::Ordering::Relaxed);
}

fn input_debug() -> bool {
    *INPUT_DEBUG.get_or_init(|| std::env::var_os("THRASH_INPUT_DEBUG").is_some())
}

fn game_base() -> usize {
    // Cached: the previous implementation called GetModuleHandleW (and
    // allocated a UTF-16 Vec) on every game read, which made per-draw cursor/
    // map-offset sampling in race ruinously slow.
    static BASE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *BASE.get_or_init(|| {
        let name: [u16; 9] = [
            b'n' as u16,
            b'f' as u16,
            b's' as u16,
            b'4' as u16,
            b'.' as u16,
            b'e' as u16,
            b'x' as u16,
            b'e' as u16,
            0,
        ];
        unsafe { GetModuleHandleW(name.as_ptr()) as usize }
    })
}

unsafe fn game_i32(offset: usize) -> i32 {
    let base = game_base();
    if base == 0 {
        return 0;
    }
    *((base + offset - IMAGE_BASE) as *const i32)
}

/// Port of sub_10005E30's sampling half: the engine canvas is the mouse range,
/// and coordinates outside [-64, canvas+64] fall back to the WM position.
pub fn sample_native_cursor() -> (i32, i32) {
    // Retail 0x10005E30 only samples inside the sub_10004420 (race
    // widescreen) branch; outside race it leaves the native cursor globals
    // untouched.
    if !crate::gpu::race_mouse_mapping() {
        return (0, 0);
    }
    let (mw, mh) = crate::gpu::mode_size();
    if mw == 0 || mh == 0 {
        return (0, 0);
    }
    let (mw_i, mh_i) = (mw as i32, mh as i32);
    unsafe {
        update_map_offsets();
        let mut x = game_i32(GAME_NATIVE_X);
        let mut y = game_i32(GAME_NATIVE_Y);
        let outside = x < -64 || y < -64 || x > mw_i + 64 || y > mh_i + 64;
        if outside {
            x = game_i32(GAME_MOUSE_X);
            y = game_i32(GAME_MOUSE_Y);
        }
        if x >= -64 && y >= -64 && x <= mw_i + 64 && y <= mh_i + 64 {
            NATIVE_X.store(x, std::sync::atomic::Ordering::Relaxed);
            NATIVE_Y.store(y, std::sync::atomic::Ordering::Relaxed);
            NATIVE_VALID.store(true, std::sync::atomic::Ordering::Relaxed);
            if input_debug() {
                let n = NATIVE_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n < 16 {
                    crate::log_line(format!(
                        "input: NATIVE_CURSOR {n}/16 source={} point=({x},{y}) canvas={mw_i}x{mh_i}",
                        if outside { "win32-fallback" } else { "draw-state" }
                    ));
                }
            }
            (x, y)
        } else {
            // Invalid sample: retail leaves dword_11096784/70 and byte_11095A9D
            // untouched, so consumers see the last valid coordinates.
            (
                NATIVE_X.load(std::sync::atomic::Ordering::Relaxed),
                NATIVE_Y.load(std::sync::atomic::Ordering::Relaxed),
            )
        }
    }
}

fn content_rect() -> Option<(i32, i32, i32, i32)> {
    let (mw, mh) = crate::gpu::mode_size();
    if mw == 0 || mh == 0 {
        return None;
    }
    let (cw, ch) = client_size()?;
    let (cw, ch) = (cw as i64, ch as i64);
    let (mw64, mh64) = (mw as i64, mh as i64);
    // sub_100055F0: aspect-fit the logical canvas into the physical client,
    // then clamp to 4:3 so the front-end HUD keeps its proportions.
    let (mut w, mut h) = if cw * mh64 >= ch * mw64 {
        (ch * mw64 / mh64, ch)
    } else {
        (cw, cw * mh64 / mw64)
    };
    let (mut w, mut h) = (w as i32, h as i32);
    let (cw, ch) = (cw as i32, ch as i32);
    if w * 3 > h * 4 {
        w = h * 4 / 3;
    } else if w * 3 < h * 4 {
        h = w * 3 / 4;
    }
    Some(((cw - w) / 2, (ch - h) / 2, w, h))
}

/// sub_10005900: call the real GetDeviceData, then rescale the relative axes by
/// physical/logical content rect.  Front end: untouched pass-through.
/// Retail sub_10005900 is __stdcall with five stack dwords (this,
/// cbObjectData, data, inout, flags) and returns ret 0x14; keep
/// extern "system" with all five parameters (do not change to thiscall).
extern "system" fn get_device_data_hook(
    this: *mut std::ffi::c_void,
    cb_object_data: u32,
    data: *mut u8,
    inout: *mut u32,
    flags: u32,
) -> i32 {
    let orig = DEVICE_DATA_ORIG.load(std::sync::atomic::Ordering::Relaxed);
    if orig == 0 {
        return -2147467259;
    }
    let call_orig: extern "system" fn(*mut std::ffi::c_void, u32, *mut u8, *mut u32, u32) -> i32 =
        unsafe { std::mem::transmute(orig) };
    let nat_before = if input_debug() {
        unsafe { (game_i32(GAME_NATIVE_X), game_i32(GAME_NATIVE_Y)) }
    } else {
        (0, 0)
    };
    let hr = call_orig(this, cb_object_data, data, inout, flags);
    if input_debug() && hr >= 0 && !data.is_null() && !inout.is_null() {
        let cnt = unsafe { *inout };
        if cnt > 0 {
            let n = DI_EVENT_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 24 {
                unsafe {
                    let mut parts = String::new();
                    for i in 0..(cnt.min(3) as usize) {
                        let e = data.add(i * 16);
                        parts.push_str(&format!(
                            " [{}-{}]",
                            *(e as *const u32),
                            *(e.add(4) as *const i32)
                        ));
                    }
                    let after = unsafe { (game_i32(GAME_NATIVE_X), game_i32(GAME_NATIVE_Y)) };
                    crate::log_line(format!(
                        "input: EVENTS n={cnt}{parts} native({},{})->({},{})",
                        nat_before.0, nat_before.1, after.0, after.1
                    ));
                }
            }
        }
    }
    if hr < 0 || data.is_null() || inout.is_null() || cb_object_data < 16 {
        return hr;
    }
    let frac = DINPUT_FRAC.get_or_init(|| Mutex::new((0.0, 0.0)));
    if !crate::gpu::race_mouse_mapping() {
        // Retail clears qword_10095750/qword_10095A40 when race mode turns off;
        // the front end has no relative remapping.
        if let Ok(mut f) = frac.lock() {
            *f = (0.0, 0.0);
        }
        return hr;
    }
    let (mw, mh) = crate::gpu::mode_size();
    if mw == 0 && mh == 0 {
        return hr;
    }
    // Retail 0x10005900 native-widescreen branch (sub_10004420 true):
    // scaleX = scaleY = logicalHeight / 480.0, ignoring the physical content
    // rect (legacy byte_11098331==0 is unreachable in this build).
    let logical_height = if mh != 0 { mh } else { 480 };
    let scale = logical_height as f64 / 480.0;
    let sx = scale;
    let sy = scale;
    let mut f = frac.lock().unwrap();
    // Bound the event count from the driver-supplied buffer before walking
    // the event records (a corrupted/mis-called ABI must not overrun memory).
    let count = (unsafe { *inout }).min(0x100) as usize;
    for i in 0..count {
        let event = unsafe { data.add(i * 16) };
        let ofs = unsafe { *(event as *const u32) };
        let delta = unsafe { *(event.add(4) as *const i32) };
        if ofs == 0 {
            let v = delta as f64 * sx + f.0;
            let n = v.trunc();
            f.0 = v - n;
            unsafe { *(event.add(4) as *mut i32) = n as i32 };
        } else if ofs == 4 {
            let v = delta as f64 * sy + f.1;
            let n = v.trunc();
            f.1 = v - n;
            unsafe { *(event.add(4) as *mut i32) = n as i32 };
        }
    }
    hr
}

static DI_EVENT_LOG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe fn patch_ptr(addr: *mut usize, value: usize) {
    if *addr == value {
        return;
    }
    let mut old = 0u32;
    if VirtualProtect(addr as *mut u8, 4, 0x40, &mut old) == 0 {
        return;
    }
    *addr = value;
    FlushInstructionCache(GetCurrentProcess(), addr as *const u8, 4);
    let mut ignored = 0u32;
    VirtualProtect(addr as *mut u8, 4, old, &mut ignored);
}

/// Retail `sub_10005E30` hook installation, run every THRASH_clearwindow.
pub fn install_input_hooks() {
    #[cfg(target_arch = "x86")]
    unsafe {
        let base = game_base();
        if base == 0 {
            return;
        }
        // Retail sub_10005E30 installs GetDeviceData only when
        // byte_11095B26 || sub_10004420().  byte_11095B26 is unreachable in
        // this build (byte_11098281 == byte_11098331 always), so the gate is
        // exactly sub_10004420() = race_mouse_mapping().  The mouse callback
        // and SetCursorPos hooks are also behind the unreachable v0 gate;
        // retail never calls SetCooperativeLevel/Acquire itself.
        if !crate::gpu::race_mouse_mapping() {
            return;
        }
        let device = *((base + GAME_DINPUT_DEVICE - IMAGE_BASE) as *const usize);
        if device != 0 {
            let vt = *(device as *const usize);
            if vt != 0 {
                let slot = (vt + 40) as *mut usize;
                let hook = get_device_data_hook as usize;
                if *slot != hook {
                    DEVICE_DATA_ORIG.store(*slot, std::sync::atomic::Ordering::Relaxed);
                    patch_ptr(slot, hook);
                    crate::log_line("input: DirectInput GetDeviceData hook installed");
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}

struct Search {
    pid: u32,
    best: HWND,
    area: i64,
}

extern "system" fn enum_cb(hwnd: HWND, lparam: isize) -> i32 {
    unsafe {
        let s = &mut *(lparam as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != s.pid || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut r = Rect::default();
        if GetClientRect(hwnd, &mut r) != 0 {
            let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
            if area > s.area {
                s.best = hwnd;
                s.area = area;
            }
        }
        1
    }
}

/// The game is DPI-unaware at 200% scaling, so GetClientRect reports 1920x1080
/// while the monitor is 4K.  Switch the process to per-monitor v2 before the
/// Vulkan surface is created so the swapchain uses physical pixels.
pub fn ensure_dpi_aware() {
    static ONCE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    if ONCE.set(()).is_err() {
        return;
    }
    unsafe {
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (HANDLE)-4
        if SetProcessDpiAwarenessContext(-4isize) != 0 {
            crate::log_line("win32: DPI per-monitor-v2 enabled");
        } else if SetProcessDPIAware() != 0 {
            crate::log_line("win32: DPI system-aware enabled (fallback)");
        } else {
            crate::log_line("win32: DPI awareness could not be enabled");
        }
    }
}

pub fn game_hwnd() -> Option<HWND> {
    find_game_window()
}

pub fn is_window(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsWindow(hwnd) != 0 }
}

/// Retail 0x10034F40 skips the entire frame when the game window is
/// minimized; used by the CPU movie surface presenter as well.
pub fn window_iconic(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    unsafe { IsIconic(hwnd) != 0 }
}

pub fn client_size_of(hwnd: HWND) -> Option<(u32, u32)> {
    if hwnd == 0 || unsafe { IsWindow(hwnd) == 0 } {
        return None;
    }
    unsafe {
        let mut r = Rect::default();
        if GetClientRect(hwnd, &mut r) == 0 {
            return None;
        }
        let w = (r.right - r.left).max(0) as u32;
        let h = (r.bottom - r.top).max(0) as u32;
        if w == 0 || h == 0 {
            None
        } else {
            Some((w, h))
        }
    }
}

pub fn client_size() -> Option<(u32, u32)> {
    client_size_of(find_game_window()?)
}

fn find_game_window() -> Option<HWND> {
    let mut s = Search {
        pid: unsafe { GetCurrentProcessId() },
        best: 0,
        area: 0,
    };
    unsafe { EnumWindows(enum_cb, &mut s as *mut Search as isize) };
    (s.best != 0).then_some(s.best)
}

struct Presenter {
    _entry: Entry,
    instance: Instance,
    surface: vk::SurfaceKHR,
    surface_fn: ash::khr::surface::Instance,
    device: Device,
    queue: vk::Queue,
    swapchain: vk::SwapchainKHR,
    swapchain_fn: ash::khr::swapchain::Device,
    format: vk::Format,
    extent: vk::Extent2D,
    images: Vec<vk::Image>,
    pool: vk::CommandPool,
    cmd: vk::CommandBuffer,
    image_available: vk::Semaphore,
    render_finished: vk::Semaphore,
    fence: vk::Fence,
    shadow: vk::Image,
    #[allow(dead_code)]
    shadow_memory: vk::DeviceMemory,
    staging: vk::Buffer,
    #[allow(dead_code)]
    staging_memory: vk::DeviceMemory,
    staging_ptr: *mut u8,
    shadow_w: u32,
    shadow_h: u32,
}

// The presenter is only touched while holding PRESENTER's mutex.
unsafe impl Send for Presenter {}

impl Presenter {
    unsafe fn new(hwnd: HWND, width: u32, height: u32) -> anyhow::Result<Self> {
        let entry = Entry::load()?;
        let app = vk::ApplicationInfo::default()
            .application_name(c"nfs4-thrash")
            .application_version(vk::make_api_version(0, 1, 0, 0))
            .engine_name(c"nfs4-thrash")
            .engine_version(vk::make_api_version(0, 1, 0, 0))
            .api_version(vk::make_api_version(0, 1, 3, 0));
        let exts = [
            ash::khr::surface::NAME.as_ptr(),
            ash::khr::win32_surface::NAME.as_ptr(),
        ];
        let instance = entry.create_instance(
            &vk::InstanceCreateInfo::default()
                .application_info(&app)
                .enabled_extension_names(&exts),
            None,
        )?;
        let surface_fn = ash::khr::surface::Instance::new(&entry, &instance);
        let win32_fn = ash::khr::win32_surface::Instance::new(&entry, &instance);
        let hinstance = GetModuleHandleW(ptr::null());
        let surface = win32_fn.create_win32_surface(
            &vk::Win32SurfaceCreateInfoKHR::default()
                .hinstance(hinstance)
                .hwnd(hwnd),
            None,
        )?;

        let physicals = instance.enumerate_physical_devices()?;
        let mut chosen = None;
        for pd in physicals {
            let families = instance.get_physical_device_queue_family_properties(pd);
            for (i, fam) in families.iter().enumerate() {
                let present = surface_fn
                    .get_physical_device_surface_support(pd, i as u32, surface)
                    .unwrap_or(false);
                if fam.queue_flags.contains(vk::QueueFlags::GRAPHICS) && present {
                    chosen = Some((pd, i as u32));
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }
        let (physical, qfam) =
            chosen.ok_or_else(|| anyhow::anyhow!("no Vulkan graphics+present queue"))?;
        let prio = [1.0f32];
        let qinfo = vk::DeviceQueueCreateInfo::default()
            .queue_family_index(qfam)
            .queue_priorities(&prio);
        let dext = [ash::khr::swapchain::NAME.as_ptr()];
        let device = instance.create_device(
            physical,
            &vk::DeviceCreateInfo::default()
                .queue_create_infos(&[qinfo])
                .enabled_extension_names(&dext),
            None,
        )?;
        let queue = device.get_device_queue(qfam, 0);

        let caps = surface_fn.get_physical_device_surface_capabilities(physical, surface)?;
        let formats = surface_fn.get_physical_device_surface_formats(physical, surface)?;
        let format = formats
            .iter()
            .find(|f| f.format == vk::Format::B8G8R8A8_UNORM)
            .or_else(|| formats.first())
            .ok_or_else(|| anyhow::anyhow!("no surface format"))?
            .format;
        let extent = if caps.current_extent.width != u32::MAX {
            caps.current_extent
        } else {
            vk::Extent2D {
                width: width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                height: height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
            }
        };
        let swapchain_fn = ash::khr::swapchain::Device::new(&instance, &device);
        let images_count = (caps.min_image_count + 1).min(if caps.max_image_count == 0 {
            3
        } else {
            caps.max_image_count
        });
        let info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(images_count)
            .image_format(format)
            .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::TRANSFER_DST)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(caps.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(vk::PresentModeKHR::FIFO)
            .clipped(true)
            .old_swapchain(vk::SwapchainKHR::null());
        let swapchain = swapchain_fn.create_swapchain(&info, None)?;
        let images = swapchain_fn.get_swapchain_images(swapchain)?;
        let pool = device.create_command_pool(
            &vk::CommandPoolCreateInfo::default()
                .queue_family_index(qfam)
                .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
            None,
        )?;
        let cmd = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1),
        )?[0];
        let image_available = device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
        let render_finished = device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
        let fence = device.create_fence(
            &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
            None,
        )?;

        let shadow = device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?;
        let req = device.get_image_memory_requirements(shadow);
        let mem_props = instance.get_physical_device_memory_properties(physical);
        let idx = (0..mem_props.memory_type_count)
            .find(|&i| {
                req.memory_type_bits & (1 << i) != 0
                    && mem_props.memory_types[i as usize]
                        .property_flags
                        .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
            })
            .ok_or_else(|| anyhow::anyhow!("no device-local memory"))?;
        let shadow_memory = device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(idx),
            None,
        )?;
        device.bind_image_memory(shadow, shadow_memory, 0)?;

        let staging_size = (width * height * 4) as u64;
        let staging = device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(staging_size)
                .usage(vk::BufferUsageFlags::TRANSFER_SRC),
            None,
        )?;
        let sreq = device.get_buffer_memory_requirements(staging);
        let sidx = (0..mem_props.memory_type_count)
            .find(|&i| {
                sreq.memory_type_bits & (1 << i) != 0
                    && mem_props.memory_types[i as usize].property_flags.contains(
                        vk::MemoryPropertyFlags::HOST_VISIBLE
                            | vk::MemoryPropertyFlags::HOST_COHERENT,
                    )
            })
            .ok_or_else(|| anyhow::anyhow!("no host memory"))?;
        let staging_memory = device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(sreq.size)
                .memory_type_index(sidx),
            None,
        )?;
        device.bind_buffer_memory(staging, staging_memory, 0)?;
        let staging_ptr =
            device.map_memory(staging_memory, 0, staging_size, vk::MemoryMapFlags::empty())?
                as *mut u8;

        Ok(Self {
            _entry: entry,
            instance,
            surface,
            surface_fn,
            device,
            queue,
            swapchain,
            swapchain_fn,
            format,
            extent,
            images,
            pool,
            cmd,
            image_available,
            render_finished,
            fence,
            shadow,
            shadow_memory,
            staging,
            staging_memory,
            staging_ptr,
            shadow_w: width,
            shadow_h: height,
        })
    }

    unsafe fn present(&mut self, data: &[u8], w: u32, h: u32, stretch: bool) -> anyhow::Result<()> {
        if w != self.shadow_w || h != self.shadow_h {
            return Ok(());
        }
        self.device.wait_for_fences(&[self.fence], true, u64::MAX)?;
        let (image_index, _) = match self.swapchain_fn.acquire_next_image(
            self.swapchain,
            u64::MAX,
            self.image_available,
            vk::Fence::null(),
        ) {
            Ok(v) => v,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        self.device.reset_fences(&[self.fence])?;
        self.device
            .reset_command_buffer(self.cmd, vk::CommandBufferResetFlags::empty())?;
        self.device.begin_command_buffer(
            self.cmd,
            &vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
        )?;

        ptr::copy_nonoverlapping(data.as_ptr(), self.staging_ptr, (w * h * 4) as usize);
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        self.device.cmd_pipeline_barrier(
            self.cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .image(self.shadow)
                .subresource_range(range)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        self.device.cmd_copy_buffer_to_image(
            self.cmd,
            self.staging,
            self.shadow,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[vk::BufferImageCopy::default()
                .buffer_offset(0)
                .buffer_row_length(w)
                .buffer_image_height(h)
                .image_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .image_extent(vk::Extent3D {
                    width: w,
                    height: h,
                    depth: 1,
                })],
        );
        self.device.cmd_pipeline_barrier(
            self.cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
                .image(self.shadow)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::TRANSFER_READ)],
        );
        let dst = self.images[image_index as usize];
        self.device.cmd_pipeline_barrier(
            self.cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .image(dst)
                .subresource_range(range)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        // Never distort: fit the source aspect into the swapchain and center it.
        // A 4:3 frontend gets pillarbox; a 16:9 race fills the whole window.
        let src_aspect = w as f32 / h as f32;
        let dst_aspect = self.extent.width as f32 / self.extent.height as f32;
        let (dw, dh) = if src_aspect > dst_aspect {
            (
                self.extent.width,
                (self.extent.width as f32 / src_aspect) as u32,
            )
        } else {
            (
                (self.extent.height as f32 * src_aspect) as u32,
                self.extent.height,
            )
        };
        let dx = (self.extent.width - dw) / 2;
        let dy = (self.extent.height - dh) / 2;
        self.device.cmd_blit_image(
            self.cmd,
            self.shadow,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            dst,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[vk::ImageBlit::default()
                .src_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .src_offsets([
                    vk::Offset3D { x: 0, y: 0, z: 0 },
                    vk::Offset3D {
                        x: w as i32,
                        y: h as i32,
                        z: 1,
                    },
                ])
                .dst_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .dst_offsets([
                    vk::Offset3D {
                        x: dx as i32,
                        y: dy as i32,
                        z: 0,
                    },
                    vk::Offset3D {
                        x: (dx + dw) as i32,
                        y: (dy + dh) as i32,
                        z: 1,
                    },
                ])],
            vk::Filter::LINEAR,
        );
        self.device.cmd_pipeline_barrier(
            self.cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::BOTTOM_OF_PIPE,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                .image(dst)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        self.device.end_command_buffer(self.cmd)?;
        let wait = [self.image_available];
        let signal = [self.render_finished];
        let stages = [vk::PipelineStageFlags::TRANSFER];
        let cbs = [self.cmd];
        self.device.queue_submit(
            self.queue,
            &[vk::SubmitInfo::default()
                .wait_semaphores(&wait)
                .wait_dst_stage_mask(&stages)
                .command_buffers(&cbs)
                .signal_semaphores(&signal)],
            self.fence,
        )?;
        let swapchains = [self.swapchain];
        let indices = [image_index];
        let present = vk::PresentInfoKHR::default()
            .wait_semaphores(&signal)
            .swapchains(&swapchains)
            .image_indices(&indices);
        let _ = self.swapchain_fn.queue_present(self.queue, &present);
        Ok(())
    }
}

const CURSOR: [&[u8]; 16] = [
    b"X..........",
    b"XX.........",
    b"X#X........",
    b"X##X.......",
    b"X###X......",
    b"X####X.....",
    b"X#####X....",
    b"X######X...",
    b"X#######X..",
    b"X########X.",
    b"X#####XXXXX",
    b"X##X#X.....",
    b"X#X.X#X....",
    b"XX..X#X....",
    b"X....X#X...",
    b".....XX....",
];

/// Draw the single software arrow.  The game hides the Windows cursor in its
/// menus and expects the backend to render it; retail loads a cursor sprite
/// through THRASH.  We render it at the presented content rect (the same
/// aspect-fit used by present), not the whole window, so it lines up with
/// clicks in 4:3 pillarbox and 16:9/4K modes.
pub fn draw_cursor(data: &mut [u8], width: u32, height: u32) {
    let Some(hwnd) = find_game_window() else {
        return;
    };
    unsafe {
        let mut p = Point::default();
        if GetCursorPos(&mut p) == 0 {
            return;
        }
        if ScreenToClient(hwnd, &mut p) == 0 {
            return;
        }
        let mut r = Rect::default();
        if GetClientRect(hwnd, &mut r) == 0 {
            return;
        }
        let cw = (r.right - r.left).max(1) as f64;
        let ch = (r.bottom - r.top).max(1) as f64;
        let sa = width as f64 / height as f64;
        let ca = cw / ch;
        let (dw, dh, dx, dy) = if sa > ca {
            (cw, cw / sa, 0.0, (ch - cw / sa) / 2.0)
        } else {
            (ch * sa, ch, (cw - ch * sa) / 2.0, 0.0)
        };
        let sx = (p.x as f64 - dx) * width as f64 / dw;
        let sy = (p.y as f64 - dy) * height as f64 / dh;
        let x0 = sx.round() as i64;
        let y0 = sy.round() as i64;
        // Constant ~32 screen-pixel pointer regardless of the engine canvas.
        let cell = (32.0 * width as f64 / dw).round().clamp(1.0, 64.0) as i64;
        for (row, line) in CURSOR.iter().enumerate() {
            for (col, ch) in line.iter().enumerate() {
                if *ch == b'.' {
                    continue;
                }
                let v = if *ch == b'X' { 0u8 } else { 255u8 };
                for oy in 0..cell {
                    for ox in 0..cell {
                        let x = x0 + col as i64 * cell + ox;
                        let y = y0 + row as i64 * cell + oy;
                        if x < 0 || y < 0 || x >= width as i64 || y >= height as i64 {
                            continue;
                        }
                        let off = ((y as u32 * width + x as u32) * 4) as usize;
                        data[off] = v;
                        data[off + 1] = v;
                        data[off + 2] = v;
                        data[off + 3] = 255;
                    }
                }
            }
        }
    }
}

static PRESENTER: OnceLock<Mutex<Option<Presenter>>> = OnceLock::new();
static INIT_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn presenter() -> &'static Mutex<Option<Presenter>> {
    PRESENTER.get_or_init(|| Mutex::new(None))
}

/// Present the THRASH shadow buffer (BGRA, top-down) to the game window.
/// Retail THRASH_window / sub_10024890: strip WS_EX_TOPMOST and add
/// WS_EX_APPWINDOW so Alt+Tab / taskbar / desktop switches work.
pub fn menu_key_down() -> bool {
    const KEYS: [i32; 7] = [0x26, 0x28, 0x25, 0x27, 0x0D, 0x1B, 0x20];
    unsafe {
        KEYS.iter()
            .any(|&k| (GetAsyncKeyState(k) as u16 & 0x8000) != 0)
    }
}

#[repr(C)]
struct MonitorEnum {
    wanted: i32,
    index: i32,
    found: isize,
    first: isize,
}

fn monitor_device_index(info: &MonitorInfoEx) -> i32 {
    let end = info
        .sz_device
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(info.sz_device.len());
    let mut start = end;
    while start > 0 && info.sz_device[start - 1].is_ascii_digit() {
        start -= 1;
    }
    if start == end {
        return 0;
    }
    let mut value = 0i32;
    for &b in &info.sz_device[start..end] {
        value = value.saturating_mul(10).saturating_add((b - b'0') as i32);
    }
    value
}

extern "system" fn monitor_enum_cb(
    hmonitor: isize,
    _hdc: isize,
    _rect: *mut Rect,
    lparam: isize,
) -> i32 {
    unsafe {
        let state = &mut *(lparam as *mut MonitorEnum);
        state.index += 1;
        if state.first == 0 {
            state.first = hmonitor;
        }
        let mut info = MonitorInfoEx::default();
        info.cb_size = core::mem::size_of::<MonitorInfoEx>() as u32;
        if GetMonitorInfoA(hmonitor, &mut info) != 0 && monitor_device_index(&info) == state.wanted
        {
            state.found = hmonitor;
            return 0;
        }
        1
    }
}

fn chosen_monitor_rect(hwnd: HWND, wanted: i32) -> Rect {
    unsafe {
        let mut hmonitor = 0isize;
        if wanted > 0 {
            let mut state = MonitorEnum {
                wanted,
                index: 0,
                found: 0,
                first: 0,
            };
            let _ = EnumDisplayMonitors(
                0,
                ptr::null(),
                monitor_enum_cb,
                &mut state as *mut MonitorEnum as isize,
            );
            hmonitor = state.found;
        }
        if hmonitor == 0 {
            hmonitor = MonitorFromWindow(hwnd, 2);
        }
        let mut info = MonitorInfoEx::default();
        info.cb_size = core::mem::size_of::<MonitorInfoEx>() as u32;
        if hmonitor != 0 && GetMonitorInfoA(hmonitor, &mut info) != 0 {
            return info.rc_monitor;
        }
        Rect {
            left: 0,
            top: 0,
            right: GetSystemMetrics(0),
            bottom: GetSystemMetrics(1),
        }
    }
}

/// Retail 0x10023340: apply [Display] WindowMode/Monitor/Windowed* once per
/// HWND before creating the Vulkan surface.  Mode 0 preserves the game's
/// window; 1 = windowed frame, 2 = borderless window, 3/4 = monitor-sized
/// borderless (FSE is not implemented, so 4 falls back to borderless).
pub fn apply_window_mode(hwnd: HWND) {
    use std::sync::atomic::Ordering;
    if hwnd == 0 || !unsafe { IsWindow(hwnd) != 0 } {
        return;
    }
    let last = WINDOW_MODE_APPLIED_HWND.load(Ordering::Relaxed);
    if last == hwnd {
        return;
    }
    WINDOW_MODE_APPLIED_HWND.store(hwnd, Ordering::Relaxed);
    let mode = WINDOW_MODE.load(Ordering::Relaxed).clamp(0, 4);
    if mode == 0 {
        crate::log_line(
            "[WINDOW] WindowMode=0: preserving NFS4's original window style and bounds.",
        );
        return;
    }
    let monitor = chosen_monitor_rect(hwnd, WINDOW_MONITOR.load(Ordering::Relaxed));
    let mon_w = monitor.right - monitor.left;
    let mon_h = monitor.bottom - monitor.top;
    let client_w = WINDOWED_WIDTH.load(Ordering::Relaxed);
    let client_h = WINDOWED_HEIGHT.load(Ordering::Relaxed);
    let style: u32 = if mode == 1 { 0x14CF_0000 } else { 0x9400_0000 };
    let exstyle: u32 = 0x0004_0000;
    let (mut x, mut y, mut outer_w, mut outer_h) = if mode == 1 {
        let mut r = Rect {
            left: 0,
            top: 0,
            right: client_w,
            bottom: client_h,
        };
        let _ = unsafe { AdjustWindowRectEx(&mut r, style, 0, exstyle) };
        (0, 0, r.right - r.left, r.bottom - r.top)
    } else if mode == 2 {
        (0, 0, client_w, client_h)
    } else {
        (monitor.left, monitor.top, mon_w, mon_h)
    };
    if mode < 3 {
        let want_x = WINDOWED_X.load(Ordering::Relaxed);
        let want_y = WINDOWED_Y.load(Ordering::Relaxed);
        x = if want_x < 0 {
            monitor.left + (mon_w - outer_w) / 2
        } else {
            want_x
        };
        y = if want_y < 0 {
            monitor.top + (mon_h - outer_h) / 2
        } else {
            want_y
        };
    }
    unsafe {
        let _ = SetWindowLongW(hwnd, -16, style as i32);
        let _ = SetWindowLongW(hwnd, -20, exstyle as i32);
        let _ = SetWindowPos(hwnd, -2, x, y, outer_w, outer_h, 0x60);
    }
    crate::log_line(format!(
        "[WINDOW] WindowMode={mode} applied: client target={client_w}x{client_h} outer={outer_w}x{outer_h} at {x},{y}{}",
        if mode == 4 { " (exclusive requested; borderless fallback)" } else { "" }
    ));
}

pub fn enable_alt_tab(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongW(hwnd, -20) as u32;
        let desired = (ex & 0xFFFB_FF77) | 0x0004_0000;
        if desired != ex {
            SetWindowLongW(hwnd, -20, desired as i32);
        }
        // HWND_NOTOPMOST = -2; SWP_NOSIZE|SWP_NOMOVE|SWP_NOACTIVATE|SWP_FRAMECHANGED
        SetWindowPos(hwnd, -2, 0, 0, 0, 0, 0x33);
    }
}

pub fn present_shadow(data: &[u8], width: u32, height: u32, stretch: bool) -> bool {
    if let Some(hwnd) = find_game_window() {
        enable_alt_tab(hwnd);
    }
    if INIT_FAILED.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    let mut guard = presenter().lock().unwrap();
    if let Some(p) = guard.as_ref() {
        if p.shadow_w != width || p.shadow_h != height {
            crate::log_line(format!(
                "win32: resolution change {}x{} -> {}x{}; recreating swapchain",
                p.shadow_w, p.shadow_h, width, height
            ));
            *guard = None;
        }
    }
    if guard.is_none() {
        let Some(hwnd) = find_game_window() else {
            crate::log_line("win32: game window not found");
            return false;
        };
        let (w, h) = {
            let mut r = Rect::default();
            unsafe { GetClientRect(hwnd, &mut r) };
            (
                (r.right - r.left).max(1) as u32,
                (r.bottom - r.top).max(1) as u32,
            )
        };
        crate::log_line(format!("win32: hwnd={hwnd:#x} client={w}x{h}"));
        match unsafe { Presenter::new(hwnd, width, height) } {
            Ok(p) => {
                crate::log_line(format!(
                    "win32: vulkan ready swapchain={}x{} format={}",
                    p.extent.width,
                    p.extent.height,
                    p.format.as_raw()
                ));
                *guard = Some(p);
            }
            Err(e) => {
                crate::log_line(format!("win32: init failed: {e:?}"));
                INIT_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                return false;
            }
        }
    }
    let p = guard.as_mut().unwrap();
    match unsafe { p.present(data, width, height, stretch) } {
        Ok(()) => true,
        Err(e) => {
            crate::log_line(format!("win32: present failed: {e:?}"));
            false
        }
    }
}
