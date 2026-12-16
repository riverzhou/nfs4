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
    fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    fn SetWindowLongW(hwnd: HWND, index: i32, value: i32) -> i32;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetForegroundWindow() -> HWND;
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
/// Client-space position of the OS pointer and whether the game is foreground.
pub fn cursor_client_pos() -> Option<(i32, i32)> {
    unsafe {
        let hwnd = find_game_window()?;
        if GetForegroundWindow() != hwnd {
            return None;
        }
        let mut p = Point::default();
        if GetCursorPos(&mut p) == 0 || ScreenToClient(hwnd, &mut p) == 0 {
            return None;
        }
        Some((p.x, p.y))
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
