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

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(cb: extern "system" fn(HWND, isize) -> i32, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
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
    fn GetForegroundWindow() -> HWND;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: isize, base: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

static SET_CURSOR_POS_HOOK: OnceLock<()> = OnceLock::new();
const IAT_SET_CURSOR_POS: usize = 0x58F7EC;

fn game_base() -> usize {
    let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
    unsafe { GetModuleHandleW(name.as_ptr()) as usize }
}

extern "system" fn set_cursor_pos_hook(x: i32, y: i32) -> i32 {
    // The game warps the OS pointer to its native cursor (sub_54DCE0 via
    // sub_55CAA0) so the pointer stays captured inside the engine canvas.
    // Our canvas lives inside a bigger window, so that warp would park the
    // pointer in the canvas corner and the game would read that corner back
    // forever (frozen cursor).  The window subclass remaps WM mouse messages to
    // canvas coordinates, so the warp is unnecessary: keep the pointer under
    // the user's hand.
    if crate::gpu::menu_mode() {
        // The driver feeds the native cursor from the real pointer, so the
        // game must not drag the pointer into its 640x480 canvas box.
        return 0;
    }
    unsafe { SetCursorPos(x, y) }
}

pub fn install_set_cursor_pos_hook() {
    #[cfg(target_arch = "x86")]
    unsafe {
        SET_CURSOR_POS_HOOK.get_or_init(|| {
            let base = game_base();
            if base == 0 {
                return;
            }
            let addr = (base + IAT_SET_CURSOR_POS - 0x400000) as *mut usize;
            let value = set_cursor_pos_hook as usize;
            if *addr == value {
                return;
            }
            let mut old = 0u32;
            if VirtualProtect(addr as *mut u8, 4, 0x40, &mut old) != 0 {
                *addr = value;
                FlushInstructionCache(GetCurrentProcess(), addr as *const u8, 4);
                let mut ignored = 0u32;
                VirtualProtect(addr as *mut u8, 4, old, &mut ignored);
                crate::log_line("input: menu SetCursorPos hook installed");
            }
        });
    }
}

static INPUT_DEBUG: OnceLock<bool> = OnceLock::new();
static WM_LOG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static DI_LOG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn input_debug() -> bool {
    *INPUT_DEBUG.get_or_init(|| std::env::var_os("THRASH_INPUT_DEBUG").is_some())
}
static DINPUT_ORIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DINPUT_PATCHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DINPUT_FRAC: OnceLock<Mutex<(f64, f64)>> = OnceLock::new();
static MOUSE_HOOKS: OnceLock<Mutex<std::collections::HashMap<isize, isize>>> = OnceLock::new();
static POINTER_LAST: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(i64::MIN);

/// Client pixel -> engine canvas coordinate through the same aspect-fit the
/// presenter uses.  The game stores WM mouse positions in dword_9EDAD4/AD0 and
/// clamps them to 640x480; on our larger window that clamp would saturate at
/// the canvas edge, so the window subclass feeds already-mapped coordinates.
fn client_to_canvas(x: i32, y: i32) -> Option<(i32, i32)> {
    let (mw, mh) = crate::gpu::mode_size();
    if mw == 0 || mh == 0 {
        return None;
    }
    let (cw, ch) = client_size()?;
    let (cw, ch) = (cw as f64, ch as f64);
    let ma = mw as f64 / mh as f64;
    let ca = cw / ch;
    let (vw, vh, ox, oy) = if ma > ca {
        (cw, cw / ma, 0.0, (ch - cw / ma) / 2.0)
    } else {
        (ch * ma, ch, (cw - ch * ma) / 2.0, 0.0)
    };
    let cx = ((x as f64 - ox) * mw as f64 / vw).round() as i32;
    let cy = ((y as f64 - oy) * mh as f64 / vh).round() as i32;
    Some((cx.clamp(0, mw as i32 - 1), cy.clamp(0, mh as i32 - 1)))
}

fn is_mouse_message(msg: u32) -> bool {
    matches!(
        msg,
        0x0200 | 0x0201 | 0x0202 | 0x0203 | 0x0204 | 0x0205 | 0x0206 | 0x0207 | 0x020A
    )
}

extern "system" fn mouse_wndproc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    let old = MOUSE_HOOKS
        .get()
        .and_then(|m| m.lock().ok().and_then(|g| g.get(&hwnd).copied()));
    let Some(old) = old else { return 0 };
    let mut lp = lparam;
    let raw_lp = lparam;
    if crate::gpu::menu_mode() {
        if is_mouse_message(msg) {
            let x = (lparam as u32 & 0xffff) as i16 as i32;
            let y = ((lparam as u32 >> 16) & 0xffff) as i16 as i32;
            if let Some((cx, cy)) = client_to_canvas(x, y) {
                lp = ((cy << 16) | (cx & 0xffff)) as isize;
            }
        } else if msg == 0x020A {
            // WM_MOUSEWHEEL carries screen coordinates.
            let x = (lparam as u32 & 0xffff) as i16 as i32;
            let y = ((lparam as u32 >> 16) & 0xffff) as i16 as i32;
            let mut p = Point { x, y };
            unsafe {
                if ScreenToClient(hwnd, &mut p) != 0 {
                    if let Some((cx, cy)) = client_to_canvas(p.x, p.y) {
                        lp = ((cy << 16) | (cx & 0xffff)) as isize;
                    }
                }
            }
        }
    }
    if input_debug() && is_mouse_message(msg) {
        let n = WM_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 40 && lp != raw_lp {
            let rx = (raw_lp as u32 & 0xffff) as i16 as i32;
            let ry = ((raw_lp as u32 >> 16) & 0xffff) as i16 as i32;
            let mx = (lp as u32 & 0xffff) as i16 as i32;
            let my = ((lp as u32 >> 16) & 0xffff) as i16 as i32;
            crate::log_line(format!(
                "input: msg={msg:#x} raw=({rx},{ry}) mapped=({mx},{my})"
            ));
        }
    }
    unsafe { CallWindowProcW(old, hwnd, msg, wparam, lp) }
}

pub fn install_mouse_mapping(hwnd: HWND) {
    let map = MOUSE_HOOKS.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    let mut guard = map.lock().unwrap();
    if guard.contains_key(&hwnd) {
        return;
    }
    let old = unsafe { SetWindowLongW(hwnd, -4, mouse_wndproc as usize as i32) };
    if old != 0 {
        guard.insert(hwnd, old as isize);
        crate::log_line(format!("input: menu mouse message mapping hwnd={hwnd:#x}"));
    }
}

pub fn sync_mouse_window() {
    if let Some(hwnd) = find_game_window() {
        install_mouse_mapping(hwnd);
    }
}

extern "system" fn get_device_data_hook(
    this: *mut std::ffi::c_void,
    cb_object_data: u32,
    data: *mut u8,
    inout: *mut u32,
    flags: u32,
) -> i32 {
    let orig = DINPUT_ORIG.load(std::sync::atomic::Ordering::Relaxed);
    if orig == 0 {
        return -2147467259;
    }
    let orig: extern "system" fn(*mut std::ffi::c_void, u32, *mut u8, *mut u32, u32) -> i32 =
        unsafe { std::mem::transmute(orig) };
    let in_before = if inout.is_null() {
        u32::MAX
    } else {
        unsafe { *inout }
    };
    let hr = orig(this, cb_object_data, data, inout, flags);
    if input_debug() {
        let n = DI_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 40 || n % 400 == 0 {
            let cnt = if inout.is_null() {
                0
            } else {
                unsafe { *inout }
            };
            let first = if cnt > 0 && !data.is_null() {
                unsafe { *(data as *const u32) }
            } else {
                u32::MAX
            };
            if cnt > 0 && !data.is_null() && n < 4000 {
                unsafe {
                    let mut parts = String::new();
                    for i in 0..cnt.min(4) as usize {
                        let e = data.add(i * 16);
                        let ofs = *(e as *const u32);
                        let val = *(e.add(4) as *const i32);
                        parts.push_str(&format!(" [{ofs}:{val}]"));
                    }
                    crate::log_line(format!("input: EVENTS#{n} cnt={cnt}{parts}"));
                }
            }
            crate::log_line(format!(
                "input: GetDeviceData#{n} hr={hr:#x} events={cnt} requested={in_before} \
                 flags={flags:#x} bufsize={cb_object_data} first_ofs={first} this={this:p}"
            ));
            // Probe IDirectInputDevice8::GetDeviceState (+36) so we can tell a
            // dead device from an empty event buffer.
            if n % 800 == 0 {
                unsafe {
                    let vt = *(this as *const usize);
                    if vt != 0 {
                        let get_state = *((vt + 36) as *const usize);
                        if get_state != 0 {
                            let f: extern "system" fn(*mut std::ffi::c_void, u32, *mut u8) -> i32 =
                                std::mem::transmute(get_state);
                            // DIMOUSESTATE is 16 bytes; any other cbData makes
                            // DirectInput return E_INVALIDARG.
                            let mut buf = [0u8; 16];
                            let shr = f(this, 16, buf.as_mut_ptr());
                            let lx = i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
                            let ly = i32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
                            let lz = i32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
                            let btn = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
                            crate::log_line(format!(
                                "input: GetDeviceState hr={shr:#x} l=({lx},{ly},{lz}) buttons={btn:#x}"
                            ));
                        }
                    }
                }
            }
        }
    }
    if hr < 0
        || !crate::gpu::menu_mode()
        || data.is_null()
        || inout.is_null()
        || cb_object_data < 16
    {
        return hr;
    }
    // Keyboard navigation (sub_4EC710) owns the native cursor until the user
    // actually moves the mouse; otherwise our absolute feed would overwrite the
    // selected item every frame and lock the menu pointer.
    if menu_key_down() {
        POINTER_LAST.store(i64::MIN, std::sync::atomic::Ordering::Relaxed);
        return hr;
    }
    let Some((cx, cy)) = physical_canvas_pos() else {
        return hr;
    };
    POINTER_LAST.store(
        ((cx as i64) << 32) | (cy as u32 as i64),
        std::sync::atomic::Ordering::Relaxed,
    );
    // Mouse mode: drop the relative axis events and feed the game the same
    // absolute native cursor it would have accumulated (sub_46D730 clamps and
    // republishes dword_689510/514, and dword_829060 keeps sub_46CFD0 drawing
    // the MOUSE.FSH sprite).  Button and wheel events stay intact.
    let count = unsafe { *inout } as usize;
    for i in 0..count {
        let event = unsafe { data.add(i * 16) };
        let ofs = unsafe { *(event as *const u32) };
        if ofs == 0 || ofs == 4 {
            unsafe { *(event.add(4) as *mut i32) = 0 };
        }
    }
    let base = game_base();
    if base == 0 {
        return hr;
    }
    unsafe {
        *((base + 0x289510) as *mut i32) = cx;
        *((base + 0x289514) as *mut i32) = cy;
        let now = *((base + 0x5E6D54) as *const i32);
        *((base + 0x429060) as *mut i32) = now.saturating_add(640);
        if input_debug() {
            let n = DI_LOG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 60 {
                crate::log_line(format!("input: feed native=({cx},{cy}) now={now}"));
            }
        }
    }
    hr
}

/// Real OS pointer -> engine canvas coordinate.
fn physical_canvas_pos() -> Option<(i32, i32)> {
    let hwnd = find_game_window()?;
    let mut p = Point::default();
    unsafe {
        if GetCursorPos(&mut p) == 0 || ScreenToClient(hwnd, &mut p) == 0 {
            return None;
        }
    }
    client_to_canvas(p.x, p.y)
}

fn menu_scale() -> Option<(f64, f64)> {
    let (mw, mh) = crate::gpu::mode_size();
    if mw == 0 || mh == 0 {
        return None;
    }
    let (cw, ch) = client_size()?;
    let (cw, ch) = (cw as f64, ch as f64);
    let ma = mw as f64 / mh as f64;
    let ca = cw / ch;
    let (vw, vh) = if ma > ca {
        (cw, cw / ma)
    } else {
        (ch * ma, ch)
    };
    if vw <= 0.0 || vh <= 0.0 {
        return None;
    }
    Some((mw as f64 / vw, mh as f64 / vh))
}

/// Retail sub_10005D30/sub_10005900: hook the game's DirectInput mouse device
/// GetDeviceData.  The game clamps its native cursor to the 640x480 engine
/// canvas, so unscaled physical deltas saturate at the screen edge and the
/// menu cursor stops/disappears.  Scale X/Y deltas by logical/physical content
/// rect, exactly like retail's [INPUT][DINPUT_SCALE] wrapper path.
pub fn install_dinput_hook() {
    #[cfg(target_arch = "x86")]
    unsafe {
        // Re-checked every frame on purpose: the game destroys and recreates
        // its DirectInput device when the video mode changes, and a one-shot
        // patch silently disappeared with it.
        let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
        let base = GetModuleHandleW(name.as_ptr()) as usize;
        if base == 0 {
            return;
        }
        let obj = *((base + 0x289440) as *const usize);
        if obj == 0 {
            return;
        }
        let vt = *(obj as *const usize);
        if vt == 0 {
            return;
        }
        let slot = (vt + 40) as *mut usize;
        let old = *slot;
        if old == 0 || old == get_device_data_hook as usize {
            return;
        }
        let mut old_protect = 0u32;
        if VirtualProtect(slot as *mut u8, 4, 0x40, &mut old_protect) == 0 {
            return;
        }
        DINPUT_ORIG.store(old, std::sync::atomic::Ordering::Relaxed);
        *slot = get_device_data_hook as usize;
        FlushInstructionCache(GetCurrentProcess(), slot as *const u8, 4);
        let mut ignored = 0u32;
        VirtualProtect(slot as *mut u8, 4, old_protect, &mut ignored);
        DINPUT_PATCHED.store(true, std::sync::atomic::Ordering::Relaxed);
        crate::log_line(format!(
            "input: DirectInput GetDeviceData hook installed old={old:#x}"
        ));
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

pub fn client_size() -> Option<(u32, u32)> {
    let hwnd = find_game_window()?;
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
