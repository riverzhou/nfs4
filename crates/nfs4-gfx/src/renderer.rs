//! Vulkan backend for the NFS4 THRASH driver.
//!
//! The renderer is deliberately close to the capabilities of the 1999 Direct3D
//! 6/7 renderer that the original game shipped with:
//!
//! * one window / one swapchain,
//! * transformed vertices (`RVX`) with a diffuse colour and one texture stage,
//! * a depth buffer, alpha blending and a flat clear,
//! * textures uploaded from the game's FSH bitmaps,
//! * no shader permutations: one pipeline for 3D, one for UI.
//!
//! Everything above this layer (the THRASH state machine, batching, texture
//! cache) lives in [`crate::thrash`].

use std::ffi::{c_char, CStr, CString};
use std::mem::size_of;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn CreateWaitableTimerExW(
        attrs: *const std::ffi::c_void,
        name: *const u16,
        flags: u32,
        access: u32,
    ) -> isize;
    fn CreateWaitableTimerW(attrs: *const std::ffi::c_void, manual: i32, name: *const u16)
        -> isize;
    fn SetWaitableTimer(
        timer: isize,
        due: *const i64,
        period: i32,
        completion: *const std::ffi::c_void,
        arg: *const std::ffi::c_void,
        resume: i32,
    ) -> i32;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn Sleep(ms: u32);
}
#[link(name = "user32")]
extern "system" {
    fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
    fn GetForegroundWindow() -> isize;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
}
use ash::vk;

use crate::thrash::Rvx;

static DRAWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Retail 0x10007A70 uses a high-resolution waitable timer for mode/FPS
/// pacing; std::thread::sleep on Windows has ~15.6ms granularity.
fn sleep_precise(d: std::time::Duration) {
    #[cfg(windows)]
    unsafe {
        use std::sync::OnceLock;
        static TIMER: OnceLock<isize> = OnceLock::new();
        let timer = *TIMER.get_or_init(|| {
            // CREATE_WAITABLE_TIMER_HIGH_RESOLUTION = 2; TIMER_ALL_ACCESS.
            let h = CreateWaitableTimerExW(std::ptr::null(), std::ptr::null(), 2, 0x1F_0003);
            if h != 0 {
                h
            } else {
                CreateWaitableTimerW(std::ptr::null(), 0, std::ptr::null())
            }
        });
        if timer != 0 {
            let nanos = d.as_nanos().max(100);
            let due = -((nanos / 100) as i64);
            if SetWaitableTimer(timer, &due, 0, std::ptr::null(), std::ptr::null(), 0) != 0 {
                let _ = WaitForSingleObject(timer, u32::MAX);
                return;
            }
        }
    }
    std::thread::sleep(d);
}

/// Retail 0x100249E0: acquire FSE; if it returns INITIALIZATION_FAILED while
/// the window is visible but not foreground, wait up to 250 ms for the window
/// to become foreground and retry once.
#[cfg(windows)]
unsafe fn acquire_fse_with_retry(
    instance: &ash::Instance,
    device: &ash::Device,
    swapchain: vk::SwapchainKHR,
    hwnd: isize,
) -> bool {
    let fse = ash::ext::full_screen_exclusive::Device::new(instance, device);
    let mut res = fse.acquire_full_screen_exclusive_mode(swapchain);
    if let Err(e) = res {
        if e == vk::Result::ERROR_INITIALIZATION_FAILED
            && GetForegroundWindow() != hwnd
            && IsWindowVisible(hwnd) != 0
            && IsIconic(hwnd) == 0
        {
            let mut waited_ms = 0u32;
            for _ in 0..40 {
                Sleep(10);
                waited_ms += 10;
                if GetForegroundWindow() == hwnd {
                    res = fse.acquire_full_screen_exclusive_mode(swapchain);
                    break;
                }
            }
            log::info!(
                "[WINDOW] exclusive foreground retry result={} waitedMs={}.",
                match res {
                    Ok(()) => 0,
                    Err(e) => e.as_raw(),
                },
                waited_ms
            );
        }
    }
    match res {
        Ok(()) => {
            log::info!("[WINDOW] Exclusive fullscreen: active.");
            true
        }
        Err(e) => {
            log::warn!(
                "[WINDOW] Exclusive fullscreen unavailable (Vulkan result {}); trying another presentation mode.",
                e.as_raw()
            );
            false
        }
    }
}

/// Retail 0x1002F820/0x1003D590 uses one main command buffer, one frame
/// fence and one acquire semaphore (0x1002E470 logs "acquire=1
/// present=<image count>"); keeping one frame in flight makes the semaphore
/// reuse valid and matches retail's submission/fence model.
const MAX_FRAMES_IN_FLIGHT: usize = 1;
/// Retail 0x1002C360/0x10033AC0 texture reuse cache: up to 512 entries /8 MiB.
const TEXTURE_CACHE_MAX_ENTRIES: usize = 512;
const TEXTURE_CACHE_MAX_BYTES: u64 = 8 * 1024 * 1024;
const VERTEX_BUFFER_SIZE: u64 = 32 * 1024 * 1024;
const INDEX_BUFFER_SIZE: u64 = 8 * 1024 * 1024;
/// 48 bytes: viewport.xy + pad + tint.rgba + params.xyzw (x = depth bias), delivered through a dynamically
/// offset uniform buffer (WGSL has no push-constant address space).
const UNIFORM_DATA_SIZE: u64 = 96;

/// Highest visual standard: 4x MSAA on the scene pass.
const MSAA_SAMPLES: vk::SampleCountFlags = vk::SampleCountFlags::TYPE_4;

/// Retail 0x1002E030(0/1): the first use of an overlay layer in a frame uses
/// loadOp=CLEAR (UNDEFINED -> SHADER_READ_ONLY_OPTIMAL); a later re-entry into
/// the same layer uses loadOp=LOAD (SHADER_READ_ONLY_OPTIMAL -> ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverlayLayerPassMode {
    Clear,
    Load,
}

/// Current command-buffer render pass state.  Split overlay transitions are
/// driven by `begin_overlay_hud` / `switch_overlay_layer` / `composite_overlay`
/// (retail 0x10029E80 / 0x1002A130 / 0x1002A3A0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RenderPassPhase {
    Closed,
    Main,
    Overlay(u8),
    Composite,
}

/// Pure frame-local overlay layer selection state (retail byte_1009460C /
/// byte_1009463C / byte_110D7DAE / byte_110D7DDC).
#[derive(Clone, Debug, PartialEq, Eq)]
struct OverlayFrameState {
    initialized: [bool; 2],
    active: bool,
    current_layer: u8,
    layer1_used: bool,
}

impl Default for OverlayFrameState {
    fn default() -> Self {
        Self {
            initialized: [false, false],
            active: false,
            current_layer: 0,
            layer1_used: false,
        }
    }
}

impl OverlayFrameState {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn enter_layer(&mut self, layer: u8) -> OverlayLayerPassMode {
        let idx = if layer == 1 { 0 } else { 1 };
        let mode = overlay_layer_pass_mode(self.initialized[idx]);
        if !self.initialized[idx] {
            self.initialized[idx] = true;
        }
        self.active = true;
        self.current_layer = layer;
        if layer == 1 {
            self.layer1_used = true;
        }
        mode
    }

    fn finish_composite(&mut self) {
        self.active = false;
        self.current_layer = 0;
        self.layer1_used = false;
    }
}

fn overlay_layer_pass_mode(initialized: bool) -> OverlayLayerPassMode {
    if initialized {
        OverlayLayerPassMode::Load
    } else {
        OverlayLayerPassMode::Clear
    }
}

/// Retail 0x1002A3A0: layer1 is composited only when byte_110D7DDC is set;
/// layer2 is always composited and comes after layer1.
fn overlay_composite_layers(layer1_used: bool) -> &'static [u8] {
    if layer1_used {
        &[1, 2]
    } else {
        &[2]
    }
}

/// Pure completion plan so the state machine can be tested without a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OverlayCompletionPlan {
    end_open_pass: bool,
    run_composite_pass: bool,
    draw_layers: bool,
    draw_layer1: bool,
}

fn plan_overlay_completion(phase: RenderPassPhase, layer1_used: bool) -> OverlayCompletionPlan {
    match phase {
        RenderPassPhase::Closed => OverlayCompletionPlan {
            end_open_pass: false,
            run_composite_pass: false,
            draw_layers: false,
            draw_layer1: false,
        },
        RenderPassPhase::Main => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: true,
            draw_layers: false,
            draw_layer1: false,
        },
        RenderPassPhase::Overlay(_) => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: true,
            draw_layers: true,
            draw_layer1: layer1_used,
        },
        RenderPassPhase::Composite => OverlayCompletionPlan {
            end_open_pass: true,
            run_composite_pass: false,
            draw_layers: false,
            draw_layer1: false,
        },
    }
}

struct OverlayLayer {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    framebuffer: vk::Framebuffer,
    descriptor: vk::DescriptorSet,
}

static ANISOTROPY_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// `[Display] AnisotropicFiltering` mapped to retail's level (0=1x, 1=2x,
/// 2=4x, 3=8x, 4=16x).  Retail defaults to 4 (16x).
static ANISOTROPY_LEVEL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(4);
/// Raw `[Display] AnisotropicFiltering` value for the retail log line
/// `[QUALITY] anisotropic filtering=%u level=%d ...` (0x100238B0).
static ANISOTROPY_RAW_LEVEL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(4);
/// `[Display] AntiAliasing`: 0/1/2/>=3 -> 1/2/4/8 samples.  Retail defaults to
/// 4x when the key is absent.
static MSAA_REQUEST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(4);
/// Raw `[Display] AntiAliasing` value for the retail log line
/// `[QUALITY] MSAA=%ux level=%d ...` (0x1002CF10).
static MSAA_LEVEL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(2);
// The HUD alone issues a draw per label, tick and glyph run, and the scene over a
// thousand batches; 4096 was exhausted and later draws - the bottom half of the
// position list among them - were silently dropped every frame.
const MAX_DRAWS_PER_FRAME: u32 = 16384;

/// Retail `sub_1002C1C0`: mip levels are only generated when both dimensions
/// are larger than 64 (and the format supports linear blit); otherwise the
/// image has a single level.  The chain halves each dimension until 1x1.
fn retail_mip_levels(width: u32, height: u32) -> u32 {
    if width <= 64 || height <= 64 {
        return 1;
    }
    let (mut w, mut h) = (width, height);
    let mut levels = 1u32;
    while w > 1 || h > 1 {
        w = (w >> 1).max(1);
        h = (h >> 1).max(1);
        levels += 1;
    }
    levels
}

/// Retail `0x100249E0` presentation mode selection:
/// - default (uncapped off): FIFO;
/// - uncapped on: MAILBOX if available, else IMMEDIATE, else FIFO.
fn choose_present_mode(modes: &[vk::PresentModeKHR], prefer_uncapped: bool) -> vk::PresentModeKHR {
    if prefer_uncapped {
        for wanted in [
            vk::PresentModeKHR::MAILBOX,
            vk::PresentModeKHR::IMMEDIATE,
            vk::PresentModeKHR::FIFO,
        ] {
            if modes.contains(&wanted) {
                return wanted;
            }
        }
    } else if modes.contains(&vk::PresentModeKHR::FIFO) {
        return vk::PresentModeKHR::FIFO;
    }
    modes.first().copied().unwrap_or(vk::PresentModeKHR::FIFO)
}

/// Retail swapchain minImageCount calculation (0x100249E0):
/// base is 3 when the chosen mode is MAILBOX/IMMEDIATE, else 2; surface
/// min/max are respected; triple buffering adds one and clamps to max.
/// Retail 0x100249E0 FSE alternate present-mode retry: when the selected
/// mode is MAILBOX and IMMEDIATE is available (or vice versa), retry FSE with
/// the other mode before falling back to the borderless swapchain.
fn alternate_present_mode(
    current: vk::PresentModeKHR,
    modes: &[vk::PresentModeKHR],
) -> Option<vk::PresentModeKHR> {
    match current {
        vk::PresentModeKHR::MAILBOX if modes.contains(&vk::PresentModeKHR::IMMEDIATE) => {
            Some(vk::PresentModeKHR::IMMEDIATE)
        }
        vk::PresentModeKHR::IMMEDIATE if modes.contains(&vk::PresentModeKHR::MAILBOX) => {
            Some(vk::PresentModeKHR::MAILBOX)
        }
        _ => None,
    }
}

struct CreatedSwapchain {
    swapchain: vk::SwapchainKHR,
    images: Vec<vk::Image>,
    present_mode: vk::PresentModeKHR,
    min_image_count: u32,
    fse_active: bool,
}

/// Create a swapchain with the selected present mode; when exclusive
/// fullscreen was requested, try retail 0x100249E0's alternate MAILBOX <->
/// IMMEDIATE retry, then fall back to a borderless swapchain without the FSE
/// pNext chain.
#[allow(clippy::too_many_arguments)]
unsafe fn create_swapchain_with_fse_retry(
    instance: &ash::Instance,
    device: &ash::Device,
    swapchain_fn: &ash::khr::swapchain::Device,
    caps: &vk::SurfaceCapabilitiesKHR,
    surface: vk::SurfaceKHR,
    format: vk::Format,
    extent: vk::Extent2D,
    present_modes: &[vk::PresentModeKHR],
    preferred_present_mode: vk::PresentModeKHR,
    triple: bool,
    fse_requested: bool,
    fse_hwnd: isize,
) -> Result<CreatedSwapchain> {
    let mut present_mode = preferred_present_mode;
    let mut min_image_count = desired_swapchain_images(caps, present_mode, triple);
    let create_fse_hwnd = if fse_requested { fse_hwnd } else { 0 };
    let (mut swapchain, mut images) = create_swapchain(
        swapchain_fn,
        caps,
        surface,
        min_image_count,
        format,
        present_mode,
        extent,
        create_fse_hwnd,
    )?;
    let mut fse_active = false;
    #[cfg(windows)]
    if fse_requested && fse_hwnd != 0 {
        fse_active = acquire_fse_with_retry(instance, device, swapchain, fse_hwnd);
        if !fse_active {
            let recreate_borderless =
                |present_mode: vk::PresentModeKHR,
                 swapchain: vk::SwapchainKHR|
                 -> Result<(vk::SwapchainKHR, Vec<vk::Image>, u32)> {
                    let fallback_count = desired_swapchain_images(caps, present_mode, triple);
                    swapchain_fn.destroy_swapchain(swapchain, None);
                    let (s3, i3) = create_swapchain(
                        swapchain_fn,
                        caps,
                        surface,
                        fallback_count,
                        format,
                        present_mode,
                        extent,
                        0,
                    )?;
                    log::info!(
                        "full-screen exclusive fallback present={} borderless",
                        present_mode.as_raw()
                    );
                    Ok((s3, i3, fallback_count))
                };
            if let Some(alt) = alternate_present_mode(present_mode, present_modes) {
                swapchain_fn.destroy_swapchain(swapchain, None);
                let alt_count = desired_swapchain_images(caps, alt, triple);
                let (s2, i2) = create_swapchain(
                    swapchain_fn,
                    caps,
                    surface,
                    alt_count,
                    format,
                    alt,
                    extent,
                    fse_hwnd,
                )?;
                if acquire_fse_with_retry(instance, device, s2, fse_hwnd) {
                    swapchain = s2;
                    images = i2;
                    present_mode = alt;
                    min_image_count = alt_count;
                    fse_active = true;
                    log::info!(
                        "full-screen exclusive alternate retry present={} active",
                        alt.as_raw()
                    );
                } else {
                    let fallback_present = preferred_present_mode;
                    let (s3, i3, n3) = recreate_borderless(fallback_present, s2)?;
                    swapchain = s3;
                    images = i3;
                    present_mode = fallback_present;
                    min_image_count = n3;
                }
            } else {
                let fallback_present = preferred_present_mode;
                let (s3, i3, n3) = recreate_borderless(fallback_present, swapchain)?;
                swapchain = s3;
                images = i3;
                present_mode = fallback_present;
                min_image_count = n3;
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (instance, device, fse_requested, fse_hwnd);
    }
    Ok(CreatedSwapchain {
        swapchain,
        images,
        present_mode,
        min_image_count,
        fse_active,
    })
}

fn desired_swapchain_images(
    caps: &vk::SurfaceCapabilitiesKHR,
    present_mode: vk::PresentModeKHR,
    triple: bool,
) -> u32 {
    let mut base = if matches!(
        present_mode,
        vk::PresentModeKHR::MAILBOX | vk::PresentModeKHR::IMMEDIATE
    ) {
        3
    } else {
        2
    };
    if caps.max_image_count == 1 {
        base = 1;
    }
    if caps.min_image_count > base {
        base = caps.min_image_count;
    }
    let mut n = base + u32::from(triple);
    if caps.max_image_count != 0 && n > caps.max_image_count {
        n = caps.max_image_count;
    }
    n
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

struct Texture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    descriptor: vk::DescriptorSet,
    width: u32,
    height: u32,
    /// True after THRASH_tfree destroyed the Vulkan image; the slot remains
    /// so TextureId indices stay stable.
    dead: bool,
}

struct Buffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
    mapped: *mut u8,
}

// Safety: the mapped pointer is owned by the allocation; Renderer is not Sync.
unsafe impl Send for Buffer {}

impl Buffer {
    fn new(
        instance: &ash::Instance,
        device: &ash::Device,
        physical: vk::PhysicalDevice,
        size: u64,
        usage: vk::BufferUsageFlags,
        memory_properties: &vk::PhysicalDeviceMemoryProperties,
    ) -> Result<Self> {
        let info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let buffer = unsafe { device.create_buffer(&info, None) }?;
        let req = unsafe { device.get_buffer_memory_requirements(buffer) };
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            memory_properties,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        unsafe { device.bind_buffer_memory(buffer, memory, 0) }?;
        let mapped =
            unsafe { device.map_memory(memory, 0, size, vk::MemoryMapFlags::empty()) }? as *mut u8;
        Ok(Self {
            buffer,
            memory,
            size,
            mapped,
        })
    }

    fn destroy(&self, device: &ash::Device) {
        unsafe {
            device.unmap_memory(self.memory);
            device.destroy_buffer(self.buffer, None);
            device.free_memory(self.memory, None);
        }
    }
}

fn allocate_memory(
    instance: &ash::Instance,
    device: &ash::Device,
    _physical: vk::PhysicalDevice,
    req: &vk::MemoryRequirements,
    props: &vk::PhysicalDeviceMemoryProperties,
    wanted: vk::MemoryPropertyFlags,
) -> Result<vk::DeviceMemory> {
    let _ = instance;
    let idx = (0..props.memory_type_count)
        .find(|&i| {
            req.memory_type_bits & (1 << i) != 0
                && props.memory_types[i as usize]
                    .property_flags
                    .contains(wanted)
        })
        // Retail 0x1002ACA0 returns 0 when no memory type matches
        // memoryTypeBits/wanted flags; callers still pass that 0 to
        // vkAllocateMemory.  Keep the same behavior (and log it) rather than
        // aborting resource creation early.
        .unwrap_or_else(|| {
            log::warn!(
                "no Vulkan memory type matches bits={:#x} wanted={:#x}; using index 0 (retail fallback)",
                req.memory_type_bits,
                wanted.as_raw()
            );
            0
        });
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(req.size)
        .memory_type_index(idx);
    Ok(unsafe { device.allocate_memory(&info, None) }?)
}

const UPLOAD_SLOT_COUNT: usize = 8;
const UPLOAD_SLOT_SIZE: u64 = 2048 * 1024;

struct UploadSlot {
    cb: vk::CommandBuffer,
    fence: vk::Fence,
    in_flight: bool,
}

/// One queued texture upload; recorded at the start of the next frame.
/// Record barrier + buffer->image copy + generated mip chain + transition to
/// SHADER_READ_ONLY for one upload job (8-slot upload ring).
unsafe fn record_upload_commands(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    src_buffer: vk::Buffer,
    offset: u64,
    width: u32,
    height: u32,
    image: vk::Image,
    first_use: bool,
) -> Result<()> {
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1);
    let old_layout = if first_use {
        vk::ImageLayout::UNDEFINED
    } else {
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
    };
    let src_access = if first_use {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_WRITE
    };
    let src_stage = if first_use {
        vk::PipelineStageFlags::TOP_OF_PIPE
    } else {
        vk::PipelineStageFlags::FRAGMENT_SHADER | vk::PipelineStageFlags::TRANSFER
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(old_layout)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        src_stage,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
    let region = vk::BufferImageCopy::default()
        .buffer_offset(offset)
        .buffer_row_length(0)
        .buffer_image_height(0)
        .image_subresource(
            vk::ImageSubresourceLayers::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .mip_level(0)
                .base_array_layer(0)
                .layer_count(1),
        )
        .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
        .image_extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        });
    device.cmd_copy_buffer_to_image(
        cb,
        src_buffer,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        &[region],
    );
    // mip0 must move to TRANSFER_SRC before the blit chain can sample it and
    // before the final all-levels barrier declares oldLayout=TRANSFER_SRC.
    // (The previous refactor dropped this transition, leaving mip0 in
    // TRANSFER_DST and every mip-chain upload violating the image layout.)
    transition_range(
        device,
        cb,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        0,
        1,
    );
    let levels = retail_mip_levels(width, height);
    let mut mip = 1u32;
    while mip < levels {
        // On reuse (update_texture / cache) the upper mips are already in
        // SHADER_READ_ONLY from the previous upload; only the first upload sees
        // UNDEFINED storage. Using UNDEFINED unconditionally discards their
        // contents and produces an invalid oldLayout transition.
        let mip_src_layout = if first_use {
            vk::ImageLayout::UNDEFINED
        } else {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        };
        let mip_src_stage = if first_use {
            vk::PipelineStageFlags::TOP_OF_PIPE
        } else {
            vk::PipelineStageFlags::FRAGMENT_SHADER | vk::PipelineStageFlags::TRANSFER
        };
        let mip_src_access = if first_use {
            vk::AccessFlags::empty()
        } else {
            vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_WRITE
        };
        let mip_barrier = vk::ImageMemoryBarrier::default()
            .old_layout(mip_src_layout)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(mip)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .src_access_mask(mip_src_access)
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
        device.cmd_pipeline_barrier(
            cb,
            mip_src_stage,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[mip_barrier],
        );
        let sw = (width >> (mip - 1)).max(1) as i32;
        let sh = (height >> (mip - 1)).max(1) as i32;
        let dw = (width >> mip).max(1) as i32;
        let dh = (height >> mip).max(1) as i32;
        let blit = vk::ImageBlit::default()
            .src_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(mip - 1)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .src_offsets([
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: sw, y: sh, z: 1 },
            ])
            .dst_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(mip)
                    .base_array_layer(0)
                    .layer_count(1),
            )
            .dst_offsets([
                vk::Offset3D { x: 0, y: 0, z: 0 },
                vk::Offset3D { x: dw, y: dh, z: 1 },
            ]);
        device.cmd_blit_image(
            cb,
            image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[blit],
            vk::Filter::LINEAR,
        );
        transition_range(
            device,
            cb,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            mip,
            1,
        );
        mip += 1;
    }
    let all_levels = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(0)
        .level_count(levels)
        .base_array_layer(0)
        .layer_count(1);
    let to_shader = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(all_levels)
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_shader],
    );
    Ok(())
}

pub struct Renderer {
    _entry: ash::Entry,
    pub instance: ash::Instance,
    pub surface: vk::SurfaceKHR,
    surface_fn: ash::khr::surface::Instance,
    pub physical: vk::PhysicalDevice,
    pub device: ash::Device,
    pub queue: vk::Queue,
    pub queue_family: u32,
    swapchain_fn: ash::khr::swapchain::Device,
    pub swapchain: vk::SwapchainKHR,
    #[cfg(windows)]
    hwnd: isize,
    fse_supported: bool,
    fse_active: bool,
    swapchain_images: Vec<vk::Image>,
    swapchain_views: Vec<vk::ImageView>,
    pub format: vk::Format,
    present_mode: vk::PresentModeKHR,
    pub extent: vk::Extent2D,
    render_pass: vk::RenderPass,
    pipeline_layout: vk::PipelineLayout,
    pipelines: std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>,
    view_key: crate::thrash::ViewStateKey,
    depth_image: vk::Image,
    depth_memory: vk::DeviceMemory,
    depth_view: vk::ImageView,
    sample_count: vk::SampleCountFlags,
    msaa_color_image: vk::Image,
    msaa_color_memory: vk::DeviceMemory,
    msaa_color_view: vk::ImageView,
    framebuffers: Vec<vk::Framebuffer>,
    command_pool: vk::CommandPool,
    command_buffers: Vec<vk::CommandBuffer>,
    image_available: Vec<vk::Semaphore>,
    render_finished: Vec<vk::Semaphore>,
    in_flight: Vec<vk::Fence>,
    frame: usize,
    pub frame_index: u64,
    /// One vertex/index buffer per frame in flight: the GPU may still be
    /// reading the previous frame's buffer, so sharing a single buffer would
    /// overwrite in-use vertices and show up as stray triangles.
    vertex_buffers: Vec<Buffer>,
    index_buffers: Vec<Buffer>,
    vertex_cursor: u64,
    index_cursor: u64,
    /// Expanded buffers from an overflow frame; kept alive until the next
    /// frame fence wait (retail 0x1002CD50 "Vertex storage expanded...").
    retired_vertex_buffers: Vec<Buffer>,
    retired_index_buffers: Vec<Buffer>,
    vertex_bind_dirty: bool,
    index_bind_dirty: bool,
    uploaded_images: std::collections::HashSet<vk::Image>,
    /// Images whose upload has been recorded and are in SHADER_READ_ONLY.
    ready_images: std::collections::HashSet<vk::Image>,
    upload_buffer: Buffer,
    /// Retail 0x1002C830/0x10033AC0 8-slot upload ring (2 MiB each): each
    /// slot has its own command buffer + fence and is reused only after its
    /// fence signals.
    upload_slots: Vec<UploadSlot>,
    next_upload_slot: usize,
    descriptor_pool: vk::DescriptorPool,
    descriptor_layout: vk::DescriptorSetLayout,
    uniform_buffer: Buffer,
    uniform_cursor: u64,
    uniform_stride: u64,
    default_sampler: vk::Sampler,
    point_sampler: vk::Sampler,
    repeat_sampler: vk::Sampler,
    point_repeat_sampler: vk::Sampler,
    /// Lazily created descriptor sets that bind `point_sampler`.
    point_descriptors: std::collections::HashMap<u32, vk::DescriptorSet>,
    /// Lazily created descriptor sets that bind the repeat samplers; key is
    /// (texture id, point_filter).
    repeat_descriptors: std::collections::HashMap<(u32, bool), vk::DescriptorSet>,
    use_point: bool,
    use_repeat: bool,
    textures: Vec<Texture>,
    /// Recently freed textures kept for same-dimension reuse (retail 0x100338D0/
    /// 0x10033AC0). Resources are retained (GPU idle) and re-uploaded on reuse.
    texture_cache: Vec<Texture>,
    white_texture: TextureId,
    pub clear_color: [f32; 4],
    pub draw_calls: u32,
    pub triangles: u32,
    recreate: bool,
    acquire_suboptimal: bool,
    device_lost: bool,
    current_pipeline: Option<bool>,
    min_image_count: u32,
    current_image: usize,
    capture_path: Option<PathBuf>,
    readback: bool,
    last_frame: Vec<u8>,
    last_frame_size: (u32, u32),
    scissor: Option<vk::Rect2D>,
    /// Race HUD "vertex-fit" area (retail xmmword_11095AFC): when set, the
    /// overlay layer-2 (HUD) viewport/scissor is this centred 4:3 rect instead
    /// of the full logical screen (retail 0x1002A930 -> 0x10029E80 ->
    /// 0x10029DA0).  Without it the 4:3 HUD is stretched across 16:9.
    hud_fit_rect: Option<vk::Rect2D>,
    /// Diagnostics: draw ranges issued into overlay layers 1/2 and into the
    /// layer-2 HUD-fit viewport.
    overlay_draw_counts: [u32; 2],
    hud_fit_draws: u32,
    logical: vk::Rect2D,
    viewport_dirty: bool,
    /// Whether `begin_frame` clears the colour/depth attachments.
    clear_enabled: bool,
    /// Snapshot of a frame the game wants kept on screen (the load-slide card).
    freeze_tex: Option<TextureId>,
    freeze_request: bool,
    freeze_auto: bool,
    freeze_best: u32,
    freeze_attempts: u32,
    freeze_ready: bool,
    /// Persistent copy of the last presented frame (retail 0x1002AE80 /
    /// 0x1002B490), used by readrect/screenshot without stalling every frame.
    frame_copy_image: Option<vk::Image>,
    frame_copy_memory: Option<vk::DeviceMemory>,
    frame_copy_extent: vk::Extent2D,
    frame_copy_layout: vk::ImageLayout,
    frame_copy_format: vk::Format,
    swapchain_transfer_src: bool,
    /// Target/deadline baseline for FPSLimit/mode1 pacing (retail
    /// qword_110A5150/qword_110CF758): the next deadline is base+period while
    /// now is within 5 periods, otherwise pacing resynchronizes to now.
    pace_base: Option<std::time::Instant>,
    pub window_size: (u32, u32),
    // Keep the surface creation extension list alive for the instance.
    _extensions: Vec<CString>,
    /// NDC depth bias applied to subsequent draws (THRASH state 24).
    depth_bias: f32,
    gamma: f32,
    alpha_func: u32,
    alpha_reference: f32,
    fog_mode: u32,
    fog_density: f32,
    fog_near: f32,
    fog_far: f32,
    fog_depth_near: f32,
    fog_depth_far: f32,
    fog_color: [f32; 3],
    /// Retail shader flag bits (perspective UV, alpha test, black key, ...).
    flags: u32,
    // ---- Split race overlay/HUD infrastructure (retail 0x1002E5E0) ----
    overlay_layer_clear_pass: vk::RenderPass,
    overlay_layer_load_pass: vk::RenderPass,
    overlay_composite_pass: vk::RenderPass,
    overlay_descriptor_layout: vk::DescriptorSetLayout,
    overlay_descriptor_pool: vk::DescriptorPool,
    overlay_sampler: vk::Sampler,
    overlay_composite_layout: vk::PipelineLayout,
    overlay_composite_pipeline: vk::Pipeline,
    overlay_pipelines: std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>,
    overlay_layers: Vec<OverlayLayer>,
    overlay_composite_framebuffers: Vec<vk::Framebuffer>,
    overlay_state: OverlayFrameState,
    render_pass_phase: RenderPassPhase,
}

#[derive(Clone, Copy)]
enum SurfaceSource<'a> {
    #[cfg(feature = "sdl")]
    Sdl(&'a sdl3::video::Window),
    #[cfg(windows)]
    Win32(isize),
    #[cfg(not(feature = "sdl"))]
    _Marker(std::marker::PhantomData<&'a ()>),
}

static PRESENT_MAILBOX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// [Display] WindowMode=4 asks for VK_EXT_full_screen_exclusive.
static FULLSCREEN_EXCLUSIVE_REQUESTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_fullscreen_exclusive_requested(enabled: bool) {
    FULLSCREEN_EXCLUSIVE_REQUESTED.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Present-mode preference set by the host.  The retail driver overwrites its
/// Mailbox flag with `UncappedFPS` at the end of hook setup, so the 32-bit
/// driver passes `Performance/Misc UncappedFPS` here: true selects
/// MAILBOX -> IMMEDIATE -> FIFO, false selects FIFO.
pub fn set_present_mode_mailbox(enabled: bool) {
    PRESENT_MAILBOX.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

fn present_mode_preference() -> bool {
    PRESENT_MAILBOX.load(std::sync::atomic::Ordering::Relaxed)
}

static FRAME_LIMIT_FPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `[Misc] FPSLimit` from vulkan.ini (retail logs "Frame rate: uncapped" when
/// `UncappedFPS` is on, in which case the limit is ignored).
pub fn set_frame_limit_fps(fps: u32) {
    FRAME_LIMIT_FPS.store(fps, std::sync::atomic::Ordering::Relaxed);
}

fn frame_limit_fps() -> u32 {
    FRAME_LIMIT_FPS.load(std::sync::atomic::Ordering::Relaxed)
}

static TRIPLE_BUFFER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `[Misc] TripleBuffer` from vulkan.ini; retail logs its config as
/// "TRIPLE_BUFFER enabled=%u minImages=2 requestedImages=3".
pub fn set_triple_buffer(enabled: bool) {
    TRIPLE_BUFFER.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

fn triple_buffer_enabled() -> bool {
    TRIPLE_BUFFER.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn triple_buffer_active() -> bool {
    triple_buffer_enabled()
}

/// Retail 0x1002CF10: `[Display] AntiAliasing` 0/1/2/>=3 maps to
/// 1x/2x/4x/8x; missing key defaults to 4x in the caller.
fn retail_msaa_samples(value: i32) -> u32 {
    if value >= 3 {
        8
    } else if value == 2 {
        4
    } else if value == 1 {
        2
    } else {
        1
    }
}

/// Retail 0x100238B0: `[Display] AnisotropicFiltering` 0/1/2/3/>=4 maps to
/// 1x/2x/4x/8x/16x; missing key defaults to 4 (16x) in the caller.
fn retail_anisotropy_level(value: i32) -> u32 {
    if value >= 4 {
        4
    } else if value >= 0 {
        value as u32
    } else {
        0
    }
}

pub fn set_msaa_config(value: i32) {
    MSAA_LEVEL.store(value, std::sync::atomic::Ordering::Relaxed);
    MSAA_REQUEST.store(
        retail_msaa_samples(value),
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// Current raw MSAA config (0..3 -> 1/2/4/8x), for `memory_journal` restore.
pub fn current_msaa_config() -> i32 {
    MSAA_LEVEL.load(std::sync::atomic::Ordering::Relaxed)
}

/// Current raw anisotropy config, for `memory_journal` restore.
pub fn current_anisotropy_config() -> i32 {
    ANISOTROPY_RAW_LEVEL.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_anisotropy_config(value: i32) {
    ANISOTROPY_RAW_LEVEL.store(value, std::sync::atomic::Ordering::Relaxed);
    ANISOTROPY_LEVEL.store(
        retail_anisotropy_level(value),
        std::sync::atomic::Ordering::Relaxed,
    );
}

fn draw_count_env() -> bool {
    static B: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *B.get_or_init(|| std::env::var("NFS4_DRAW_COUNT").is_ok())
}

impl Renderer {
    #[cfg(feature = "sdl")]
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        unsafe { Self::new_inner(SurfaceSource::Sdl(window), width, height) }
    }

    #[cfg(windows)]
    pub fn new_win32(hwnd: isize, width: u32, height: u32) -> Result<Self> {
        unsafe { Self::new_inner(SurfaceSource::Win32(hwnd), width, height) }
    }

    unsafe fn new_inner(source: SurfaceSource<'_>, width: u32, height: u32) -> Result<Self> {
        let entry = load_vulkan_entry()?;

        let mut extension_names: Vec<CString> = match source {
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(window) => window
                .vulkan_instance_extensions()
                .context("SDL_Vulkan_GetInstanceExtensions")?
                .iter()
                .map(|s| CString::new(s.as_str()).unwrap())
                .collect(),
            #[cfg(windows)]
            SurfaceSource::Win32(_) => vec![
                CString::new("VK_KHR_surface").unwrap(),
                CString::new("VK_KHR_win32_surface").unwrap(),
            ],
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => unreachable!(),
        };

        #[cfg(windows)]
        let win32_hwnd = match source {
            SurfaceSource::Win32(h) => h,
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(_) => 0,
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => 0,
        };
        let mut fse_instance = false;
        #[cfg(windows)]
        if win32_hwnd != 0
            && FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed)
        {
            let available = entry
                .enumerate_instance_extension_properties(None)
                .unwrap_or_default();
            let has = |name: &str| {
                available.iter().any(|e| {
                    e.extension_name_as_c_str()
                        .map(|n| n.to_string_lossy() == name)
                        .unwrap_or(false)
                })
            };
            if has("VK_KHR_get_surface_capabilities2") && has("VK_EXT_full_screen_exclusive") {
                extension_names.push(CString::new("VK_KHR_get_surface_capabilities2").unwrap());
                extension_names.push(CString::new("VK_EXT_full_screen_exclusive").unwrap());
                fse_instance = true;
            }
        }
        #[allow(unused_mut)]
        let mut instance_flags = vk::InstanceCreateFlags::empty();
        // Portability enumeration is a MoltenVK / Intel-Mac concept. KosmicKrisp
        // is conformant and must not be forced through it, so enable it only if
        // the loader advertises it.
        #[cfg(target_os = "macos")]
        {
            let available = entry
                .enumerate_instance_extension_properties(None)
                .unwrap_or_default();
            let has_portability = available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n.to_string_lossy() == "VK_KHR_portability_enumeration")
                    .unwrap_or(false)
            });
            if has_portability {
                extension_names.push(CString::new("VK_KHR_portability_enumeration").unwrap());
                instance_flags |= vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
            }
        }

        let app_name = CString::new("NFS4 Rust").unwrap();
        let engine_name = CString::new("nfs4-thrash").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(app_name.as_c_str())
            .engine_name(engine_name.as_c_str())
            .api_version(vk::make_api_version(0, 1, 3, 0));

        let ext_ptrs: Vec<*const c_char> = extension_names.iter().map(|s| s.as_ptr()).collect();
        let instance_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&ext_ptrs)
            .flags(instance_flags);
        let instance = entry
            .create_instance(&instance_info, None)
            .context("vkCreateInstance")?;

        let surface = match source {
            #[cfg(feature = "sdl")]
            SurfaceSource::Sdl(window) => window
                .vulkan_create_surface(instance.handle())
                .map_err(|e| anyhow!("SDL_Vulkan_CreateSurface: {e}"))?,
            #[cfg(windows)]
            SurfaceSource::Win32(hwnd) => {
                let win32_fn = ash::khr::win32_surface::Instance::new(&entry, &instance);
                let hinstance = GetModuleHandleW(std::ptr::null());
                let info = vk::Win32SurfaceCreateInfoKHR::default()
                    .hinstance(hinstance)
                    .hwnd(hwnd);
                win32_fn
                    .create_win32_surface(&info, None)
                    .context("vkCreateWin32SurfaceKHR")?
            }
            #[cfg(not(feature = "sdl"))]
            SurfaceSource::_Marker(_) => unreachable!(),
        };
        let surface_fn = ash::khr::surface::Instance::new(&entry, &instance);

        // ---------------------------------------------------- physical device
        let physicals = instance
            .enumerate_physical_devices()
            .context("enumerate physical devices")?;
        if physicals.is_empty() {
            return Err(anyhow!(
                "no Vulkan physical devices found (install a Vulkan driver; on macOS use KosmicKrisp or MoltenVK)"
            ));
        }
        let mut chosen = None;
        for pd in physicals {
            let props = instance.get_physical_device_properties(pd);
            let families = instance.get_physical_device_queue_family_properties(pd);
            for (i, fam) in families.iter().enumerate() {
                let present = surface_fn
                    .get_physical_device_surface_support(pd, i as u32, surface)
                    .unwrap_or(false);
                if fam.queue_flags.contains(vk::QueueFlags::GRAPHICS) && present {
                    log::info!(
                        "Vulkan device: {} (type {} api {})",
                        props
                            .device_name_as_c_str()
                            .unwrap_or_default()
                            .to_string_lossy(),
                        props.device_type.as_raw(),
                        props.api_version
                    );
                    chosen = Some((pd, i as u32));
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }
        let (physical, queue_family) =
            chosen.ok_or_else(|| anyhow!("no Vulkan device with graphics + present queue"))?;

        let priorities = [1.0f32];
        let queue_info = vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family)
            .queue_priorities(&priorities);

        let mut device_exts: Vec<&CStr> = vec![ash::khr::swapchain::NAME];
        // MoltenVK / KosmicKrisp expose a portability subset that must be
        // enabled when present.
        let available = instance
            .enumerate_device_extension_properties(physical)
            .unwrap_or_default();
        let has_portability = available.iter().any(|e| {
            e.extension_name_as_c_str()
                .map(|n| n == ash::khr::portability_subset::NAME)
                .unwrap_or(false)
        });
        if has_portability {
            device_exts.push(ash::khr::portability_subset::NAME);
        }
        let mut fse_supported = false;
        #[cfg(windows)]
        if fse_instance {
            let has_fse_device = available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n == c"VK_EXT_full_screen_exclusive")
                    .unwrap_or(false)
            });
            if has_fse_device {
                device_exts.push(c"VK_EXT_full_screen_exclusive");
                fse_supported = true;
            }
        }

        // Retail 0x100238B0 probes present-id/wait and display-timing
        // capabilities and logs the result even when the final configuration
        // forces both request flags off (0x1001B4A0 lines 562-563).
        let has_ext = |name: &str| {
            available.iter().any(|e| {
                e.extension_name_as_c_str()
                    .map(|n| n.to_string_lossy() == name)
                    .unwrap_or(false)
            })
        };
        let has_google_timing = has_ext("VK_GOOGLE_display_timing");
        let has_present_id = has_ext("VK_KHR_present_id");
        let has_present_wait = has_ext("VK_KHR_present_wait");
        let mut present_id_feature = false;
        let mut present_wait_feature = false;
        if has_present_id && has_present_wait {
            let mut pid = vk::PhysicalDevicePresentIdFeaturesKHR::default();
            let mut pwait = vk::PhysicalDevicePresentWaitFeaturesKHR::default();
            let mut feat2 = vk::PhysicalDeviceFeatures2::default();
            feat2.p_next = &mut pwait as *mut _ as *mut core::ffi::c_void;
            pwait.p_next = &mut pid as *mut _ as *mut core::ffi::c_void;
            instance.get_physical_device_features2(physical, &mut feat2);
            present_id_feature = pid.present_id == vk::TRUE;
            present_wait_feature = pwait.present_wait == vk::TRUE;
        }
        log::info!(
            "[PRESENT_TIMING] requested=0 google={} presentWaitRequested=0 present_id={}/{} present_wait={}/{}",
            has_google_timing as u8,
            has_present_id as u8,
            present_id_feature as u8,
            has_present_wait as u8,
            present_wait_feature as u8
        );

        let queue_infos = [queue_info];
        let device_ext_ptrs: Vec<*const c_char> = device_exts.iter().map(|c| c.as_ptr()).collect();
        let supported = unsafe { instance.get_physical_device_features(physical) };
        let aniso = supported.sampler_anisotropy == vk::TRUE;
        let features = vk::PhysicalDeviceFeatures::default().sampler_anisotropy(aniso);
        if aniso {
            ANISOTROPY_ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
            log::info!("sampler anisotropy enabled");
        }
        let device_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_infos)
            .enabled_extension_names(&device_ext_ptrs)
            .enabled_features(&features);
        let device = instance
            .create_device(physical, &device_info, None)
            .context("vkCreateDevice")?;
        let queue = device.get_device_queue(queue_family, 0);

        let surface_caps = surface_fn
            .get_physical_device_surface_capabilities(physical, surface)
            .context("surface capabilities")?;
        let formats = surface_fn
            .get_physical_device_surface_formats(physical, surface)
            .context("surface formats")?;
        let present_modes = surface_fn
            .get_physical_device_surface_present_modes(physical, surface)
            .context("present modes")?;

        let format = formats
            .iter()
            .find(|f| {
                f.format == vk::Format::B8G8R8A8_UNORM
                    && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            })
            .or_else(|| {
                formats.iter().find(|f| {
                    f.format == vk::Format::R8G8B8A8_UNORM
                        && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
                })
            })
            .or_else(|| formats.first())
            .copied()
            .ok_or_else(|| anyhow!("surface exposes no formats"))?;

        // Retail 0x100249E0: FIFO by default; when the game is uncapped
        // (Performance/Misc UncappedFPS), prefer MAILBOX then IMMEDIATE then
        // FIFO.  The host sets the preference before the swapchain exists.
        let present_mode = choose_present_mode(&present_modes, present_mode_preference());
        log::info!(
            "[WINDOW] Presentation mode: {}.",
            match present_mode {
                vk::PresentModeKHR::MAILBOX => "MAILBOX",
                vk::PresentModeKHR::IMMEDIATE => "IMMEDIATE",
                _ => "FIFO",
            }
        );

        let extent = choose_extent(&surface_caps, width, height);
        let min_image_count =
            desired_swapchain_images(&surface_caps, present_mode, triple_buffer_enabled());
        log::info!(
            "TRIPLE_BUFFER enabled={} minImages={} requestedImages={} presentMode={}",
            triple_buffer_enabled() as u8,
            surface_caps.min_image_count,
            min_image_count,
            present_mode.as_raw()
        );

        let swapchain_fn = ash::khr::swapchain::Device::new(&instance, &device);
        let fse_requested_cfg =
            FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed);
        log::info!(
            "[WINDOW] exclusive requested={} instanceReady={} supported={}.",
            fse_requested_cfg as u8,
            fse_instance as u8,
            fse_supported as u8
        );
        let mut fse_requested = fse_requested_cfg && fse_supported;
        #[cfg(windows)]
        if fse_requested && win32_hwnd != 0 {
            let hmonitor = MonitorFromWindow(win32_hwnd, 2);
            if hmonitor == 0 {
                log::info!(
                    "[WINDOW] exclusive surface query unavailable; using borderless fullscreen."
                );
                fse_requested = false;
            } else {
                let caps2_fn =
                    ash::khr::get_surface_capabilities2::Instance::new(&entry, &instance);
                let win32_info =
                    vk::SurfaceFullScreenExclusiveWin32InfoEXT::default().hmonitor(hmonitor);
                let mut surface_info =
                    vk::PhysicalDeviceSurfaceInfo2KHR::default().surface(surface);
                surface_info.p_next = &win32_info as *const _ as *const std::ffi::c_void;
                let mut fse_caps = vk::SurfaceCapabilitiesFullScreenExclusiveEXT::default();
                let mut caps2 = vk::SurfaceCapabilities2KHR::default();
                caps2.p_next = &mut fse_caps as *mut _ as *mut std::ffi::c_void;
                match caps2_fn.get_physical_device_surface_capabilities2(
                    physical,
                    &surface_info,
                    &mut caps2,
                ) {
                    Ok(()) => {
                        let supported = fse_caps.full_screen_exclusive_supported == vk::TRUE;
                        log::info!(
                            "[WINDOW] exclusive surface query result=0 supported={}.",
                            supported as u8
                        );
                        if !supported {
                            fse_requested = false;
                        }
                    }
                    Err(e) => {
                        fse_requested = false;
                        log::warn!(
                            "[WINDOW] exclusive surface query result={} supported=0.",
                            e.as_raw()
                        );
                    }
                }
            }
        }
        fse_supported = fse_requested;
        #[cfg(windows)]
        let fse_hwnd = if fse_requested { win32_hwnd } else { 0 };
        #[cfg(not(windows))]
        let fse_hwnd = 0isize;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        let created = create_swapchain_with_fse_retry(
            &instance,
            &device,
            &swapchain_fn,
            &surface_caps,
            surface,
            format.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
            fse_requested,
            fse_hwnd,
        )?;
        let swapchain = created.swapchain;
        let swapchain_images = created.images;
        let present_mode = created.present_mode;
        let min_image_count = created.min_image_count;
        let fse_active = created.fse_active;
        let swapchain_views = create_image_views(&device, &swapchain_images, format.format)?;

        let depth_format = pick_depth_format(&instance, physical);
        // The depth attachment must use the SAME sample count as the render pass
        // and the MSAA colour target; using a fixed constant here is what made
        // 8x MSAA crash on the NVIDIA driver.
        let sample_count = pick_sample_count(&instance, physical);
        let msaa_props = instance.get_physical_device_properties(physical);
        let msaa_supported = msaa_props.limits.framebuffer_color_sample_counts
            & msaa_props.limits.framebuffer_depth_sample_counts;
        log::info!(
            "[QUALITY] MSAA={}x level={} requested={}x supported=0x{:X}.",
            sample_count.as_raw(),
            MSAA_LEVEL.load(std::sync::atomic::Ordering::Relaxed),
            MSAA_REQUEST.load(std::sync::atomic::Ordering::Relaxed),
            msaa_supported.as_raw()
        );
        let (depth_image, depth_memory, depth_view) = create_depth(
            &instance,
            &device,
            physical,
            extent,
            depth_format,
            sample_count,
        )?;

        let (msaa_image, msaa_memory, msaa_view) = create_color_target(
            &instance,
            &device,
            physical,
            extent,
            format.format,
            sample_count,
        )?;
        let render_pass = create_render_pass(&device, format.format, depth_format, sample_count)?;
        let framebuffers = create_framebuffers(
            &device,
            &render_pass,
            &swapchain_views,
            msaa_view,
            depth_view,
            extent,
        )?;

        // -------------------------------------------------------- descriptors
        let bindings = [
            vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT),
        ];
        let dsl_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        let descriptor_layout = device.create_descriptor_set_layout(&dsl_info, None)?;

        let pool_sizes = [
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLER)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
            vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .descriptor_count(MAX_DRAWS_PER_FRAME),
        ];
        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&pool_sizes)
            .max_sets(MAX_DRAWS_PER_FRAME)
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET);
        let descriptor_pool = device.create_descriptor_pool(&pool_info, None)?;

        let set_layouts = [descriptor_layout];
        let layout_info = vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts);
        let pipeline_layout = device.create_pipeline_layout(&layout_info, None)?;

        let vert_spv = read_spv(include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv")))?;
        let pipelines = create_pipelines(
            &device,
            render_pass,
            pipeline_layout,
            &vert_spv,
            sample_count,
        )?;

        // ------------------------------------------------------------- buffers
        let mem_props = instance.get_physical_device_memory_properties(physical);
        let mut vertex_buffers = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        let mut index_buffers = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            vertex_buffers.push(Buffer::new(
                &instance,
                &device,
                physical,
                VERTEX_BUFFER_SIZE,
                vk::BufferUsageFlags::VERTEX_BUFFER,
                &mem_props,
            )?);
            index_buffers.push(Buffer::new(
                &instance,
                &device,
                physical,
                INDEX_BUFFER_SIZE,
                vk::BufferUsageFlags::INDEX_BUFFER,
                &mem_props,
            )?);
        }
        let upload_buffer = Buffer::new(
            &instance,
            &device,
            physical,
            // Retail: "Texture upload ring ready (8 slots x 2048 KiB)".
            8 * 2048 * 1024,
            vk::BufferUsageFlags::TRANSFER_SRC,
            &mem_props,
        )?;
        let limits = instance.get_physical_device_properties(physical).limits;
        let uniform_stride = (limits.min_uniform_buffer_offset_alignment as u64).max(256);
        let uniform_buffer = Buffer::new(
            &instance,
            &device,
            physical,
            uniform_stride * MAX_DRAWS_PER_FRAME as u64,
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            &mem_props,
        )?;

        let command_pool = create_command_pool(&device, queue_family)?;
        let command_buffers = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(command_pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(MAX_FRAMES_IN_FLIGHT as u32),
        )?;
        let upload_slot_cbs = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(command_pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(UPLOAD_SLOT_COUNT as u32),
        )?;
        let slot_fence_info = vk::FenceCreateInfo::default();
        let mut upload_slots = Vec::with_capacity(UPLOAD_SLOT_COUNT);
        for cb in upload_slot_cbs {
            let fence = device.create_fence(&slot_fence_info, None)?;
            upload_slots.push(UploadSlot {
                cb,
                fence,
                in_flight: false,
            });
        }

        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let mut image_available = Vec::new();
        let mut in_flight = Vec::new();
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            image_available.push(
                device
                    .create_semaphore(&semaphore_info, None)
                    .map_err(|e| {
                        log::error!("[VULKAN] failed to create acquire semaphore.");
                        e
                    })?,
            );
            in_flight.push(device.create_fence(&fence_info, None)?);
        }
        // Retail 0x1002E470 allocates one present semaphore per swapchain
        // image (present=3 for a 3-image chain); index render_finished by the
        // acquired image instead of the frame-in-flight slot.
        let mut render_finished = Vec::new();
        let present_semaphores = swapchain_images.len().max(1);
        for i in 0..present_semaphores {
            render_finished.push(
                device
                    .create_semaphore(&semaphore_info, None)
                    .map_err(|e| {
                        log::error!(
                            "[VULKAN] failed to create present semaphore {}/{}.",
                            i + 1,
                            present_semaphores
                        );
                        e
                    })?,
            );
        }
        log::info!(
            "[VULKAN] presentation semaphores: acquire=1 present={}.",
            render_finished.len()
        );

        let anisotropy_level = ANISOTROPY_LEVEL.load(std::sync::atomic::Ordering::Relaxed);
        let requested_anisotropy: f32 = match anisotropy_level {
            0 => 1.0,
            1 => 2.0,
            2 => 4.0,
            3 => 8.0,
            _ => 16.0,
        };
        let max_anisotropy = if ANISOTROPY_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            requested_anisotropy
                .min(limits.max_sampler_anisotropy)
                .max(1.0)
        } else {
            1.0
        };
        let anisotropy = max_anisotropy > 1.0;
        log::info!(
            "[QUALITY] anisotropic filtering={} level={} requested={:.1}x max={:.1}x (device limit {:.1}x).",
            anisotropy as u8,
            ANISOTROPY_RAW_LEVEL.load(std::sync::atomic::Ordering::Relaxed),
            requested_anisotropy,
            max_anisotropy,
            limits.max_sampler_anisotropy
        );
        let sampler_info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            // D3D state 13 is almost always CLAMP in NFS4 (the game sends 0
            // for menus/HUD); wrapping here makes atlas/cursor quads tile.
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .anisotropy_enable(anisotropy)
            .max_anisotropy(max_anisotropy)
            .mip_lod_bias(
                std::env::var("NFS4_MIP_BIAS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0),
            )
            .min_lod(0.0)
            .max_lod(16.0);
        let default_sampler = device.create_sampler(&sampler_info, None)?;
        // Nearest-neighbour sampler for HUD art: the retail HUD sprites are tiny
        // (e.g. 61x38) and are upscaled with point sampling, giving the blocky
        // look the reference screenshots show.
        let point_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::NEAREST)
                .min_filter(vk::Filter::NEAREST)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .max_lod(0.0),
            None,
        )?;
        let repeat_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .anisotropy_enable(anisotropy)
                .max_anisotropy(max_anisotropy)
                .mip_lod_bias(
                    std::env::var("NFS4_MIP_BIAS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0),
                )
                .min_lod(0.0)
                .max_lod(16.0),
            None,
        )?;
        let point_repeat_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::NEAREST)
                .min_filter(vk::Filter::NEAREST)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .max_lod(0.0),
            None,
        )?;

        let swapchain_transfer_src = surface_caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::TRANSFER_SRC);
        let (frame_copy_image, frame_copy_memory) = if swapchain_transfer_src {
            match create_frame_copy(&instance, &device, physical, extent, format.format) {
                Ok((image, memory)) => (Some(image), Some(memory)),
                Err(e) => {
                    log::warn!("persistent frame copy image unavailable: {e:#}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };

        let mut renderer = Self {
            depth_bias: 0.0,
            gamma: 1.0,
            alpha_func: 0,
            alpha_reference: 0.0,
            fog_mode: 0,
            fog_density: 0.0,
            fog_near: 0.0,
            fog_far: 1.0,
            fog_depth_near: 0.0,
            fog_depth_far: 1.0,
            fog_color: [0.0; 3],
            // bit1 alpha test (existing behaviour) + bit2 perspective UV
            // (retail default=on; game global 0x7C3D58 polls to clear it).
            flags: 6,
            overlay_layer_clear_pass: vk::RenderPass::null(),
            overlay_layer_load_pass: vk::RenderPass::null(),
            overlay_composite_pass: vk::RenderPass::null(),
            overlay_descriptor_layout: vk::DescriptorSetLayout::null(),
            overlay_descriptor_pool: vk::DescriptorPool::null(),
            overlay_sampler: vk::Sampler::null(),
            overlay_composite_layout: vk::PipelineLayout::null(),
            overlay_composite_pipeline: vk::Pipeline::null(),
            overlay_pipelines: std::collections::HashMap::new(),
            overlay_layers: Vec::new(),
            overlay_composite_framebuffers: Vec::new(),
            overlay_state: OverlayFrameState::default(),
            render_pass_phase: RenderPassPhase::Closed,
            _entry: entry,
            instance,
            surface,
            surface_fn,
            physical,
            device,
            queue,
            queue_family,
            swapchain_fn,
            swapchain,
            swapchain_images,
            #[cfg(windows)]
            hwnd: win32_hwnd,
            fse_supported,
            fse_active,
            swapchain_views,
            format: format.format,
            present_mode,
            extent,
            render_pass,
            pipeline_layout,
            pipelines,
            view_key: crate::thrash::ViewStateKey {
                depth: true,
                zwrite: true,
                cull: 0,
                blend: 1,
                zfunc: 3,
            },
            depth_image,
            depth_memory,
            depth_view,
            sample_count,
            msaa_color_image: msaa_image,
            msaa_color_memory: msaa_memory,
            msaa_color_view: msaa_view,
            framebuffers,
            command_pool,
            command_buffers,
            image_available,
            render_finished,
            in_flight,
            frame: 0,
            frame_index: 0,
            vertex_buffers,
            index_buffers,
            vertex_cursor: 0,
            index_cursor: 0,
            retired_vertex_buffers: Vec::new(),
            retired_index_buffers: Vec::new(),
            vertex_bind_dirty: false,
            index_bind_dirty: false,
            uploaded_images: std::collections::HashSet::new(),
            ready_images: std::collections::HashSet::new(),
            upload_buffer,
            upload_slots,
            next_upload_slot: 0,
            descriptor_pool,
            descriptor_layout,
            uniform_buffer,
            uniform_cursor: 0,
            uniform_stride,
            default_sampler,
            point_sampler,
            repeat_sampler,
            point_repeat_sampler,
            point_descriptors: std::collections::HashMap::new(),
            repeat_descriptors: std::collections::HashMap::new(),
            use_point: false,
            use_repeat: false,
            textures: Vec::new(),
            texture_cache: Vec::new(),
            white_texture: TextureId(u32::MAX),
            clear_color: [0.0, 0.0, 0.0, 1.0],
            draw_calls: 0,
            triangles: 0,
            recreate: false,
            acquire_suboptimal: false,
            device_lost: false,
            current_pipeline: None,
            min_image_count,
            current_image: 0,
            capture_path: None,
            readback: false,
            last_frame: Vec::new(),
            last_frame_size: (0, 0),
            scissor: None,
            hud_fit_rect: None,
            overlay_draw_counts: [0; 2],
            hud_fit_draws: 0,
            viewport_dirty: true,
            clear_enabled: true,
            freeze_tex: None,
            freeze_request: false,
            freeze_auto: false,
            freeze_best: 0,
            freeze_attempts: 0,
            freeze_ready: false,
            frame_copy_image,
            frame_copy_memory,
            frame_copy_extent: extent,
            frame_copy_layout: vk::ImageLayout::UNDEFINED,
            frame_copy_format: format.format,
            swapchain_transfer_src,
            pace_base: None,
            logical: vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            },
            window_size: (width, height),
            _extensions: extension_names,
        };

        let white = [255u8, 255, 255, 255];
        renderer.white_texture = renderer.create_texture(1, 1, &white)?;
        if let Err(e) = renderer.init_overlay_resources() {
            renderer.destroy_overlay_resources();
            return Err(e);
        }
        Ok(renderer)
    }

    pub fn white_texture(&self) -> TextureId {
        self.white_texture
    }

    /// Upload an RGBA8 image and return a handle usable by the draw calls.
    pub fn create_texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<TextureId> {
        if width == 0 || height == 0 {
            return Err(anyhow!("texture with zero dimension"));
        }
        let expected = (width as usize) * (height as usize) * 4;
        if rgba.len() < expected {
            return Err(anyhow!(
                "texture data too short: {} < {expected}",
                rgba.len()
            ));
        }
        // Retail 0x100338D0/0x10033AC0 reuse cached textures with the same
        // dimensions instead of recreating image/view/descriptor resources.
        if let Some(pos) = self
            .texture_cache
            .iter()
            .position(|t| t.width == width && t.height == height)
        {
            let cached = self.texture_cache.remove(pos);
            if let Err(e) = unsafe {
                self.upload_image(
                    cached.image,
                    width,
                    height,
                    &rgba[..expected],
                    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                )
            } {
                unsafe {
                    if cached.descriptor != vk::DescriptorSet::null() {
                        let sets = [cached.descriptor];
                        let _ = self
                            .device
                            .free_descriptor_sets(self.descriptor_pool, &sets);
                    }
                    self.device.destroy_image_view(cached.view, None);
                    self.device.destroy_image(cached.image, None);
                    self.device.free_memory(cached.memory, None);
                }
                self.uploaded_images.remove(&cached.image);
                self.ready_images.remove(&cached.image);
                return Err(e);
            }
            let id = TextureId(self.textures.len() as u32);
            self.textures.push(Texture {
                dead: false,
                ..cached
            });
            log::debug!("reused cached texture {width}x{height} as id {}", id.0);
            return Ok(id);
        }
        unsafe {
            // Retail generates a mip chain only when both dimensions are > 64
            // (sub_1002C1C0); its log reports "mips=9" for a 256x256 upload.
            let levels = retail_mip_levels(width, height);
            let image_info = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(vk::Format::R8G8B8A8_UNORM)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(levels)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(
                    vk::ImageUsageFlags::SAMPLED
                        | vk::ImageUsageFlags::TRANSFER_DST
                        | vk::ImageUsageFlags::TRANSFER_SRC,
                )
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED);
            let image = self.device.create_image(&image_info, None)?;
            let req = self.device.get_image_memory_requirements(image);
            let mem_props = self
                .instance
                .get_physical_device_memory_properties(self.physical);
            let memory = allocate_memory(
                &self.instance,
                &self.device,
                self.physical,
                &req,
                &mem_props,
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?;
            self.device.bind_image_memory(image, memory, 0)?;

            let view_info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(vk::Format::R8G8B8A8_UNORM)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_mip_level(0)
                        .level_count(levels)
                        .base_array_layer(0)
                        .layer_count(1),
                );
            let view = self.device.create_image_view(&view_info, None)?;

            self.upload_image(
                image,
                width,
                height,
                &rgba[..expected],
                vk::ImageLayout::UNDEFINED,
            )?;

            let set_layouts = [self.descriptor_layout];
            let set_info = vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(self.descriptor_pool)
                .set_layouts(&set_layouts);
            let descriptor = self.device.allocate_descriptor_sets(&set_info)?[0];
            let image_info = [vk::DescriptorImageInfo::default()
                .image_view(view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.default_sampler)];
            let buffer_info = [vk::DescriptorBufferInfo::default()
                .buffer(self.uniform_buffer.buffer)
                .offset(0)
                .range(UNIFORM_DATA_SIZE)];
            let writes = [
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&image_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(2)
                    .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                    .buffer_info(&buffer_info),
            ];
            self.device.update_descriptor_sets(&writes, &[]);

            let id = TextureId(self.textures.len() as u32);
            self.textures.push(Texture {
                image,
                memory,
                view,
                descriptor,
                width,
                height,
                dead: false,
            });
            log::debug!("uploaded texture {width}x{height} as id {}", id.0);
            Ok(id)
        }
    }

    /// Create a texture that will be filled by the GPU (no upload); used for
    /// the load-slide snapshot.
    fn create_target_texture(&mut self, width: u32, height: u32) -> Result<TextureId> {
        unsafe {
            let image_info = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(vk::Format::R8G8B8A8_UNORM)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(
                    vk::ImageUsageFlags::SAMPLED
                        | vk::ImageUsageFlags::TRANSFER_DST
                        | vk::ImageUsageFlags::TRANSFER_SRC,
                )
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED);
            let image = self.device.create_image(&image_info, None)?;
            let req = self.device.get_image_memory_requirements(image);
            let mem_props = self
                .instance
                .get_physical_device_memory_properties(self.physical);
            let memory = allocate_memory(
                &self.instance,
                &self.device,
                self.physical,
                &req,
                &mem_props,
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?;
            self.device.bind_image_memory(image, memory, 0)?;
            let view_info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(vk::Format::R8G8B8A8_UNORM)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_mip_level(0)
                        .level_count(1)
                        .base_array_layer(0)
                        .layer_count(1),
                );
            let view = self.device.create_image_view(&view_info, None)?;
            let set_layouts = [self.descriptor_layout];
            let set_info = vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(self.descriptor_pool)
                .set_layouts(&set_layouts);
            let descriptor = self.device.allocate_descriptor_sets(&set_info)?[0];
            let image_info = [vk::DescriptorImageInfo::default()
                .image_view(view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.default_sampler)];
            let buffer_info = [vk::DescriptorBufferInfo::default()
                .buffer(self.uniform_buffer.buffer)
                .offset(0)
                .range(UNIFORM_DATA_SIZE)];
            let writes = [
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&image_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(descriptor)
                    .dst_binding(2)
                    .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                    .buffer_info(&buffer_info),
            ];
            self.device.update_descriptor_sets(&writes, &[]);
            let id = TextureId(self.textures.len() as u32);
            self.textures.push(Texture {
                image,
                memory,
                view,
                descriptor,
                width,
                height,
                dead: false,
            });
            Ok(id)
        }
    }

    unsafe fn upload_image(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        from_layout: vk::ImageLayout,
    ) -> Result<()> {
        let _ = from_layout;
        let size = rgba.len() as u64;
        if size == 0 {
            return Ok(());
        }
        let first_use = !self.uploaded_images.contains(&image);
        if size <= UPLOAD_SLOT_SIZE {
            self.submit_slot_upload(image, width, height, rgba, first_use)?;
        } else {
            self.submit_large_upload(image, width, height, rgba, first_use)?;
        }
        if first_use {
            self.uploaded_images.insert(image);
        }
        Ok(())
    }

    /// Play the selected upload slot: wait its fence if it is still in use,
    /// copy the source into its 2 MiB ring segment and submit immediately so
    /// queue-order guarantees the texture is visible to subsequent frames
    /// (retail 0x1002C830's per-slot upload).
    unsafe fn submit_slot_upload(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        first_use: bool,
    ) -> Result<()> {
        if self.upload_slots.is_empty() {
            return Err(anyhow!("upload ring is not initialized"));
        }
        let idx = self.next_upload_slot % self.upload_slots.len();
        self.next_upload_slot = (idx + 1) % self.upload_slots.len();
        let (cb, fence, was_in_flight) = {
            let slot = &self.upload_slots[idx];
            (slot.cb, slot.fence, slot.in_flight)
        };
        if was_in_flight {
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            self.upload_slots[idx].in_flight = false;
        }
        self.device.reset_fences(&[fence])?;
        self.device
            .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
        let offset = idx as u64 * UPLOAD_SLOT_SIZE;
        std::ptr::copy_nonoverlapping(
            rgba.as_ptr(),
            self.upload_buffer.mapped.add(offset as usize),
            rgba.len(),
        );
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        self.device.begin_command_buffer(cb, &begin)?;
        record_upload_commands(
            &self.device,
            cb,
            self.upload_buffer.buffer,
            offset,
            width,
            height,
            image,
            first_use,
        )?;
        self.device.end_command_buffer(cb)?;
        let cbs = [cb];
        let submit = vk::SubmitInfo::default().command_buffers(&cbs);
        self.device.queue_submit(self.queue, &[submit], fence)?;
        self.upload_slots[idx].in_flight = true;
        self.ready_images.insert(image);
        Ok(())
    }

    /// Textures larger than one 2 MiB ring slot use temporary staging and a
    /// queue fence wait (retail 0x1002C830 large-texture fallback).
    unsafe fn submit_large_upload(
        &mut self,
        image: vk::Image,
        width: u32,
        height: u32,
        rgba: &[u8],
        first_use: bool,
    ) -> Result<()> {
        if self.upload_slots.is_empty() {
            return Err(anyhow!("upload ring is not initialized"));
        }
        let idx = self.next_upload_slot % self.upload_slots.len();
        self.next_upload_slot = (idx + 1) % self.upload_slots.len();
        let (cb, fence, was_in_flight) = {
            let slot = &self.upload_slots[idx];
            (slot.cb, slot.fence, slot.in_flight)
        };
        if was_in_flight {
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            self.upload_slots[idx].in_flight = false;
        }
        self.device.reset_fences(&[fence])?;
        self.device
            .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
        let mem_props = self
            .instance
            .get_physical_device_memory_properties(self.physical);
        let temp = Buffer::new(
            &self.instance,
            &self.device,
            self.physical,
            rgba.len() as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            &mem_props,
        )?;
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), temp.mapped, rgba.len());
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let result = (|| -> Result<()> {
            self.device.begin_command_buffer(cb, &begin)?;
            record_upload_commands(
                &self.device,
                cb,
                temp.buffer,
                0,
                width,
                height,
                image,
                first_use,
            )?;
            self.device.end_command_buffer(cb)?;
            let cbs = [cb];
            let submit = vk::SubmitInfo::default().command_buffers(&cbs);
            self.device.queue_submit(self.queue, &[submit], fence)?;
            self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            Ok(())
        })();
        temp.destroy(&self.device);
        result?;
        self.upload_slots[idx].in_flight = false;
        self.ready_images.insert(image);
        Ok(())
    }

    pub fn texture_size(&self, id: TextureId) -> Option<(u32, u32)> {
        self.textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .map(|t| (t.width, t.height))
    }

    /// Replace the pixels of an existing texture (same dimensions).
    pub fn update_texture(
        &mut self,
        id: TextureId,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let (tw, th, image) = {
            let tex = self
                .textures
                .get(id.0 as usize)
                .filter(|t| !t.dead)
                .ok_or_else(|| anyhow!("invalid texture handle"))?;
            (tex.width, tex.height, tex.image)
        };
        if (tw, th) != (width, height) {
            return Err(anyhow!(
                "texture size mismatch: {tw}x{th} vs {width}x{height}"
            ));
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() < expected {
            return Err(anyhow!("texture data too short"));
        }
        unsafe {
            self.upload_image(
                image,
                width,
                height,
                &rgba[..expected],
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            )?;
        }
        Ok(())
    }

    /// Destroy every texture except the renderer's 1x1 white texture.
    ///
    /// Retail `THRASH_treset` aborts the in-progress frame, destroys all
    /// texture images/views/memory (with a small reuse cache) and recreates a
    /// default 1x1 texture.  The driver-side white texture plays that role
    /// here, so it is kept at index 0 while all other resources are released.
    /// Destroy one THRASH texture (retail 0x100338D0 via THRASH_tfree).
    /// The slot becomes a dead tombstone so TextureId indices stay stable.
    pub fn free_texture(&mut self, id: TextureId) {
        let idx = id.0 as usize;
        let Some(tex) = self.textures.get(idx) else {
            return;
        };
        if tex.dead || id.0 == self.white_texture.0 {
            return;
        }
        let image = tex.image;
        let view = tex.view;
        let memory = tex.memory;
        let descriptor = tex.descriptor;
        let width = tex.width;
        let height = tex.height;
        let cache_used: u64 = self
            .texture_cache
            .iter()
            .map(|t| t.width as u64 * t.height as u64 * 4)
            .sum();
        let cache_bytes = width as u64 * height as u64 * 4;
        let cache_it = self.texture_cache.len() < TEXTURE_CACHE_MAX_ENTRIES
            && cache_used + cache_bytes <= TEXTURE_CACHE_MAX_BYTES;
        unsafe {
            let _ = self.device.device_wait_idle();
            let mut sets = Vec::new();
            self.point_descriptors.retain(|k, v| {
                if *k == id.0 {
                    sets.push(*v);
                    false
                } else {
                    true
                }
            });
            self.repeat_descriptors.retain(|k, v| {
                if k.0 == id.0 {
                    sets.push(*v);
                    false
                } else {
                    true
                }
            });
            if !sets.is_empty() {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
            if !cache_it {
                if descriptor != vk::DescriptorSet::null() {
                    let sets = [descriptor];
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &sets);
                }
                self.device.destroy_image_view(view, None);
                self.device.destroy_image(image, None);
                self.device.free_memory(memory, None);
            }
        }
        if cache_it {
            self.texture_cache.push(Texture {
                image,
                memory,
                view,
                descriptor,
                width,
                height,
                dead: false,
            });
            log::debug!("cached texture {width}x{height} for reuse");
        } else {
            self.uploaded_images.remove(&image);
            self.ready_images.remove(&image);
        }
        if let Some(tex) = self.textures.get_mut(idx) {
            tex.dead = true;
            tex.image = vk::Image::null();
            tex.memory = vk::DeviceMemory::null();
            tex.view = vk::ImageView::null();
            tex.descriptor = vk::DescriptorSet::null();
            tex.width = 0;
            tex.height = 0;
        }
        if self.freeze_tex == Some(id) {
            self.freeze_tex = None;
            self.freeze_ready = false;
            self.freeze_request = false;
        }
    }

    pub fn reset_textures(&mut self) {
        unsafe {
            // Make sure no in-flight command buffer still references the
            // images that are about to be destroyed.
            let _ = self.device.device_wait_idle();
        }
        // Point-filter descriptor sets are lazily recreated per texture.
        if !self.point_descriptors.is_empty() {
            let sets: Vec<vk::DescriptorSet> =
                self.point_descriptors.drain().map(|(_, s)| s).collect();
            unsafe {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
        }
        if !self.repeat_descriptors.is_empty() {
            let sets: Vec<vk::DescriptorSet> =
                self.repeat_descriptors.drain().map(|(_, s)| s).collect();
            unsafe {
                let _ = self
                    .device
                    .free_descriptor_sets(self.descriptor_pool, &sets);
            }
        }
        let keep = self.white_texture.0 as usize + 1;
        let mut removed: Vec<Texture> = if self.textures.len() > keep {
            self.textures.drain(keep..).collect()
        } else {
            Vec::new()
        };
        // The load-slide card backdrop is an internal snapshot texture held in
        // `freeze_tex`.  THRASH_treset runs *after* the card frame has been
        // drawn (and before the progress-bar-only frames): destroying the
        // snapshot here made the card vanish and a later progress-only frame
        // become the "best" freeze -> black screen with just the progress bar.
        // Keep the snapshot texture alive across reset_textures (the driver
        // discards it when the next load phase begins).
        let preserved = self.freeze_tex.and_then(|fid| {
            let idx = fid.0 as usize;
            if idx >= keep {
                let pos = idx - keep;
                if pos < removed.len() && !removed[pos].dead {
                    return Some(removed.remove(pos));
                }
            }
            None
        });
        if !removed.is_empty() {
            let descriptors: Vec<vk::DescriptorSet> = removed
                .iter()
                .filter(|t| !t.dead && t.descriptor != vk::DescriptorSet::null())
                .map(|t| t.descriptor)
                .collect();
            unsafe {
                if !descriptors.is_empty() {
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &descriptors);
                }
                for t in &removed {
                    if t.dead {
                        continue;
                    }
                    self.device.destroy_image_view(t.view, None);
                    self.device.destroy_image(t.image, None);
                    self.device.free_memory(t.memory, None);
                }
            }
        }
        let cached: Vec<Texture> = self.texture_cache.drain(..).collect();
        if !cached.is_empty() {
            unsafe {
                let descriptors: Vec<vk::DescriptorSet> = cached
                    .iter()
                    .filter(|t| t.descriptor != vk::DescriptorSet::null())
                    .map(|t| t.descriptor)
                    .collect();
                if !descriptors.is_empty() {
                    let _ = self
                        .device
                        .free_descriptor_sets(self.descriptor_pool, &descriptors);
                }
                for t in &cached {
                    self.device.destroy_image_view(t.view, None);
                    self.device.destroy_image(t.image, None);
                    self.device.free_memory(t.memory, None);
                }
            }
        }
        if let Some(tex) = preserved {
            let new_id = TextureId(self.textures.len() as u32);
            self.textures.push(tex);
            self.freeze_tex = Some(new_id);
            // keep freeze_ready / freeze_best / freeze_attempts: the card
            // snapshot remains the best frame captured so far.
        } else {
            // Snapshots of a previous frame must not outlive their texture.
            self.freeze_tex = None;
            self.freeze_ready = false;
            self.freeze_request = false;
            self.freeze_best = 0;
            self.freeze_attempts = 0;
        }
        let alive: std::collections::HashSet<vk::Image> =
            self.textures.iter().map(|t| t.image).collect();
        self.uploaded_images.retain(|img| alive.contains(img));
        self.ready_images.retain(|img| alive.contains(img));
    }

    /// Destroy the load-slide snapshot texture and clear all freeze state.
    fn discard_freeze_texture(&mut self) {
        if let Some(id) = self.freeze_tex.take() {
            let idx = id.0 as usize;
            if let Some(t) = self.textures.get_mut(idx) {
                if !t.dead {
                    let image = t.image;
                    unsafe {
                        if t.descriptor != vk::DescriptorSet::null() {
                            let sets = [t.descriptor];
                            let _ = self
                                .device
                                .free_descriptor_sets(self.descriptor_pool, &sets);
                        }
                        self.device.destroy_image_view(t.view, None);
                        self.device.destroy_image(t.image, None);
                        self.device.free_memory(t.memory, None);
                    }
                    t.dead = true;
                    t.descriptor = vk::DescriptorSet::null();
                    self.uploaded_images.remove(&image);
                    self.ready_images.remove(&image);
                }
            }
        }
        self.freeze_ready = false;
        self.freeze_request = false;
        self.freeze_best = 0;
        self.freeze_attempts = 0;
    }

    /// Update a sub-rectangle of an existing texture (`THRASH_tupdaterect`).
    pub fn update_texture_rect(
        &mut self,
        id: TextureId,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let (tw, th, image) = {
            let tex = self
                .textures
                .get(id.0 as usize)
                .filter(|t| !t.dead)
                .ok_or_else(|| anyhow!("invalid texture handle"))?;
            (tex.width, tex.height, tex.image)
        };
        let Some(x_end) = x.checked_add(width) else {
            return Err(anyhow!("texture rect out of bounds"));
        };
        let Some(y_end) = y.checked_add(height) else {
            return Err(anyhow!("texture rect out of bounds"));
        };
        if x_end > tw || y_end > th || width == 0 || height == 0 {
            return Err(anyhow!("texture rect out of bounds"));
        }
        let bytes = width as u64 * height as u64 * 4;
        if rgba.len() as u64 != bytes {
            return Err(anyhow!("texture rect data size mismatch"));
        }
        unsafe {
            // The image may still be sampled by an in-flight frame; the
            // SHADER_READ -> TRANSFER_DST transition must not race with it.
            let _ = self.device.device_wait_idle();
            let staging = self.device.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(bytes)
                    .usage(vk::BufferUsageFlags::TRANSFER_SRC)
                    .sharing_mode(vk::SharingMode::EXCLUSIVE),
                None,
            )?;
            let req = self.device.get_buffer_memory_requirements(staging);
            let props = self
                .instance
                .get_physical_device_memory_properties(self.physical);
            let memory = allocate_memory(
                &self.instance,
                &self.device,
                self.physical,
                &req,
                &props,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            self.device.bind_buffer_memory(staging, memory, 0)?;
            let ptr = self
                .device
                .map_memory(memory, 0, bytes, vk::MemoryMapFlags::empty())?
                as *mut u8;
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), ptr, rgba.len());
            self.device.unmap_memory(memory);

            let pool = self.device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(self.queue_family)
                    .flags(vk::CommandPoolCreateFlags::TRANSIENT),
                None,
            )?;
            let cb = self.device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0];
            self.device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let range = vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .level_count(1)
                .layer_count(1);
            let to_dst = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::SHADER_READ)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
            self.device.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_dst],
            );
            let region = vk::BufferImageCopy::default()
                .buffer_offset(0)
                .buffer_row_length(0)
                .buffer_image_height(0)
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(0)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .image_offset(vk::Offset3D {
                    x: x as i32,
                    y: y as i32,
                    z: 0,
                })
                .image_extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                });
            self.device.cmd_copy_buffer_to_image(
                cb,
                staging,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
            let to_shader = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ);
            self.device.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_shader],
            );
            self.device.end_command_buffer(cb)?;
            let cbs = [cb];
            self.device.queue_submit(
                self.queue,
                &[vk::SubmitInfo::default().command_buffers(&cbs)],
                vk::Fence::null(),
            )?;
            self.device.queue_wait_idle(self.queue)?;
            self.device.destroy_command_pool(pool, None);
            self.device.destroy_buffer(staging, None);
            self.device.free_memory(memory, None);
        }
        Ok(())
    }

    /// Enable/disable copying the presented frame into CPU memory each frame
    /// (needed by `THRASH_readrect`; costs a GPU stall, so opt-in).
    pub fn set_readback(&mut self, enabled: bool) {
        self.readback = enabled;
        if !enabled {
            self.last_frame.clear();
        }
    }

    pub fn last_frame_rgba(&self) -> Option<(&[u8], u32, u32)> {
        if self.last_frame.is_empty() {
            None
        } else {
            Some((
                &self.last_frame,
                self.last_frame_size.0,
                self.last_frame_size.1,
            ))
        }
    }

    /// Read the persistent frame copy back into a tightly packed B8G8R8A8
    /// buffer.  This mirrors retail 0x100373C0 (copy persistent image to
    /// host-visible staging, wait idle, convert to the requested 32-bit
    /// layout) but samples the whole image; the caller maps the logical rect.
    pub fn read_frame_bgra(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        let extent = self.frame_copy_extent;
        self.read_frame_region_bgra(0, 0, extent.width, extent.height)
    }

    /// Read a sub-rectangle of the persistent frame-copy image as tightly
    /// packed BGRA.  Used by the 2x2 compatibility readrect path so it does
    /// not stage/copy the full surface for four pixels.
    pub fn read_frame_region_bgra(
        &mut self,
        rx: u32,
        ry: u32,
        rw: u32,
        rh: u32,
    ) -> Option<(Vec<u8>, u32, u32)> {
        let image = self.frame_copy_image?;
        let extent = self.frame_copy_extent;
        if extent.width == 0
            || extent.height == 0
            || rw == 0
            || rh == 0
            || rx > extent.width
            || ry > extent.height
            || rw > extent.width - rx
            || rh > extent.height - ry
            || !self.swapchain_transfer_src
            || self.frame_copy_layout != vk::ImageLayout::TRANSFER_SRC_OPTIMAL
        {
            return None;
        }
        let format = self.frame_copy_format;
        let bgra = matches!(
            format,
            vk::Format::B8G8R8A8_UNORM | vk::Format::B8G8R8A8_SRGB
        );
        let rgba = matches!(
            format,
            vk::Format::R8G8B8A8_UNORM | vk::Format::R8G8B8A8_SRGB
        );
        if !bgra && !rgba {
            return None;
        }
        unsafe {
            self.device.device_wait_idle().ok()?;
            let bytes = rw as u64 * rh as u64 * 4;
            let staging = self
                .device
                .create_buffer(
                    &vk::BufferCreateInfo::default()
                        .size(bytes)
                        .usage(vk::BufferUsageFlags::TRANSFER_DST)
                        .sharing_mode(vk::SharingMode::EXCLUSIVE),
                    None,
                )
                .ok()?;
            let req = self.device.get_buffer_memory_requirements(staging);
            let props = self
                .instance
                .get_physical_device_memory_properties(self.physical);
            let memory = match allocate_memory(
                &self.instance,
                &self.device,
                self.physical,
                &req,
                &props,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            ) {
                Ok(m) => m,
                Err(_) => {
                    self.device.destroy_buffer(staging, None);
                    return None;
                }
            };
            if self.device.bind_buffer_memory(staging, memory, 0).is_err() {
                self.device.destroy_buffer(staging, None);
                self.device.free_memory(memory, None);
                return None;
            }
            let cb = match self.device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(self.command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            ) {
                Ok(v) => v[0],
                Err(_) => {
                    self.device.destroy_buffer(staging, None);
                    self.device.free_memory(memory, None);
                    return None;
                }
            };
            let ok = (|| -> Option<()> {
                self.device
                    .begin_command_buffer(
                        cb,
                        &vk::CommandBufferBeginInfo::default()
                            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                    )
                    .ok()?;
                let region = vk::BufferImageCopy::default()
                    .buffer_offset(0)
                    .buffer_row_length(0)
                    .buffer_image_height(0)
                    .image_subresource(
                        vk::ImageSubresourceLayers::default()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .mip_level(0)
                            .base_array_layer(0)
                            .layer_count(1),
                    )
                    .image_offset(vk::Offset3D {
                        x: rx as i32,
                        y: ry as i32,
                        z: 0,
                    })
                    .image_extent(vk::Extent3D {
                        width: rw,
                        height: rh,
                        depth: 1,
                    });
                self.device.cmd_copy_image_to_buffer(
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    staging,
                    &[region],
                );
                self.device.end_command_buffer(cb).ok()?;
                let cbs = [cb];
                self.device
                    .queue_submit(
                        self.queue,
                        &[vk::SubmitInfo::default().command_buffers(&cbs)],
                        vk::Fence::null(),
                    )
                    .ok()?;
                self.device.queue_wait_idle(self.queue).ok()?;
                Some(())
            })();
            let result = if ok.is_some() {
                let mapped = self
                    .device
                    .map_memory(memory, 0, bytes, vk::MemoryMapFlags::empty());
                match mapped {
                    Ok(ptr) => {
                        let mut out = vec![0u8; bytes as usize];
                        std::ptr::copy_nonoverlapping(
                            ptr as *const u8,
                            out.as_mut_ptr(),
                            bytes as usize,
                        );
                        let _ = self.device.unmap_memory(memory);
                        if rgba {
                            for px in out.chunks_exact_mut(4) {
                                px.swap(0, 2);
                            }
                        }
                        Some((out, rw, rh))
                    }
                    Err(_) => None,
                }
            } else {
                None
            };
            self.device.free_command_buffers(self.command_pool, &[cb]);
            self.device.destroy_buffer(staging, None);
            self.device.free_memory(memory, None);
            result
        }
    }

    /// GPU fog: mode 0 off, 1 linear, 2 exp, 3 exp2 (see shader).
    /// Retail `[0x4B] FOG_DEPTH_NEAR` / `[0x4C] FOG_DEPTH_FAR`.
    pub fn set_fog_depth(&mut self, near: f32, far: f32) {
        self.fog_depth_near = near;
        self.fog_depth_far = far;
    }

    pub fn set_fog(&mut self, mode: u32, density: f32, near: f32, far: f32, color: [f32; 3]) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
        self.fog_near = near;
        self.fog_far = far.max(near + 1.0);
        self.fog_color = color;
    }

    /// Select the state-derived pipeline (vulkana d/z/c/b key).
    pub fn set_view_key(&mut self, key: crate::thrash::ViewStateKey) {
        self.view_key = key;
    }

    /// Gamma exponent for subsequent draws (THRASH state 46; 1.0 = off).
    pub fn set_gamma(&mut self, gamma: f32) {
        self.gamma = gamma.clamp(0.1, 4.0);
    }

    pub(crate) fn journal_visual_baseline(&self) -> crate::memjournal::VisualBaseline {
        use crate::memjournal::RectI;
        crate::memjournal::VisualBaseline {
            view_key: self.view_key,
            depth_bias: self.depth_bias,
            gamma: self.gamma,
            alpha_func: self.alpha_func,
            alpha_reference: self.alpha_reference,
            fog_mode: self.fog_mode,
            fog_density: self.fog_density,
            fog_near: self.fog_near,
            fog_far: self.fog_far,
            fog_depth_near: self.fog_depth_near,
            fog_depth_far: self.fog_depth_far,
            fog_color: self.fog_color,
            flags: self.flags,
            use_point: self.use_point,
            use_repeat: self.use_repeat,
            logical: RectI::from_vk(self.logical),
            hud_fit: self.hud_fit_rect.map(RectI::from_vk),
            scissor: self.scissor.map(RectI::from_vk),
            clear_color: self.clear_color,
            freeze_auto: self.freeze_auto,
        }
    }

    pub(crate) fn journal_restore_visual(&mut self, b: &crate::memjournal::VisualBaseline) {
        self.view_key = b.view_key;
        self.depth_bias = b.depth_bias;
        self.gamma = b.gamma;
        self.alpha_func = b.alpha_func;
        self.alpha_reference = b.alpha_reference;
        self.fog_mode = b.fog_mode;
        self.fog_density = b.fog_density;
        self.fog_near = b.fog_near;
        self.fog_far = b.fog_far;
        self.fog_depth_near = b.fog_depth_near;
        self.fog_depth_far = b.fog_depth_far;
        self.fog_color = b.fog_color;
        self.flags = b.flags;
        self.use_point = b.use_point;
        self.use_repeat = b.use_repeat;
        self.logical = b.logical.to_vk();
        self.hud_fit_rect = b.hud_fit.map(|r| r.to_vk());
        self.scissor = b.scissor.map(|r| r.to_vk());
        self.clear_color = b.clear_color;
        self.freeze_auto = b.freeze_auto;
        self.viewport_dirty = true;
    }

    /// Alpha test (THRASH states 36/64 + reference); func 0 disables it.
    /// Retail fragment flags (bit 1 alpha test, bit 2 perspective UV,
    /// bit 0 colour key, bit 3 specular, bit 4 opaque, bit 5 discard alpha 0).
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags;
    }

    /// Replace all fragment flag bits except bit2 (owned by the game
    /// Perspective poll in Renderer::set_perspective_correction).  Mirrors
    /// retail sub_10034C30 bits 0/1/3/4/5.
    pub fn set_non_perspective_flags(&mut self, bits: u32) {
        self.flags = (self.flags & 4) | (bits & !4);
    }

    /// Toggle retail fragment flag bit 2 (Perspective texture correction,
    /// polled from game global MEMORY[0x7C3D58] by 0x100179D0).
    pub fn set_perspective_correction(&mut self, on: bool) {
        if on {
            self.flags |= 4;
        } else {
            self.flags &= !4;
        }
    }

    pub fn set_alpha_test(&mut self, func: u32, reference: f32) {
        self.alpha_func = func;
        self.alpha_reference = reference.clamp(0.0, 1.0);
    }

    /// Set the NDC depth bias for subsequent draws (THRASH state 24).
    pub fn set_depth_bias(&mut self, bias: f32) {
        self.depth_bias = bias;
    }

    /// Enable/disable the per-frame colour+depth clear (`THRASH_clearwindow`
    /// decides; the load slide presents without clearing).
    pub fn set_clear_enabled(&mut self, enabled: bool) {
        self.clear_enabled = enabled;
    }

    /// Snapshot the current frame into a texture at the next end_frame.
    pub fn request_freeze(&mut self) {
        self.freeze_request = true;
    }

    pub fn freeze_texture(&self) -> Option<TextureId> {
        self.freeze_tex
    }

    /// Snapshot the busiest frame of the load slide (at most three tries); the
    /// busiest frame is the one that carries the track card.
    /// Diagnostics: cumulative draws into overlay layers 1/2 and into layer 2's
    /// HUD-fit viewport.
    pub fn overlay_draw_diag(&self) -> (u32, u32, u32) {
        (
            self.overlay_draw_counts[0],
            self.overlay_draw_counts[1],
            self.hud_fit_draws,
        )
    }

    /// Diagnostics for the load-slide backdrop capture.
    pub fn freeze_debug(&self) -> (u32, u32, u32, bool) {
        (
            self.freeze_attempts,
            self.freeze_best,
            self.draw_calls,
            self.freeze_tex.is_some(),
        )
    }

    pub fn set_freeze_auto(&mut self, enabled: bool) {
        if enabled && !self.freeze_auto {
            // A new load phase: drop any card snapshot from the previous load.
            self.discard_freeze_texture();
        }
        if !enabled {
            self.freeze_best = 0;
            self.freeze_attempts = 0;
        }
        self.freeze_auto = enabled;
    }

    /// Set the logical game viewport (4:3 letterbox inside the swapchain).
    /// Current logical viewport (physics: what the shader divides by).
    pub fn logical_rect(&self) -> (u32, u32, u32, u32) {
        (
            self.logical.offset.x as u32,
            self.logical.offset.y as u32,
            self.logical.extent.width,
            self.logical.extent.height,
        )
    }

    pub fn set_logical_rect(&mut self, x: u32, y: u32, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.viewport_dirty = true;
        self.logical = vk::Rect2D {
            offset: vk::Offset2D {
                x: x as i32,
                y: y as i32,
            },
            extent: vk::Extent2D { width, height },
        };
    }

    /// Restrict subsequent draws to a screen-space rectangle.
    pub fn set_scissor(&mut self, rect: Option<vk::Rect2D>) {
        self.scissor = rect;
    }

    /// Set the race HUD vertex-fit area used for the overlay layer-2 pass.
    pub fn set_hud_fit_area(&mut self, area: Option<(u32, u32, u32, u32)>) {
        self.hud_fit_rect = area.map(|(x, y, w, h)| vk::Rect2D {
            offset: vk::Offset2D {
                x: x as i32,
                y: y as i32,
            },
            extent: vk::Extent2D {
                width: w,
                height: h,
            },
        });
    }

    fn active_layer_rect(&self) -> vk::Rect2D {
        if matches!(self.render_pass_phase, RenderPassPhase::Overlay(2)) {
            if let Some(r) = self.hud_fit_rect {
                return r;
            }
        }
        self.logical
    }

    /// Retail 0x10028410: remember DEVICE_LOST and suspend rendering without
    /// repeatedly logging/submitting doomed work.
    fn mark_device_lost(&mut self, op: &str) {
        if !self.device_lost {
            log::error!("[VULKAN] Device lost during {op}; rendering is suspended.");
        }
        self.device_lost = true;
    }

    // ---------------------------------------------------------------------
    // Split race overlay/HUD layer infrastructure (retail 0x1002E5E0,
    // 0x1002E030, 0x1002E210, 0x10029E80, 0x1002A130, 0x1002A3A0).
    // ---------------------------------------------------------------------

    unsafe fn destroy_overlay_resources(&mut self) {
        for fb in self.overlay_composite_framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for layer in self.overlay_layers.drain(..) {
            self.device.destroy_framebuffer(layer.framebuffer, None);
            self.device.destroy_image_view(layer.view, None);
            self.device.destroy_image(layer.image, None);
            self.device.free_memory(layer.memory, None);
        }
        for (_, pipeline) in self.overlay_pipelines.drain() {
            self.device.destroy_pipeline(pipeline, None);
        }
        if self.overlay_composite_pipeline != vk::Pipeline::null() {
            self.device
                .destroy_pipeline(self.overlay_composite_pipeline, None);
            self.overlay_composite_pipeline = vk::Pipeline::null();
        }
        if self.overlay_composite_layout != vk::PipelineLayout::null() {
            self.device
                .destroy_pipeline_layout(self.overlay_composite_layout, None);
            self.overlay_composite_layout = vk::PipelineLayout::null();
        }
        if self.overlay_descriptor_pool != vk::DescriptorPool::null() {
            self.device
                .destroy_descriptor_pool(self.overlay_descriptor_pool, None);
            self.overlay_descriptor_pool = vk::DescriptorPool::null();
        }
        if self.overlay_descriptor_layout != vk::DescriptorSetLayout::null() {
            self.device
                .destroy_descriptor_set_layout(self.overlay_descriptor_layout, None);
            self.overlay_descriptor_layout = vk::DescriptorSetLayout::null();
        }
        if self.overlay_sampler != vk::Sampler::null() {
            self.device.destroy_sampler(self.overlay_sampler, None);
            self.overlay_sampler = vk::Sampler::null();
        }
        if self.overlay_layer_clear_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_layer_clear_pass, None);
            self.overlay_layer_clear_pass = vk::RenderPass::null();
        }
        if self.overlay_layer_load_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_layer_load_pass, None);
            self.overlay_layer_load_pass = vk::RenderPass::null();
        }
        if self.overlay_composite_pass != vk::RenderPass::null() {
            self.device
                .destroy_render_pass(self.overlay_composite_pass, None);
            self.overlay_composite_pass = vk::RenderPass::null();
        }
        self.overlay_state.reset();
        self.render_pass_phase = RenderPassPhase::Closed;
    }

    unsafe fn create_overlay_swapchain_resources(&mut self) -> Result<()> {
        if self.extent.width == 0 || self.extent.height == 0 || self.swapchain_views.is_empty() {
            return Ok(());
        }
        for _ in 0..2 {
            let layer = create_overlay_layer(
                &self.instance,
                &self.device,
                self.physical,
                self.extent,
                self.format,
                self.overlay_layer_clear_pass,
            )?;
            self.overlay_layers.push(layer);
        }
        let layouts = [self.overlay_descriptor_layout; 2];
        let sets = self.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(self.overlay_descriptor_pool)
                .set_layouts(&layouts),
        )?;
        for (i, set) in sets.into_iter().enumerate() {
            let view = self.overlay_layers[i].view;
            let image_info = [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(view)];
            let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.overlay_sampler)];
            let writes = [
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&image_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler_info),
            ];
            self.device.update_descriptor_sets(&writes, &[]);
            self.overlay_layers[i].descriptor = set;
        }
        for &view in self.swapchain_views.iter() {
            let attachments = [view];
            let framebuffer = self.device.create_framebuffer(
                &vk::FramebufferCreateInfo::default()
                    .render_pass(self.overlay_composite_pass)
                    .attachments(&attachments)
                    .width(self.extent.width.max(1))
                    .height(self.extent.height.max(1))
                    .layers(1),
                None,
            )?;
            self.overlay_composite_framebuffers.push(framebuffer);
        }
        Ok(())
    }

    unsafe fn try_init_overlay_resources(&mut self) -> Result<()> {
        self.overlay_layer_clear_pass =
            create_overlay_layer_render_pass(&self.device, self.format, false)?;
        self.overlay_layer_load_pass =
            create_overlay_layer_render_pass(&self.device, self.format, true)?;
        self.overlay_composite_pass =
            create_overlay_composite_render_pass(&self.device, self.format)?;
        self.overlay_descriptor_layout = create_overlay_descriptor_layout(&self.device)?;
        self.overlay_descriptor_pool = create_overlay_descriptor_pool(&self.device)?;
        self.overlay_sampler = create_overlay_sampler(&self.device)?;
        let set_layouts = [self.overlay_descriptor_layout];
        self.overlay_composite_layout = self.device.create_pipeline_layout(
            &vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts),
            None,
        )?;
        let composite_spv = read_spv(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/overlay_composite.spv"
        )))?;
        self.overlay_composite_pipeline = create_overlay_composite_pipeline(
            &self.device,
            self.overlay_composite_pass,
            self.overlay_composite_layout,
            &composite_spv,
        )?;
        let thrash_spv = read_spv(include_bytes!(concat!(env!("OUT_DIR"), "/thrash.spv")))?;
        self.overlay_pipelines = create_overlay_pipelines(
            &self.device,
            self.overlay_layer_clear_pass,
            self.pipeline_layout,
            &thrash_spv,
        )?;
        if self.extent.width > 0 && self.extent.height > 0 && !self.swapchain_views.is_empty() {
            self.create_overlay_swapchain_resources()?;
        }
        Ok(())
    }

    unsafe fn init_overlay_resources(&mut self) -> Result<()> {
        self.destroy_overlay_resources();
        let result = self.try_init_overlay_resources();
        if result.is_err() {
            self.destroy_overlay_resources();
        }
        result
    }

    unsafe fn begin_overlay_layer_record(
        &mut self,
        layer: u8,
        mode: OverlayLayerPassMode,
    ) -> Result<()> {
        let idx = (layer - 1) as usize;
        let framebuffer = self.overlay_layers[idx].framebuffer;
        let render_pass = match mode {
            OverlayLayerPassMode::Clear => self.overlay_layer_clear_pass,
            OverlayLayerPassMode::Load => self.overlay_layer_load_pass,
        };
        let cb = self.command_buffers[self.frame];
        let clear_values = [vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 0.0],
            },
        }];
        let mut info = vk::RenderPassBeginInfo::default()
            .render_pass(render_pass)
            .framebuffer(framebuffer)
            .render_area(vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            });
        if mode == OverlayLayerPassMode::Clear {
            info = info.clear_values(&clear_values);
        }
        self.device
            .cmd_begin_render_pass(cb, &info, vk::SubpassContents::INLINE);
        self.render_pass_phase = RenderPassPhase::Overlay(layer);
        let fit = if layer == 2 { self.hud_fit_rect } else { None };
        let rect = fit.unwrap_or(self.logical);
        let viewport = vk::Viewport {
            x: rect.offset.x as f32,
            y: rect.offset.y as f32,
            width: rect.extent.width as f32,
            height: rect.extent.height as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        self.device.cmd_set_viewport(cb, 0, &[viewport]);
        self.device.cmd_set_scissor(cb, 0, &[rect]);
        self.viewport_dirty = false;
        self.vertex_bind_dirty = true;
        self.index_bind_dirty = true;
        Ok(())
    }

    unsafe fn record_composite_pass(&mut self, layers: &[u8]) -> Result<()> {
        let framebuffer = *self
            .overlay_composite_framebuffers
            .get(self.current_image)
            .ok_or_else(|| {
                anyhow!(
                    "overlay composite framebuffer unavailable for image {}",
                    self.current_image
                )
            })?;
        let cb = self.command_buffers[self.frame];
        let info = vk::RenderPassBeginInfo::default()
            .render_pass(self.overlay_composite_pass)
            .framebuffer(framebuffer)
            .render_area(vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            });
        self.device
            .cmd_begin_render_pass(cb, &info, vk::SubpassContents::INLINE);
        self.render_pass_phase = RenderPassPhase::Composite;
        if !layers.is_empty() {
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: self.extent.width as f32,
                height: self.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: self.extent,
            };
            self.device.cmd_set_viewport(cb, 0, &[viewport]);
            self.device.cmd_set_scissor(cb, 0, &[scissor]);
            self.device.cmd_bind_pipeline(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.overlay_composite_pipeline,
            );
            for &layer in layers {
                let idx = match layer {
                    1 => 0,
                    2 => 1,
                    _ => continue,
                };
                if idx >= self.overlay_layers.len() {
                    continue;
                }
                let descriptor = self.overlay_layers[idx].descriptor;
                self.device.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.overlay_composite_layout,
                    0,
                    &[descriptor],
                    &[],
                );
                self.device.cmd_draw(cb, 6, 1, 0, 0);
            }
        }
        self.device.cmd_end_render_pass(cb);
        self.render_pass_phase = RenderPassPhase::Closed;
        self.viewport_dirty = true;
        Ok(())
    }

    fn finish_overlay_to_present(&mut self, layer1_used: Option<bool>) -> Result<()> {
        let used =
            layer1_used.unwrap_or(self.overlay_state.layer1_used) || self.overlay_state.layer1_used;
        let plan = plan_overlay_completion(self.render_pass_phase, used);
        if plan.end_open_pass {
            unsafe {
                let cb = self.command_buffers[self.frame];
                self.device.cmd_end_render_pass(cb);
            }
            self.render_pass_phase = RenderPassPhase::Closed;
        }
        if plan.run_composite_pass {
            let layers: &[u8] = if plan.draw_layers {
                overlay_composite_layers(plan.draw_layer1)
            } else {
                &[]
            };
            unsafe {
                self.record_composite_pass(layers)?;
            }
        }
        self.overlay_state.finish_composite();
        Ok(())
    }

    /// Retail 0x10029E80: finish the main pass (if open) and begin rendering
    /// into overlay layer `layer` (1 or 2; the HUD stage uses 2).
    pub fn begin_overlay_hud(&mut self, layer: u8) -> Result<()> {
        if layer != 1 && layer != 2 {
            return Err(anyhow!("invalid overlay layer {layer}"));
        }
        if self.overlay_layers.len() != 2
            || self.overlay_composite_framebuffers.len() <= self.current_image
        {
            return Err(anyhow!("overlay layer resources unavailable"));
        }
        match self.render_pass_phase {
            RenderPassPhase::Main => {
                unsafe {
                    let cb = self.command_buffers[self.frame];
                    self.device.cmd_end_render_pass(cb);
                }
                self.render_pass_phase = RenderPassPhase::Closed;
            }
            RenderPassPhase::Overlay(current) => {
                if current == layer {
                    if layer == 1 {
                        self.overlay_state.layer1_used = true;
                    }
                    return Ok(());
                }
                unsafe {
                    let cb = self.command_buffers[self.frame];
                    self.device.cmd_end_render_pass(cb);
                }
                self.render_pass_phase = RenderPassPhase::Closed;
            }
            RenderPassPhase::Closed => {
                return Err(anyhow!("begin_overlay_hud called outside an active frame"));
            }
            RenderPassPhase::Composite => {
                return Err(anyhow!(
                    "begin_overlay_hud called while composite pass is active"
                ));
            }
        }
        let mode = self.overlay_state.enter_layer(layer);
        unsafe { self.begin_overlay_layer_record(layer, mode) }
    }

    /// Retail 0x1002A130: switch between overlay layers; re-entering a layer
    /// uses its LOAD render pass, first entry uses CLEAR.
    pub fn switch_overlay_layer(&mut self, layer: u8) -> Result<()> {
        if layer == 0 {
            return Ok(());
        }
        if layer != 1 && layer != 2 {
            return Err(anyhow!("invalid overlay layer {layer}"));
        }
        if !self.overlay_state.active {
            return Ok(());
        }
        if self.overlay_state.current_layer == layer {
            if layer == 1 {
                self.overlay_state.layer1_used = true;
            }
            return Ok(());
        }
        if self.overlay_layers.len() != 2
            || self.overlay_composite_framebuffers.len() <= self.current_image
        {
            return Err(anyhow!("overlay layer resources unavailable"));
        }
        if !matches!(self.render_pass_phase, RenderPassPhase::Overlay(_)) {
            return Err(anyhow!("switch_overlay_layer without an overlay pass"));
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            self.device.cmd_end_render_pass(cb);
        }
        self.render_pass_phase = RenderPassPhase::Closed;
        let mode = self.overlay_state.enter_layer(layer);
        unsafe { self.begin_overlay_layer_record(layer, mode) }
    }

    /// Retail 0x1002A3A0: close the overlay/main pass, run the composite pass
    /// (layer1 only when used, then layer2) and leave the swapchain image in
    /// PRESENT_SRC_KHR.  With overlay disabled this performs an empty composite
    /// pass so the main pass result still reaches present layout.
    pub fn composite_overlay(&mut self, layer1_used: bool) -> Result<()> {
        self.finish_overlay_to_present(Some(layer1_used))
    }

    pub fn overlay_pass_active(&self) -> bool {
        self.overlay_state.active
    }

    pub fn current_overlay_layer(&self) -> u8 {
        self.overlay_state.current_layer
    }

    pub fn overlay_layer1_used(&self) -> bool {
        self.overlay_state.layer1_used
    }

    pub fn overlay_ready(&self) -> bool {
        self.overlay_layers.len() == 2
            && self.overlay_composite_framebuffers.len() == self.swapchain_views.len()
            && !self.overlay_composite_framebuffers.is_empty()
    }

    pub fn begin_frame(&mut self) -> Result<bool> {
        if self.device_lost {
            return Ok(false);
        }
        // Retail 0x10034F40 resets the overlay layer clear/load bookkeeping
        // (byte_1009460C/1009463C, byte_110CF76E) at the start of every frame.
        // It must never be done from update_texture_rect: that used to close
        // the phase mid-frame while the main render pass was still open.
        self.overlay_state.reset();
        self.render_pass_phase = RenderPassPhase::Closed;
        unsafe {
            let fence = self.in_flight[self.frame];
            // Bounded wait: a stalled GPU or a lost device must not freeze the
            // game's thread forever.
            match self.device.wait_for_fences(&[fence], true, 2_000_000_000) {
                Ok(()) => {
                    for old in self.retired_vertex_buffers.drain(..) {
                        old.destroy(&self.device);
                    }
                    for old in self.retired_index_buffers.drain(..) {
                        old.destroy(&self.device);
                    }
                }
                Err(vk::Result::TIMEOUT) => {
                    log::warn!("fence wait timed out; skipping frame");
                    return Ok(false);
                }
                Err(vk::Result::ERROR_DEVICE_LOST) => {
                    self.mark_device_lost("fence wait");
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            }

            // Retail 0x10034F40: acquire OUT_OF_DATE/SURFACE_LOST/NOT_READY
            // rebuilds the presentation chain and retries at most twice, then
            // proceeds with the frame instead of dropping it.
            let mut image_index = 0u32;
            let mut acquire_suboptimal = false;
            let mut rebuilds = 0u32;
            loop {
                let acquire = self.swapchain_fn.acquire_next_image(
                    self.swapchain,
                    u64::MAX,
                    self.image_available[self.frame],
                    vk::Fence::null(),
                );
                match acquire {
                    Ok((idx, suboptimal)) => {
                        image_index = idx;
                        acquire_suboptimal = suboptimal;
                        break;
                    }
                    Err(e)
                        if matches!(
                            e,
                            vk::Result::ERROR_OUT_OF_DATE_KHR
                                | vk::Result::ERROR_SURFACE_LOST_KHR
                                | vk::Result::NOT_READY
                        ) =>
                    {
                        if rebuilds >= 2 {
                            log::error!("image acquire still failed after presentation rebuild");
                            return Ok(false);
                        }
                        rebuilds += 1;
                        if e == vk::Result::ERROR_SURFACE_LOST_KHR {
                            log::warn!("acquire surface lost; recreating surface");
                            self.recover_surface()?;
                        } else {
                            if e == vk::Result::NOT_READY {
                                log::warn!(
                                    "acquire returned VK_NOT_READY; rebuilding WSI synchronization"
                                );
                            }
                            self.recreate_swapchain()?;
                        }
                    }
                    Err(vk::Result::ERROR_DEVICE_LOST) => {
                        self.mark_device_lost("vkAcquireNextImageKHR");
                        return Ok(false);
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            if acquire_suboptimal {
                log::warn!("acquire suboptimal");
                self.acquire_suboptimal = true;
            } else {
                self.acquire_suboptimal = false;
            }

            self.device.reset_fences(&[fence])?;
            let cb = self.command_buffers[self.frame];
            self.device
                .reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;

            let clear_values = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: self.clear_color,
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp = vk::RenderPassBeginInfo::default()
                .render_pass(self.render_pass)
                .framebuffer(self.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.extent,
                })
                .clear_values(&clear_values);
            self.device
                .cmd_begin_render_pass(cb, &rp, vk::SubpassContents::INLINE);
            self.render_pass_phase = RenderPassPhase::Main;

            if self.clear_enabled {
                let color = vk::ClearAttachment::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .color_attachment(0)
                    .clear_value(vk::ClearValue {
                        color: vk::ClearColorValue {
                            float32: self.clear_color,
                        },
                    });
                let depth = vk::ClearAttachment::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .color_attachment(1)
                    .clear_value(vk::ClearValue {
                        depth_stencil: vk::ClearDepthStencilValue {
                            depth: 1.0,
                            stencil: 0,
                        },
                    });
                let rect = vk::ClearRect::default()
                    .rect(vk::Rect2D {
                        offset: vk::Offset2D { x: 0, y: 0 },
                        extent: self.extent,
                    })
                    .base_array_layer(0)
                    .layer_count(1);
                self.device
                    .cmd_clear_attachments(cb, &[color, depth], &[rect]);
            }

            let viewport = vk::Viewport {
                x: self.logical.offset.x as f32,
                y: self.logical.offset.y as f32,
                width: self.logical.extent.width as f32,
                height: self.logical.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            self.device.cmd_set_viewport(cb, 0, &[viewport]);
            self.device.cmd_set_scissor(cb, 0, &[self.logical]);
            self.scissor = None;
            self.hud_fit_rect = None;

            let vb = [self.vertex_buffers[self.frame].buffer];
            self.device.cmd_bind_vertex_buffers(cb, 0, &vb, &[0]);
            self.device.cmd_bind_index_buffer(
                cb,
                self.index_buffers[self.frame].buffer,
                0,
                vk::IndexType::UINT32,
            );

            self.vertex_cursor = 0;
            self.index_cursor = 0;
            self.vertex_bind_dirty = false;
            self.index_bind_dirty = false;
            self.uniform_cursor = 0;
            self.current_pipeline = None;
            self.draw_calls = 0;
            self.triangles = 0;
            self.current_image = image_index as usize;
            Ok(true)
        }
    }

    /// Append vertices to the per-frame vertex buffer; returns the index of
    /// the first vertex (relative to the buffer start).
    pub fn push_vertices(&mut self, vertices: &[Rvx]) -> Option<u32> {
        let bytes = bytemuck::cast_slice::<Rvx, u8>(vertices);
        let needed = self.vertex_cursor + bytes.len() as u64;
        if needed > self.vertex_buffers[self.frame].size {
            unsafe {
                let old_size = self.vertex_buffers[self.frame].size;
                let chunk = 4 * 1024 * 1024u64;
                let new_size = ((needed + chunk - 1) / chunk * chunk).max(old_size * 2);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let new_buffer = match Buffer::new(
                    &self.instance,
                    &self.device,
                    self.physical,
                    new_size,
                    vk::BufferUsageFlags::VERTEX_BUFFER,
                    &mem_props,
                ) {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("THRASH vertex storage expand failed: {e}");
                        return None;
                    }
                };
                let copy_len = self.vertex_cursor.min(old_size) as usize;
                if copy_len != 0 {
                    std::ptr::copy_nonoverlapping(
                        self.vertex_buffers[self.frame].mapped,
                        new_buffer.mapped,
                        copy_len,
                    );
                }
                let old = std::mem::replace(&mut self.vertex_buffers[self.frame], new_buffer);
                self.retired_vertex_buffers.push(old);
                self.vertex_bind_dirty = true;
                let buffers = self.vertex_buffers.len();
                log::info!(
                    "[VULKAN] Vertex storage expanded to {} buffers ({} bytes).",
                    buffers,
                    new_size
                );
            }
        }
        let first = (self.vertex_cursor / size_of::<Rvx>() as u64) as u32;
        unsafe {
            let buffer = &self.vertex_buffers[self.frame];
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer.mapped.add(self.vertex_cursor as usize),
                bytes.len(),
            );
        }
        self.vertex_cursor += bytes.len() as u64;
        Some(first)
    }

    /// Append indices to the per-frame index buffer; returns the index of the
    /// first element.
    pub fn push_indices(&mut self, indices: &[u32]) -> Option<u32> {
        let bytes = bytemuck::cast_slice::<u32, u8>(indices);
        let needed = self.index_cursor + bytes.len() as u64;
        if needed > self.index_buffers[self.frame].size {
            unsafe {
                let old_size = self.index_buffers[self.frame].size;
                let chunk = 1024 * 1024u64;
                let new_size = ((needed + chunk - 1) / chunk * chunk).max(old_size * 2);
                let mem_props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let new_buffer = match Buffer::new(
                    &self.instance,
                    &self.device,
                    self.physical,
                    new_size,
                    vk::BufferUsageFlags::INDEX_BUFFER,
                    &mem_props,
                ) {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("THRASH index storage expand failed: {e}");
                        return None;
                    }
                };
                let copy_len = self.index_cursor.min(old_size) as usize;
                if copy_len != 0 {
                    std::ptr::copy_nonoverlapping(
                        self.index_buffers[self.frame].mapped,
                        new_buffer.mapped,
                        copy_len,
                    );
                }
                let old = std::mem::replace(&mut self.index_buffers[self.frame], new_buffer);
                self.retired_index_buffers.push(old);
                self.index_bind_dirty = true;
                log::info!(
                    "THRASH index storage expanded: {} -> {} bytes",
                    old_size,
                    new_size
                );
            }
        }
        let first = (self.index_cursor / size_of::<u32>() as u64) as u32;
        unsafe {
            let buffer = &self.index_buffers[self.frame];
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer.mapped.add(self.index_cursor as usize),
                bytes.len(),
            );
        }
        self.index_cursor += bytes.len() as u64;
        Some(first)
    }

    /// Draw previously pushed vertices/indices with one texture.
    pub fn draw_range(
        &mut self,
        first_vertex: u32,
        first_index: u32,
        index_count: u32,
        texture: TextureId,
        tint: [f32; 4],
        ui: bool,
    ) -> Result<()> {
        if index_count == 0 {
            return Ok(());
        }
        // The reference capture carries 576 draws in its frame; counting ours makes
        // the two comparable without a frame debugger.
        if draw_count_env() {
            DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            log::trace!("draw_range: pipeline");
            // The game's view_key already encodes the actual depth/zwrite/
            // cull/blend state.  Retail 0x100346D0 keeps using the cull/blend
            // table for depth-disabled draws; only zfunc is forced to 0
            // because create_pipelines registers depthless keys only with
            // zfunc=0.  (Do not override cull/blend with fixed values here.)
            let _ = ui;
            let base_key = {
                let mut key = self.view_key;
                if !key.depth {
                    key.zfunc = 0;
                }
                key
            };
            let p = if matches!(self.render_pass_phase, RenderPassPhase::Overlay(_)) {
                // Retail 0x100346D0: when byte_110CF76E is active the layer
                // pipeline table ignores depth/Z state and indexes only
                // cull (0..2) x blend (0..4).
                let overlay_key = crate::thrash::ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull: base_key.cull,
                    blend: base_key.blend,
                    zfunc: 3,
                };
                let fallback_key = crate::thrash::ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull: 0,
                    blend: 1,
                    zfunc: 3,
                };
                match self
                    .overlay_pipelines
                    .get(&overlay_key)
                    .or_else(|| self.overlay_pipelines.get(&fallback_key))
                {
                    Some(pipeline) => *pipeline,
                    None => return Ok(()),
                }
            } else {
                let fallback = crate::thrash::ViewStateKey {
                    depth: true,
                    zwrite: true,
                    cull: 0,
                    blend: 1,
                    zfunc: 3,
                };
                *self
                    .pipelines
                    .get(&base_key)
                    .unwrap_or_else(|| &self.pipelines[&fallback])
            };
            if let RenderPassPhase::Overlay(l) = self.render_pass_phase {
                if let Some(slot) = self.overlay_draw_counts.get_mut(l as usize - 1) {
                    *slot = slot.saturating_add(1);
                }
                if l == 2 && self.hud_fit_rect.is_some() {
                    self.hud_fit_draws = self.hud_fit_draws.saturating_add(1);
                }
            }
            self.device
                .cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, p);
            let tex_id = if (texture.0 as usize) < self.textures.len()
                && !self.textures[texture.0 as usize].dead
            {
                texture
            } else {
                self.white_texture
            };
            let tex = &self.textures[tex_id.0 as usize];
            // Every upload is submitted immediately (8-slot ring), so an
            // image that never reached SHADER_READ_ONLY must not be sampled.
            if !self.ready_images.contains(&tex.image) {
                return Ok(());
            }
            if self.uniform_cursor + self.uniform_stride > self.uniform_buffer.size {
                log::warn!("THRASH uniform ring exhausted; dropping draw");
                return Ok(());
            }
            let mut data = [0u8; UNIFORM_DATA_SIZE as usize];
            // Retail HUD-stage (layer-2) viewport = the centred 4:3 "vertex-fit"
            // area (0x10029DA0) and the shader's screenSize follows the current
            // viewport (area width 2880 at 3840).  With screenSize=3840 the
            // viewport would scale x by 0.75 again (too narrow).
            let (scr_w, scr_h) = match self.hud_fit_rect {
                Some(r) if matches!(self.render_pass_phase, RenderPassPhase::Overlay(2)) => {
                    (r.extent.width, r.extent.height)
                }
                _ => (self.logical.extent.width, self.logical.extent.height),
            };
            data[0..4].copy_from_slice(&(scr_w as f32).to_le_bytes());
            data[4..8].copy_from_slice(&(scr_h as f32).to_le_bytes());
            data[16..20].copy_from_slice(&tint[0].to_le_bytes());
            data[20..24].copy_from_slice(&tint[1].to_le_bytes());
            data[24..28].copy_from_slice(&tint[2].to_le_bytes());
            data[28..32].copy_from_slice(&tint[3].to_le_bytes());
            // params.xyzw: x = depth bias
            data[32..36].copy_from_slice(&self.depth_bias.to_le_bytes());
            data[36..40].copy_from_slice(&self.gamma.to_le_bytes());
            data[40..44].copy_from_slice(&self.alpha_reference.to_le_bytes());
            data[44..48].copy_from_slice(&(self.alpha_func as f32).to_le_bytes());
            for (i, c) in self.fog_color.iter().enumerate() {
                data[48 + i * 4..52 + i * 4].copy_from_slice(&c.to_le_bytes());
            }
            data[60..64].copy_from_slice(&1.0f32.to_le_bytes());
            data[64..68].copy_from_slice(&(self.fog_mode as f32).to_le_bytes());
            data[68..72].copy_from_slice(&self.fog_density.to_le_bytes());
            data[72..76].copy_from_slice(&self.fog_near.to_le_bytes());
            data[76..80].copy_from_slice(&self.fog_far.to_le_bytes());
            data[80..84].copy_from_slice(&self.flags.to_le_bytes());
            // Push.fog_depth is vec2<f32> aligned to 8: WGSL places it at
            // offset 88 (84..88 is implicit padding after `flags: u32`).
            data[88..92].copy_from_slice(&self.fog_depth_near.to_le_bytes());
            data[92..96].copy_from_slice(&self.fog_depth_far.to_le_bytes());
            std::ptr::copy_nonoverlapping(
                data.as_ptr(),
                self.uniform_buffer.mapped.add(self.uniform_cursor as usize),
                data.len(),
            );
            let dynamic_offset = self.uniform_cursor as u32;
            log::trace!("draw_range: descriptor offset {dynamic_offset}");
            let descriptor = if self.use_repeat {
                self.repeat_descriptor(tex_id, self.use_point)?
            } else if self.use_point {
                self.point_descriptor(tex_id)?
            } else {
                tex.descriptor
            };
            self.device.cmd_bind_descriptor_sets(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.pipeline_layout,
                0,
                &[descriptor],
                &[dynamic_offset],
            );
            if self.viewport_dirty {
                let rect = self.active_layer_rect();
                let vp = vk::Viewport {
                    x: rect.offset.x as f32,
                    y: rect.offset.y as f32,
                    width: rect.extent.width as f32,
                    height: rect.extent.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                };
                self.device.cmd_set_viewport(cb, 0, &[vp]);
                self.viewport_dirty = false;
            }
            if let Some(rect) = self.scissor {
                self.device.cmd_set_scissor(cb, 0, &[rect]);
            } else {
                self.device
                    .cmd_set_scissor(cb, 0, &[self.active_layer_rect()]);
            }
            if self.vertex_bind_dirty {
                let vb = [self.vertex_buffers[self.frame].buffer];
                self.device.cmd_bind_vertex_buffers(cb, 0, &vb, &[0]);
                self.vertex_bind_dirty = false;
            }
            if self.index_bind_dirty {
                self.device.cmd_bind_index_buffer(
                    cb,
                    self.index_buffers[self.frame].buffer,
                    0,
                    vk::IndexType::UINT32,
                );
                self.index_bind_dirty = false;
            }
            log::trace!("draw_range: draw {index_count} idx at {first_index}/{first_vertex}");
            self.device
                .cmd_draw_indexed(cb, index_count, 1, first_index, first_vertex as i32, 0);
        }
        self.uniform_cursor += self.uniform_stride;
        self.draw_calls += 1;
        self.triangles += index_count / 3;
        Ok(())
    }

    /// Convenience: upload and draw in one call.
    pub fn draw(
        &mut self,
        vertices: &[Rvx],
        indices: &[u32],
        texture: TextureId,
        tint: [f32; 4],
        ui: bool,
    ) -> Result<()> {
        if vertices.is_empty() || indices.is_empty() {
            return Ok(());
        }
        if indices.iter().any(|&i| i as usize >= vertices.len()) {
            // Never submit an out-of-range index: robust-buffer-access is not
            // guaranteed on every driver and a bad index can fault the GPU.
            use std::sync::atomic::{AtomicU32, Ordering};
            static WARNED: AtomicU32 = AtomicU32::new(0);
            if WARNED.fetch_add(1, Ordering::Relaxed) < 8 {
                log::warn!(
                    "dropping draw with out-of-range index (verts={}, indices={})",
                    vertices.len(),
                    indices.len()
                );
            }
            return Ok(());
        }
        let (Some(first_vertex), Some(first_index)) =
            (self.push_vertices(vertices), self.push_indices(indices))
        else {
            return Ok(());
        };
        self.draw_range(
            first_vertex,
            first_index,
            indices.len() as u32,
            texture,
            tint,
            ui,
        )
    }

    /// Retail 0x10029270 movie CPU-surface pass: save the current pipeline
    /// state, force clamp sampler + depth/zwrite/cull/blend/alpha-test/state706/
    /// specular off (retail 0x10034B50..0x10034BC0 helpers), draw the quad,
    /// then restore the game-visible state.
    pub fn draw_movie(
        &mut self,
        vertices: &[Rvx],
        indices: &[u32],
        texture: TextureId,
        tint: [f32; 4],
    ) -> Result<()> {
        let saved_view = self.view_key;
        let saved_flags = self.flags;
        let saved_alpha = self.alpha_func;
        let saved_point = self.use_point;
        let saved_repeat = self.use_repeat;
        self.view_key = crate::thrash::ViewStateKey {
            depth: false,
            zwrite: false,
            cull: 0,
            blend: 0,
            zfunc: 0,
        };
        // Keep bit2 (Perspective poll, 0x10034C30) and clear colour-key,
        // alpha-test, specular, opaque-force and discard-alpha bits.
        self.flags &= 4;
        self.alpha_func = 0;
        self.use_point = false;
        self.use_repeat = false;
        let result = self.draw(vertices, indices, texture, tint, false);
        self.view_key = saved_view;
        self.flags = saved_flags;
        self.alpha_func = saved_alpha;
        self.use_point = saved_point;
        self.use_repeat = saved_repeat;
        result
    }

    /// Clear the depth buffer inside a screen-space rectangle so a secondary
    /// view (rear-view mirror) can depth-test against its own geometry.
    pub fn clear_depth_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            let value = vk::ClearValue {
                depth_stencil: vk::ClearDepthStencilValue {
                    depth: 1.0,
                    stencil: 0,
                },
            };
            let attachment = vk::ClearAttachment::default()
                .aspect_mask(vk::ImageAspectFlags::DEPTH)
                .color_attachment(1)
                .clear_value(value);
            let rect = vk::ClearRect::default()
                .rect(vk::Rect2D {
                    offset: vk::Offset2D {
                        x: x as i32,
                        y: y as i32,
                    },
                    extent: vk::Extent2D {
                        width: w,
                        height: h,
                    },
                })
                .base_array_layer(0)
                .layer_count(1);
            self.device
                .cmd_clear_attachments(cb, &[attachment], &[rect]);
        }
    }

    /// Select nearest-neighbour sampling for subsequent draws (HUD art).
    pub fn set_point_filter(&mut self, on: bool) {
        self.use_point = on;
    }

    /// Retail state 13: value 1 selects the repeat sampler, anything else the
    /// clamp sampler (sub_100316D0 descriptor sets).
    pub fn set_texture_address_repeat(&mut self, on: bool) {
        self.use_repeat = on;
    }

    /// Descriptor for `texture` using the point sampler (created on demand).
    fn point_descriptor(&mut self, id: TextureId) -> Result<vk::DescriptorSet> {
        if let Some(d) = self.point_descriptors.get(&id.0) {
            return Ok(*d);
        }
        let tex = self
            .textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .ok_or_else(|| anyhow!("invalid THRASH texture descriptor"))?;
        let set_layouts = [self.descriptor_layout];
        let set_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);
        let descriptor = unsafe { self.device.allocate_descriptor_sets(&set_info) }?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(tex.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.point_sampler)];
        let buffer_info = [vk::DescriptorBufferInfo::default()
            .buffer(self.uniform_buffer.buffer)
            .offset(0)
            .range(UNIFORM_DATA_SIZE)];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&image_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&sampler_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .buffer_info(&buffer_info),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
        self.point_descriptors.insert(id.0, descriptor);
        Ok(descriptor)
    }

    fn repeat_descriptor(&mut self, id: TextureId, point: bool) -> Result<vk::DescriptorSet> {
        let key = (id.0, point);
        if let Some(d) = self.repeat_descriptors.get(&key) {
            return Ok(*d);
        }
        let tex = self
            .textures
            .get(id.0 as usize)
            .filter(|t| !t.dead)
            .ok_or_else(|| anyhow!("invalid THRASH texture descriptor"))?;
        let sampler = if point {
            self.point_repeat_sampler
        } else {
            self.repeat_sampler
        };
        let set_layouts = [self.descriptor_layout];
        let set_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);
        let descriptor = unsafe { self.device.allocate_descriptor_sets(&set_info) }?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(tex.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
        let buffer_info = [vk::DescriptorBufferInfo::default()
            .buffer(self.uniform_buffer.buffer)
            .offset(0)
            .range(UNIFORM_DATA_SIZE)];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&image_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&sampler_info),
            vk::WriteDescriptorSet::default()
                .dst_set(descriptor)
                .dst_binding(2)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                .buffer_info(&buffer_info),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
        self.repeat_descriptors.insert(key, descriptor);
        Ok(descriptor)
    }

    pub fn end_frame(&mut self) -> Result<()> {
        if draw_count_env() {
            let n = DRAWS.swap(0, std::sync::atomic::Ordering::Relaxed);
            log::info!("draws this frame: {n}");
        }
        // Close whichever pass is open and always finish the swapchain image
        // in PRESENT_SRC_KHR through the composite render pass (retail
        // 0x1002A3A0 / 0x1002E210).  If composite_overlay was already called,
        // the pass phase is Closed and this is a no-op.
        self.finish_overlay_to_present(None)?;
        unsafe {
            let cb = self.command_buffers[self.frame];

            // Persistent frame copy for readrect/screenshot (retail 0x1002AE80
            // / 0x1002B490): copy the completed swapchain image into our own
            // TRANSFER_SRC|TRANSFER_DST image, then restore PRESENT_SRC.
            if self.swapchain_transfer_src {
                if let (Some(dst), Some(_memory)) = (self.frame_copy_image, self.frame_copy_memory)
                {
                    let src = self.swapchain_images[self.current_image];
                    let range = vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .level_count(1)
                        .layer_count(1);
                    let old_dst = self.frame_copy_layout;
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_frame_copy(
                        &self.device,
                        cb,
                        dst,
                        old_dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        range,
                    );
                    let region = vk::ImageCopy::default()
                        .src_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .dst_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .extent(vk::Extent3D {
                            width: self.extent.width,
                            height: self.extent.height,
                            depth: 1,
                        });
                    self.device.cmd_copy_image(
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        &[region],
                    );
                    transition_frame_copy(
                        &self.device,
                        cb,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        range,
                    );
                    self.frame_copy_layout = vk::ImageLayout::TRANSFER_SRC_OPTIMAL;
                }
            }

            // Optional frame capture: copy the presented image into a host
            // visible buffer before handing it to the presentation engine.
            let mut capture = None;
            // Freeze/capture read the swapchain image as TRANSFER_SRC; only
            // valid when the swapchain was created with TRANSFER_SRC usage.
            let want_freeze = self.swapchain_transfer_src
                && (self.freeze_request
                    || (self.freeze_auto
                        && self.freeze_attempts < 600
                        && self.draw_calls > self.freeze_best
                        // The load-slide track card may be just one or two
                        // THRASH draws; the old >8 threshold never captured it
                        // and the backdrop was lost (black screen with only
                        // the progress bar).  Capture the busiest of the first
                        // 30 load frames (progress-bar-only frames have fewer
                        // draws than the card frame).
                        && self.draw_calls > 0));
            if want_freeze {
                self.freeze_best = self.draw_calls;
                self.freeze_attempts += 1;
                // GPU-side copy of the frame into the snapshot texture: no
                // readback, which used to cost ~0.4 s per attempt.
                unsafe {
                    let range = vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .level_count(1)
                        .layer_count(1);
                    let (w, h) = (self.extent.width, self.extent.height);
                    let id = match self.freeze_tex {
                        Some(id)
                            if self.textures[id.0 as usize].width == w
                                && self.textures[id.0 as usize].height == h =>
                        {
                            id
                        }
                        _ => {
                            let id = self.create_target_texture(w, h)?;
                            self.freeze_tex = Some(id);
                            self.freeze_ready = false;
                            id
                        }
                    };
                    let dst = self.textures[id.0 as usize].image;
                    let src = self.swapchain_images[self.current_image];
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        dst,
                        if self.freeze_ready {
                            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
                        } else {
                            vk::ImageLayout::UNDEFINED
                        },
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        range,
                    );
                    let blit = vk::ImageBlit::default()
                        .src_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .src_offsets([
                            vk::Offset3D { x: 0, y: 0, z: 0 },
                            vk::Offset3D {
                                x: w as i32,
                                y: h as i32,
                                z: 1,
                            },
                        ])
                        .dst_subresource(
                            vk::ImageSubresourceLayers::default()
                                .aspect_mask(vk::ImageAspectFlags::COLOR)
                                .mip_level(0)
                                .base_array_layer(0)
                                .layer_count(1),
                        )
                        .dst_offsets([
                            vk::Offset3D { x: 0, y: 0, z: 0 },
                            vk::Offset3D {
                                x: w as i32,
                                y: h as i32,
                                z: 1,
                            },
                        ]);
                    self.device.cmd_blit_image(
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        &[blit],
                        vk::Filter::NEAREST,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        dst,
                        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                        range,
                    );
                    transition_image(
                        &self.device,
                        cb,
                        src,
                        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                        range,
                    );
                    self.freeze_ready = true;
                    // draw_range only samples images present in ready_images;
                    // the GPU-side freeze blit already transitioned dst to
                    // SHADER_READ_ONLY_OPTIMAL.
                    self.ready_images.insert(dst);
                }
            }
            let want_capture =
                self.swapchain_transfer_src && (self.capture_path.is_some() || self.readback);
            if want_capture {
                let path = self.capture_path.take();
                let extent = self.extent;
                let bytes = extent.width as u64 * extent.height as u64 * 4;
                let staging = self.device.create_buffer(
                    &vk::BufferCreateInfo::default()
                        .size(bytes)
                        .usage(vk::BufferUsageFlags::TRANSFER_DST)
                        .sharing_mode(vk::SharingMode::EXCLUSIVE),
                    None,
                )?;
                let req = self.device.get_buffer_memory_requirements(staging);
                let props = self
                    .instance
                    .get_physical_device_memory_properties(self.physical);
                let memory = allocate_memory(
                    &self.instance,
                    &self.device,
                    self.physical,
                    &req,
                    &props,
                    vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
                )?;
                self.device.bind_buffer_memory(staging, memory, 0)?;
                let range = vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .level_count(1)
                    .layer_count(1);
                let image = self.swapchain_images[self.current_image];
                transition_image(
                    &self.device,
                    cb,
                    image,
                    vk::ImageLayout::PRESENT_SRC_KHR,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    range,
                );
                let region = vk::BufferImageCopy::default()
                    .buffer_offset(0)
                    .buffer_row_length(0)
                    .buffer_image_height(0)
                    .image_subresource(
                        vk::ImageSubresourceLayers::default()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .mip_level(0)
                            .base_array_layer(0)
                            .layer_count(1),
                    )
                    .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                    .image_extent(vk::Extent3D {
                        width: extent.width,
                        height: extent.height,
                        depth: 1,
                    });
                self.device.cmd_copy_image_to_buffer(
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    staging,
                    &[region],
                );
                transition_image(
                    &self.device,
                    cb,
                    image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::ImageLayout::PRESENT_SRC_KHR,
                    range,
                );
                capture = Some((path, staging, memory, bytes));
            }

            self.device.end_command_buffer(cb)?;

            let wait_semaphores = [self.image_available[self.frame]];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_semaphores = [self.render_finished[self.current_image]];
            let cbs = [cb];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait_semaphores)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&cbs)
                .signal_semaphores(&signal_semaphores);
            self.device
                .queue_submit(self.queue, &[submit], self.in_flight[self.frame])?;

            if let Some((path, staging, memory, bytes)) = capture {
                self.device.queue_wait_idle(self.queue)?;
                let ptr = self
                    .device
                    .map_memory(memory, 0, bytes, vk::MemoryMapFlags::empty())?
                    as *const u8;
                let data = std::slice::from_raw_parts(ptr, bytes as usize);
                let bgra = self.format == vk::Format::B8G8R8A8_UNORM
                    || self.format == vk::Format::B8G8R8A8_SRGB;
                let mut rgba = Vec::with_capacity(data.len());
                for px in data.as_chunks::<4>().0 {
                    if bgra {
                        rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                    } else {
                        rgba.extend_from_slice(px);
                    }
                }
                self.device.unmap_memory(memory);
                self.device.destroy_buffer(staging, None);
                self.device.free_memory(memory, None);
                if self.readback {
                    self.last_frame_size = (self.extent.width, self.extent.height);
                    self.last_frame = rgba.clone();
                }
                if let Some(path) = path {
                    write_png(&path, self.extent.width, self.extent.height, &rgba)?;
                    log::info!("captured frame to {}", path.display());
                }

                if want_freeze {
                    let (w, h) = (self.extent.width, self.extent.height);
                    self.freeze_tex = None;
                    self.freeze_tex = Some(self.create_texture(w, h, &rgba)?);
                    self.freeze_request = false;
                }
            }

            let limit = frame_limit_fps();
            if limit > 0 {
                let period = std::time::Duration::from_nanos(1_000_000_000u64 / limit as u64);
                let now = std::time::Instant::now();
                let five = period.saturating_mul(5);
                match self.pace_base {
                    Some(base) if now.saturating_duration_since(base) <= five => {
                        let target = base + period;
                        if now < target {
                            sleep_precise(target - now);
                        }
                        while std::time::Instant::now() < target {
                            std::thread::yield_now();
                        }
                        let after = std::time::Instant::now();
                        self.pace_base = Some(if after.saturating_duration_since(target) <= five {
                            target
                        } else {
                            after
                        });
                    }
                    _ => {
                        // Large gap / first frame: resync to now without
                        // sleeping (retail qword_110A5150 = now).
                        self.pace_base = Some(now);
                    }
                }
            } else {
                self.pace_base = None;
            }
            let present = self.swapchain_fn.queue_present(
                self.queue,
                &vk::PresentInfoKHR::default()
                    .wait_semaphores(&signal_semaphores)
                    .swapchains(&[self.swapchain])
                    .image_indices(&[self.current_image as u32]),
            );
            let mut presentation_rebuilt = false;
            match present {
                Ok(false) => {}
                Ok(true) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain()?;
                    presentation_rebuilt = true;
                }
                Err(vk::Result::ERROR_SURFACE_LOST_KHR) => {
                    log::warn!("present surface lost; recreating surface");
                    self.recover_surface()?;
                    presentation_rebuilt = true;
                }
                Err(vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT) => {
                    #[cfg(windows)]
                    {
                        if self.fse_supported && self.hwnd != 0 {
                            let ok = acquire_fse_with_retry(
                                &self.instance,
                                &self.device,
                                self.swapchain,
                                self.hwnd,
                            );
                            self.fse_active = ok;
                            log::info!(
                                "[WINDOW] exclusive mode lost; reacquire result={} active={}.",
                                if ok {
                                    0
                                } else {
                                    vk::Result::ERROR_UNKNOWN.as_raw()
                                },
                                ok as u8
                            );
                        }
                    }
                    #[cfg(not(windows))]
                    {
                        log::warn!("full-screen exclusive mode lost; reacquiring");
                    }
                }
                Err(vk::Result::ERROR_DEVICE_LOST) => {
                    self.mark_device_lost("vkQueuePresentKHR");
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            }
            if self.acquire_suboptimal && !presentation_rebuilt {
                // Retail 0x1003D590: present OK while acquire reported
                // VK_SUBOPTIMAL_KHR -> sub_10034DF0("suboptimal-acquire")
                // rebuilds the presentation chain after the frame.
                log::info!("presentation rebuild after suboptimal acquire");
                self.recreate_swapchain()?;
            }
            self.acquire_suboptimal = false;
            self.frame = (self.frame + 1) % MAX_FRAMES_IN_FLIGHT;
            self.frame_index += 1;
            if self.recreate {
                self.recreate_swapchain()?;
                self.recreate = false;
            }
        }
        Ok(())
    }

    /// Wait for all submitted queue work (THRASH_sync(nonzero)).
    pub fn wait_idle(&self) {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
    }

    /// Retail THRASH_restore: reset the pacing limiter and ensure the queue is
    /// idle before the next mode/frame transition.
    pub fn restore_reset(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
        self.pace_base = None;
    }

    pub fn extent(&self) -> vk::Extent2D {
        self.extent
    }

    /// Ask for the next presented frame to be written as a PNG.
    pub fn request_capture(&mut self, path: impl Into<PathBuf>) {
        self.capture_path = Some(path.into());
    }

    /// Mark the swapchain for recreation at the end of the current frame
    /// (used when the game's triple-buffer option changes at a mode boundary).
    pub fn request_swapchain_recreate(&mut self) {
        self.recreate = true;
    }

    /// Retail THRASH_setvideomode resets qword_110A5150/qword_110CF758
    /// (pacer target baselines) and byte_110CF760 on every mode change.
    pub fn reset_pacing(&mut self) {
        self.pace_base = None;
    }

    pub fn request_resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if self.window_size != (width, height) {
            self.window_size = (width, height);
            self.recreate = true;
        }
    }

    #[cfg(windows)]
    unsafe fn release_fullscreen_exclusive(&mut self) {
        if self.fse_supported && self.fse_active {
            let fse = ash::ext::full_screen_exclusive::Device::new(&self.instance, &self.device);
            match fse.release_full_screen_exclusive_mode(self.swapchain) {
                Ok(()) => log::info!("[WINDOW] exclusive release result=0."),
                Err(e) => log::warn!("[WINDOW] exclusive release result={}.", e.as_raw()),
            }
            self.fse_active = false;
        }
    }

    #[cfg(not(windows))]
    unsafe fn release_fullscreen_exclusive(&mut self) {}

    /// Handle VK_ERROR_SURFACE_LOST_KHR: rebuild the VkSurface from the
    /// current HWND when possible (Windows), otherwise just rebuild the
    /// swapchain.  Mirrors retail 0x1003D590's surface-lost/out-of-date
    /// recovery path (recreate swapchain-dependent state, keep device).
    unsafe fn recover_surface(&mut self) -> Result<()> {
        #[cfg(windows)]
        {
            let hwnd = self.hwnd;
            let (w, h) = self.window_size;
            if hwnd != 0 && w != 0 && h != 0 {
                return self.replace_win32_window(hwnd, w, h);
            }
        }
        self.recreate_swapchain()
    }

    unsafe fn recreate_swapchain(&mut self) -> Result<()> {
        let (w, h) = self.window_size;
        if w == 0 || h == 0 {
            return Ok(());
        }
        self.device.device_wait_idle()?;
        self.destroy_overlay_resources();
        if let Some(image) = self.frame_copy_image.take() {
            self.device.destroy_image(image, None);
        }
        if let Some(memory) = self.frame_copy_memory.take() {
            self.device.free_memory(memory, None);
        }
        self.frame_copy_layout = vk::ImageLayout::UNDEFINED;
        for fb in self.framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for view in self.swapchain_views.drain(..) {
            self.device.destroy_image_view(view, None);
        }
        self.release_fullscreen_exclusive();
        self.swapchain_fn.destroy_swapchain(self.swapchain, None);
        self.device.destroy_image_view(self.depth_view, None);
        self.device.destroy_image(self.depth_image, None);
        self.device.free_memory(self.depth_memory, None);

        let caps = self
            .surface_fn
            .get_physical_device_surface_capabilities(self.physical, self.surface)?;
        let extent = choose_extent(&caps, w, h);
        let present_mode = self.present_mode;
        let present_modes = self
            .surface_fn
            .get_physical_device_surface_present_modes(self.physical, self.surface)?;
        #[cfg(windows)]
        let fse_requested = self.fse_supported
            && FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(not(windows))]
        let fse_requested = false;
        #[cfg(windows)]
        let fse_hwnd = if fse_requested && self.hwnd != 0 {
            self.hwnd
        } else {
            0
        };
        #[cfg(not(windows))]
        let fse_hwnd = 0isize;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        let created = create_swapchain_with_fse_retry(
            &self.instance,
            &self.device,
            &self.swapchain_fn,
            &caps,
            self.surface,
            self.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
            fse_requested,
            fse_hwnd,
        )?;
        self.swapchain = created.swapchain;
        self.swapchain_images = created.images;
        self.present_mode = created.present_mode;
        self.min_image_count = created.min_image_count;
        self.fse_active = created.fse_active;
        self.extent = extent;
        self.swapchain_transfer_src = caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::TRANSFER_SRC);
        if self.swapchain_transfer_src {
            match create_frame_copy(
                &self.instance,
                &self.device,
                self.physical,
                extent,
                self.format,
            ) {
                Ok((image, memory)) => {
                    self.frame_copy_image = Some(image);
                    self.frame_copy_memory = Some(memory);
                    self.frame_copy_extent = extent;
                    self.frame_copy_format = self.format;
                }
                Err(e) => {
                    log::warn!("persistent frame copy recreate failed: {e:#}");
                }
            }
        }
        // Present semaphores are per swapchain image (retail 0x1002E470);
        // rebuild them after an image-count/extent change.
        for s in self.render_finished.drain(..) {
            self.device.destroy_semaphore(s, None);
        }
        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let present_semaphores = self.swapchain_images.len().max(1);
        for i in 0..present_semaphores {
            let semaphore = self
                .device
                .create_semaphore(&semaphore_info, None)
                .map_err(|e| {
                    log::error!(
                        "[VULKAN] failed to create present semaphore {}/{}.",
                        i + 1,
                        present_semaphores
                    );
                    e
                })?;
            self.render_finished.push(semaphore);
        }
        log::info!(
            "[VULKAN] presentation semaphores: acquire=1 present={}.",
            self.render_finished.len()
        );
        self.swapchain_views =
            create_image_views(&self.device, &self.swapchain_images, self.format)?;
        let (di, dm, dv) = create_depth(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            pick_depth_format(&self.instance, self.physical),
            self.sample_count,
        )?;
        self.depth_image = di;
        self.depth_memory = dm;
        self.depth_view = dv;
        // Recreate the MSAA colour target for the new extent.
        self.device.destroy_image_view(self.msaa_color_view, None);
        self.device.destroy_image(self.msaa_color_image, None);
        self.device.free_memory(self.msaa_color_memory, None);
        let (mi, mm, mv) = create_color_target(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            self.format,
            self.sample_count,
        )?;
        self.msaa_color_image = mi;
        self.msaa_color_memory = mm;
        self.msaa_color_view = mv;
        self.framebuffers = create_framebuffers(
            &self.device,
            &self.render_pass,
            &self.swapchain_views,
            self.msaa_color_view,
            self.depth_view,
            extent,
        )?;
        self.init_overlay_resources()?;
        log::info!("swapchain recreated: {}x{}", extent.width, extent.height);
        Ok(())
    }

    /// Retail 0x10024890: the game can report a new HWND at runtime.  Keep
    /// the device, render pass, pipelines and all textures alive; replace the
    /// surface and rebuild only the swapchain-dependent resources.
    #[cfg(windows)]
    pub unsafe fn replace_win32_window(
        &mut self,
        hwnd: isize,
        width: u32,
        height: u32,
    ) -> Result<()> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.device.device_wait_idle()?;
        let win32_fn = ash::khr::win32_surface::Instance::new(&self._entry, &self.instance);
        let info = vk::Win32SurfaceCreateInfoKHR::default()
            .hinstance(GetModuleHandleW(std::ptr::null()))
            .hwnd(hwnd);
        let new_surface = win32_fn
            .create_win32_surface(&info, None)
            .context("vkCreateWin32SurfaceKHR(replace)")?;
        let formats = self
            .surface_fn
            .get_physical_device_surface_formats(self.physical, new_surface)?;
        if !formats
            .iter()
            .any(|f| f.format == self.format && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR)
        {
            self.surface_fn.destroy_surface(new_surface, None);
            return Err(anyhow!(
                "new HWND surface does not support the active format"
            ));
        }
        let caps = self
            .surface_fn
            .get_physical_device_surface_capabilities(self.physical, new_surface)?;
        let present_modes = self
            .surface_fn
            .get_physical_device_surface_present_modes(self.physical, new_surface)?;
        let present_mode = if present_modes.contains(&self.present_mode) {
            self.present_mode
        } else {
            choose_present_mode(&present_modes, present_mode_preference())
        };
        let extent = choose_extent(&caps, width, height);

        self.destroy_overlay_resources();
        for fb in self.framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for view in self.swapchain_views.drain(..) {
            self.device.destroy_image_view(view, None);
        }
        self.release_fullscreen_exclusive();
        self.swapchain_fn.destroy_swapchain(self.swapchain, None);
        self.surface_fn.destroy_surface(self.surface, None);
        self.device.destroy_image_view(self.depth_view, None);
        self.device.destroy_image(self.depth_image, None);
        self.device.free_memory(self.depth_memory, None);
        self.device.destroy_image_view(self.msaa_color_view, None);
        self.device.destroy_image(self.msaa_color_image, None);
        self.device.free_memory(self.msaa_color_memory, None);
        if let Some(image) = self.frame_copy_image.take() {
            self.device.destroy_image(image, None);
        }
        if let Some(memory) = self.frame_copy_memory.take() {
            self.device.free_memory(memory, None);
        }
        for s in self.render_finished.drain(..) {
            self.device.destroy_semaphore(s, None);
        }
        self.frame_copy_layout = vk::ImageLayout::UNDEFINED;
        self.surface = new_surface;
        #[cfg(windows)]
        let fse_requested = self.fse_supported
            && FULLSCREEN_EXCLUSIVE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(not(windows))]
        let fse_requested = false;
        #[cfg(windows)]
        let fse_hwnd = if fse_requested { hwnd } else { 0 };
        #[cfg(not(windows))]
        let fse_hwnd = 0isize;
        log::info!(
            "[VULKAN] Creating swapchain: {}x{}",
            extent.width,
            extent.height
        );
        let created = create_swapchain_with_fse_retry(
            &self.instance,
            &self.device,
            &self.swapchain_fn,
            &caps,
            new_surface,
            self.format,
            extent,
            &present_modes,
            present_mode,
            triple_buffer_enabled(),
            fse_requested,
            fse_hwnd,
        )?;
        self.swapchain = created.swapchain;
        self.swapchain_images = created.images;
        self.extent = extent;
        self.present_mode = created.present_mode;
        self.min_image_count = created.min_image_count;
        self.fse_active = created.fse_active;
        #[cfg(windows)]
        {
            self.hwnd = hwnd;
        }
        self.window_size = (width, height);
        self.swapchain_transfer_src = caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::TRANSFER_SRC);
        if self.swapchain_transfer_src {
            match create_frame_copy(
                &self.instance,
                &self.device,
                self.physical,
                extent,
                self.format,
            ) {
                Ok((image, memory)) => {
                    self.frame_copy_image = Some(image);
                    self.frame_copy_memory = Some(memory);
                    self.frame_copy_extent = extent;
                    self.frame_copy_format = self.format;
                }
                Err(e) => log::warn!("persistent frame copy replace failed: {e:#}"),
            }
        }
        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let present_semaphores = self.swapchain_images.len().max(1);
        for i in 0..present_semaphores {
            let semaphore = self
                .device
                .create_semaphore(&semaphore_info, None)
                .map_err(|e| {
                    log::error!(
                        "[VULKAN] failed to create present semaphore {}/{}.",
                        i + 1,
                        present_semaphores
                    );
                    e
                })?;
            self.render_finished.push(semaphore);
        }
        log::info!(
            "[VULKAN] presentation semaphores: acquire=1 present={}.",
            self.render_finished.len()
        );
        self.swapchain_views =
            create_image_views(&self.device, &self.swapchain_images, self.format)?;
        let (di, dm, dv) = create_depth(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            pick_depth_format(&self.instance, self.physical),
            self.sample_count,
        )?;
        self.depth_image = di;
        self.depth_memory = dm;
        self.depth_view = dv;
        let (mi, mm, mv) = create_color_target(
            &self.instance,
            &self.device,
            self.physical,
            extent,
            self.format,
            self.sample_count,
        )?;
        self.msaa_color_image = mi;
        self.msaa_color_memory = mm;
        self.msaa_color_view = mv;
        self.framebuffers = create_framebuffers(
            &self.device,
            &self.render_pass,
            &self.swapchain_views,
            self.msaa_color_view,
            self.depth_view,
            extent,
        )?;
        self.init_overlay_resources()?;
        log::info!(
            "window surface replaced: hwnd={hwnd:#x} {}x{}",
            extent.width,
            extent.height
        );
        Ok(())
    }
}

fn choose_extent(caps: &vk::SurfaceCapabilitiesKHR, w: u32, h: u32) -> vk::Extent2D {
    if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: w.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: h.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    }
}

fn create_swapchain(
    swapchain_fn: &ash::khr::swapchain::Device,
    caps: &vk::SurfaceCapabilitiesKHR,
    surface: vk::SurfaceKHR,
    min_image_count: u32,
    format: vk::Format,
    present_mode: vk::PresentModeKHR,
    extent: vk::Extent2D,
    fse_hwnd: isize,
) -> Result<(vk::SwapchainKHR, Vec<vk::Image>)> {
    // Retail 0x100249E0 requests COLOR_ATTACHMENT plus TRANSFER_SRC/DST only
    // when the surface advertises them (and logs "[READRECT] swapchain
    // transfer-source support=%u; loading transfer-dest support=%u").
    let mut usage = vk::ImageUsageFlags::COLOR_ATTACHMENT;
    if caps
        .supported_usage_flags
        .contains(vk::ImageUsageFlags::TRANSFER_SRC)
    {
        usage |= vk::ImageUsageFlags::TRANSFER_SRC;
    }
    if caps
        .supported_usage_flags
        .contains(vk::ImageUsageFlags::TRANSFER_DST)
    {
        usage |= vk::ImageUsageFlags::TRANSFER_DST;
    }
    let mut info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(min_image_count)
        .image_format(format)
        .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(usage)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(caps.current_transform)
        .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(vk::SwapchainKHR::null());
    #[cfg(windows)]
    if fse_hwnd != 0 {
        let hmonitor = unsafe { MonitorFromWindow(fse_hwnd, 2) };
        if hmonitor != 0 {
            let win32_info =
                vk::SurfaceFullScreenExclusiveWin32InfoEXT::default().hmonitor(hmonitor);
            let mut fse_info = vk::SurfaceFullScreenExclusiveInfoEXT::default()
                .full_screen_exclusive(vk::FullScreenExclusiveEXT::ALLOWED);
            fse_info.p_next = &win32_info as *const _ as *mut std::ffi::c_void;
            info.p_next = &fse_info as *const _ as *const std::ffi::c_void;
            let swapchain = unsafe { swapchain_fn.create_swapchain(&info, None)? };
            let images = unsafe { swapchain_fn.get_swapchain_images(swapchain)? };
            return Ok((swapchain, images));
        }
    }
    let _ = fse_hwnd;
    let swapchain = unsafe { swapchain_fn.create_swapchain(&info, None)? };
    let images = unsafe { swapchain_fn.get_swapchain_images(swapchain)? };
    Ok((swapchain, images))
}

fn create_image_views(
    device: &ash::Device,
    images: &[vk::Image],
    format: vk::Format,
) -> Result<Vec<vk::ImageView>> {
    images
        .iter()
        .map(|&image| unsafe {
            let info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_mip_level(0)
                        .level_count(1)
                        .base_array_layer(0)
                        .layer_count(1),
                );
            device.create_image_view(&info, None).map_err(Into::into)
        })
        .collect()
}

/// Highest MSAA the device supports at or below the retail `AntiAliasing`
/// setting (default 4x).  Retail 0x1002CF10 picks the requested level if the
/// device supports it, otherwise the next lower level.
fn pick_sample_count(
    instance: &ash::Instance,
    physical: vk::PhysicalDevice,
) -> vk::SampleCountFlags {
    let props = unsafe { instance.get_physical_device_properties(physical) };
    let counts =
        props.limits.framebuffer_color_sample_counts & props.limits.framebuffer_depth_sample_counts;
    let requested = MSAA_REQUEST.load(std::sync::atomic::Ordering::Relaxed);
    for c in [
        vk::SampleCountFlags::TYPE_8,
        vk::SampleCountFlags::TYPE_4,
        vk::SampleCountFlags::TYPE_2,
    ] {
        if requested >= c.as_raw() && counts.contains(c) {
            return c;
        }
    }
    vk::SampleCountFlags::TYPE_1
}

fn pick_depth_format(instance: &ash::Instance, physical: vk::PhysicalDevice) -> vk::Format {
    let candidates = [
        vk::Format::D32_SFLOAT,
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D16_UNORM,
    ];
    for f in candidates {
        let props = unsafe { instance.get_physical_device_format_properties(physical, f) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return f;
        }
    }
    vk::Format::D32_SFLOAT
}

fn create_depth(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<(vk::Image, vk::DeviceMemory, vk::ImageView)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(samples)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None).map_err(|e| {
            log::error!("[VULKAN] Failed to create depth image!");
            e
        })?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
        .map_err(|e| {
            log::error!("[VULKAN] Failed to allocate depth image memory!");
            e
        })?;
        device.bind_image_memory(image, memory, 0).map_err(|e| {
            log::error!("[VULKAN] Failed to allocate depth image memory!");
            e
        })?;
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = device.create_image_view(&view_info, None).map_err(|e| {
            log::error!("[VULKAN] Failed to create depth image view!");
            e
        })?;
        Ok((image, memory, view))
    }
}

fn create_color_target(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<(vk::Image, vk::DeviceMemory, vk::ImageView)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(samples)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(
                vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSIENT_ATTACHMENT,
            )
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None).map_err(|e| {
            log::error!("[QUALITY] Failed to create MSAA colour image.");
            e
        })?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )
        .map_err(|e| {
            log::error!("[QUALITY] Failed to allocate MSAA colour image memory.");
            e
        })?;
        device.bind_image_memory(image, memory, 0).map_err(|e| {
            log::error!("[QUALITY] Failed to allocate MSAA colour image memory.");
            e
        })?;
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = device.create_image_view(&view_info, None).map_err(|e| {
            log::error!("[QUALITY] Failed to create MSAA colour image view.");
            e
        })?;
        Ok((image, memory, view))
    }
}

fn create_frame_copy(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
) -> Result<(vk::Image, vk::DeviceMemory)> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        let image = device.create_image(&info, None)?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;
        if let Err(e) = device.bind_image_memory(image, memory, 0) {
            device.destroy_image(image, None);
            device.free_memory(memory, None);
            return Err(e.into());
        }
        Ok((image, memory))
    }
}

unsafe fn transition_frame_copy(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    range: vk::ImageSubresourceRange,
) {
    let src_access = if from == vk::ImageLayout::UNDEFINED {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

fn create_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
    depth_format: vk::Format,
    samples: vk::SampleCountFlags,
) -> Result<vk::RenderPass> {
    let attachments = [
        // 0: multisampled colour, resolved into attachment 2
        vk::AttachmentDescription::default()
            .format(color_format)
            .samples(samples)
            // Contents are preserved; the driver clears explicitly when the
            // game asks for it (the load slide draws sparsely on purpose and
            // expects the previous frame to stay on screen).
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
        // 1: multisampled depth
        vk::AttachmentDescription::default()
            .format(depth_format)
            .samples(samples)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        // 2: swapchain resolve target
        vk::AttachmentDescription::default()
            .format(color_format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::DONT_CARE)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            // The composite pass (retail 0x1002E210) loads this attachment and
            // performs the final transition to PRESENT_SRC_KHR.
            .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
    ];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let resolve_ref = [vk::AttachmentReference::default()
        .attachment(2)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let depth_ref = [vk::AttachmentReference::default()
        .attachment(1)
        .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)
        .resolve_attachments(&resolve_ref)
        .depth_stencil_attachment(&depth_ref[0])];
    let dependency = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        )];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&dependency);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

fn create_framebuffers(
    device: &ash::Device,
    render_pass: &vk::RenderPass,
    views: &[vk::ImageView],
    msaa_view: vk::ImageView,
    depth_view: vk::ImageView,
    extent: vk::Extent2D,
) -> Result<Vec<vk::Framebuffer>> {
    views
        .iter()
        .map(|&view| unsafe {
            let attachments = [msaa_view, depth_view, view];
            let info = vk::FramebufferCreateInfo::default()
                .render_pass(*render_pass)
                .attachments(&attachments)
                .width(extent.width.max(1))
                .height(extent.height.max(1))
                .layers(1);
            device.create_framebuffer(&info, None).map_err(Into::into)
        })
        .collect()
}

/// Retail 0x1002E030(0/1): overlay layer render pass (single color attachment,
/// no depth/MSAA).  `load == false` clears and starts from UNDEFINED;
/// `load == true` preserves the layer content from a previous pass in the same
/// frame.  Both end in SHADER_READ_ONLY_OPTIMAL for the composite pass.
fn create_overlay_layer_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
    load: bool,
) -> Result<vk::RenderPass> {
    let attachments = [vk::AttachmentDescription::default()
        .format(color_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(if load {
            vk::AttachmentLoadOp::LOAD
        } else {
            vk::AttachmentLoadOp::CLEAR
        })
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(if load {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        } else {
            vk::ImageLayout::UNDEFINED
        })
        .final_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)];
    let deps = [
        vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE),
        vk::SubpassDependency::default()
            .src_subpass(0)
            .dst_subpass(vk::SUBPASS_EXTERNAL)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::FRAGMENT_SHADER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ),
    ];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&deps);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

/// Retail 0x1002E210: composite render pass (single swapchain color
/// attachment, loadOp=LOAD, finalLayout=PRESENT_SRC_KHR).
fn create_overlay_composite_render_pass(
    device: &ash::Device,
    color_format: vk::Format,
) -> Result<vk::RenderPass> {
    let attachments = [vk::AttachmentDescription::default()
        .format(color_format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::LOAD)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
        .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)];
    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)];
    let dependency = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
        .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&dependency);
    Ok(unsafe { device.create_render_pass(&info, None)? })
}

/// Overlay/composite descriptor layout: binding 0 sampled image, binding 1
/// sampler (equivalent to retail 0x1002F550's per-layer descriptor set).
fn create_overlay_descriptor_layout(device: &ash::Device) -> Result<vk::DescriptorSetLayout> {
    let bindings = [
        vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        vk::DescriptorSetLayoutBinding::default()
            .binding(1)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
    ];
    let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    Ok(unsafe { device.create_descriptor_set_layout(&info, None)? })
}

fn create_overlay_descriptor_pool(device: &ash::Device) -> Result<vk::DescriptorPool> {
    let sizes = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(4),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(4),
    ];
    let info = vk::DescriptorPoolCreateInfo::default()
        .pool_sizes(&sizes)
        .max_sets(4)
        .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET);
    Ok(unsafe { device.create_descriptor_pool(&info, None)? })
}

/// Linear clamp sampler for sampling the completed overlay layer in the
/// composite pass (the layer and swapchain extents match, so screen pixels map
/// 1:1 to texel centres).
fn create_overlay_sampler(device: &ash::Device) -> Result<vk::Sampler> {
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .max_lod(0.0);
    Ok(unsafe { device.create_sampler(&info, None)? })
}

/// Full-screen composite pipeline (retail 0x1002A3A0 / 0x1002A1F0 uses the
/// dedicated `qword_110D8008` pipeline).  Vertex buffers are not needed:
/// `overlay_composite.wgsl` generates 6 vertices from `gl_VertexIndex`.
///
/// Blend: retail 0x1002F820 composite pipeline uses
/// `VkPipelineColorBlendAttachmentState` at `v119` with `blendEnable=1` and
/// `xmmword_1007D940 = {1, 7, 0, 1}` plus `HIDWORD(v119[2])=7` and
/// `alphaBlendOp=0`: colour `ONE / ONE_MINUS_SRC_ALPHA`, alpha
/// `ONE / ONE_MINUS_SRC_ALPHA`.  Layer targets accumulate premultiplied
/// colour (standard alpha blend into transparent black), matching retail.
fn create_overlay_composite_pipeline(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
) -> Result<vk::Pipeline> {
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .depth_bias_enable(false)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(false)
            .depth_write_enable(false)
            .depth_compare_op(vk::CompareOp::ALWAYS)
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false);
        let blend = [vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD)];
        let color_blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&raster)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth_stencil)
            .color_blend_state(&color_blend)
            .dynamic_state(&dynamic)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0);
        let res = device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None);
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        res.map(|p| p[0])
            .map_err(|(_, e)| anyhow!("create overlay composite pipeline: {e}"))
    }
}

/// Depthless pipelines for rendering HUD geometry into an overlay layer render
/// pass (retail 0x1002D80E0 table: cull 0..2 x blend 0..4 = 15 entries; when
/// byte_110CF76E is active 0x100346D0 ignores depth/Z state).
fn create_overlay_pipelines(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
) -> Result<std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>> {
    use crate::thrash::ViewStateKey;
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];
        let binding = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(size_of::<Rvx>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)];
        let attributes = [
            vk::VertexInputAttributeDescription::default()
                .location(0)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .location(1)
                .binding(0)
                .format(vk::Format::R32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .location(2)
                .binding(0)
                .format(vk::Format::R32_UINT)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .location(3)
                .binding(0)
                .format(vk::Format::R32_UINT)
                .offset(20),
            vk::VertexInputAttributeDescription::default()
                .location(4)
                .binding(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(24),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&binding)
            .vertex_attribute_descriptions(&attributes);
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(false)
            .depth_write_enable(false)
            .depth_compare_op(vk::CompareOp::ALWAYS)
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false)
            .min_depth_bounds(0.0)
            .max_depth_bounds(1.0);

        let make = |key: ViewStateKey| -> Result<vk::Pipeline> {
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .depth_clamp_enable(false)
                .rasterizer_discard_enable(false)
                .polygon_mode(vk::PolygonMode::FILL)
                .cull_mode(if key.cull != 0 {
                    vk::CullModeFlags::BACK
                } else {
                    vk::CullModeFlags::NONE
                })
                .front_face(if key.cull == 1 {
                    vk::FrontFace::CLOCKWISE
                } else {
                    vk::FrontFace::COUNTER_CLOCKWISE
                })
                .depth_bias_enable(false)
                .line_width(1.0);
            // Retail 0x1002F820 layer pipeline table (cull 0..2 x blend 0..4):
            // 0 disabled; 1 SRC_ALPHA/ONE_MINUS_SRC_ALPHA; 2 SRC_ALPHA/ONE
            // (alpha ZERO/ONE); 3 same as 1; 4 ZERO/ONE_MINUS_SRC_ALPHA.
            let (src, dst, srca, dsta) = match key.blend {
                2 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE,
                ),
                3 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                4 => (
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                _ => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
            };
            let color_attachment = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(key.blend != 0)
                .src_color_blend_factor(src)
                .dst_color_blend_factor(dst)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(srca)
                .dst_alpha_blend_factor(dsta)
                .alpha_blend_op(vk::BlendOp::ADD)];
            let color_blend =
                vk::PipelineColorBlendStateCreateInfo::default().attachments(&color_attachment);
            let info = vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(&input_assembly)
                .viewport_state(&viewport_state)
                .rasterization_state(&raster)
                .multisample_state(&multisample)
                .depth_stencil_state(&depth_stencil)
                .color_blend_state(&color_blend)
                .dynamic_state(&dynamic)
                .layout(layout)
                .render_pass(render_pass)
                .subpass(0);
            let res = device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None);
            res.map(|p| p[0])
                .map_err(|(_, e)| anyhow!("create overlay layer pipeline: {e}"))
        };

        let mut map = std::collections::HashMap::new();
        for cull in 0u8..=2 {
            for blend in 0u8..=4 {
                let key = ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull,
                    blend,
                    zfunc: 3,
                };
                map.insert(key, make(key)?);
            }
        }
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        Ok(map)
    }
}

/// Create one extent-sized single-sample overlay layer image/view/framebuffer
/// (retail 0x1002D790, format 44 B8G8R8A8_UNORM / swapchain format, usage
/// COLOR_ATTACHMENT|SAMPLED, 1 mip / 1 layer).
fn create_overlay_layer(
    instance: &ash::Instance,
    device: &ash::Device,
    physical: vk::PhysicalDevice,
    extent: vk::Extent2D,
    format: vk::Format,
    render_pass: vk::RenderPass,
) -> Result<OverlayLayer> {
    unsafe {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: extent.width.max(1),
                height: extent.height.max(1),
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let image = device.create_image(&info, None)?;
        let req = device.get_image_memory_requirements(image);
        let props = instance.get_physical_device_memory_properties(physical);
        let memory = match allocate_memory(
            instance,
            device,
            physical,
            &req,
            &props,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        ) {
            Ok(m) => m,
            Err(e) => {
                device.destroy_image(image, None);
                return Err(e);
            }
        };
        if let Err(e) = device.bind_image_memory(image, memory, 0) {
            device.destroy_image(image, None);
            device.free_memory(memory, None);
            return Err(e.into());
        }
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let view = match device.create_image_view(&view_info, None) {
            Ok(v) => v,
            Err(e) => {
                device.destroy_image(image, None);
                device.free_memory(memory, None);
                return Err(e.into());
            }
        };
        let attachments = [view];
        let fb_info = vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&attachments)
            .width(extent.width.max(1))
            .height(extent.height.max(1))
            .layers(1);
        let framebuffer = match device.create_framebuffer(&fb_info, None) {
            Ok(fb) => fb,
            Err(e) => {
                device.destroy_image_view(view, None);
                device.destroy_image(image, None);
                device.free_memory(memory, None);
                return Err(e.into());
            }
        };
        Ok(OverlayLayer {
            image,
            memory,
            view,
            framebuffer,
            descriptor: vk::DescriptorSet::null(),
        })
    }
}

fn create_pipelines(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    spirv: &[u32],
    samples: vk::SampleCountFlags,
) -> Result<std::collections::HashMap<crate::thrash::ViewStateKey, vk::Pipeline>> {
    use crate::thrash::ViewStateKey;
    unsafe {
        let vert = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(create_shader_module(device, spirv)?)
            .name(c"vs_main");
        let frag = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(create_shader_module(device, spirv)?)
            .name(c"fs_main");
        let stages = [vert, frag];

        let binding = [vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(size_of::<Rvx>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)];
        let attributes = [
            vk::VertexInputAttributeDescription::default()
                .location(0)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .location(1)
                .binding(0)
                .format(vk::Format::R32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .location(2)
                .binding(0)
                .format(vk::Format::R32_UINT)
                .offset(16),
            vk::VertexInputAttributeDescription::default()
                .location(3)
                .binding(0)
                .format(vk::Format::R32_UINT)
                .offset(20),
            vk::VertexInputAttributeDescription::default()
                .location(4)
                .binding(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(24),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&binding)
            .vertex_attribute_descriptions(&attributes);
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(samples);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

        let make = |key: ViewStateKey| -> Result<vk::Pipeline> {
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .depth_clamp_enable(false)
                .rasterizer_discard_enable(false)
                .polygon_mode(vk::PolygonMode::FILL)
                .cull_mode(if key.cull != 0 {
                    vk::CullModeFlags::BACK
                } else {
                    vk::CullModeFlags::NONE
                })
                // State 2: 1 culls CCW (front faces CW), 2 culls CW.
                .front_face(if key.cull == 1 {
                    vk::FrontFace::CLOCKWISE
                } else {
                    vk::FrontFace::COUNTER_CLOCKWISE
                })
                .depth_bias_enable(false)
                .line_width(1.0);
            // Factor sets match retail's four presets (sub_1002F820 normal
            // pipeline table, xmmword_1007D900..980):
            // 1 SRC_ALPHA/ONE_MINUS, 2 SRC_ALPHA/ONE, 3 DST_COLOR/ZERO
            // (alpha DST_ALPHA/ZERO), 4 ZERO/ONE_MINUS (alpha ZERO/ONE_MINUS).
            let (src, dst, srca, dsta) = match key.blend {
                2 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                ),
                3 => (
                    vk::BlendFactor::DST_COLOR,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::DST_ALPHA,
                    vk::BlendFactor::ZERO,
                ),
                4 => (
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                _ => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
            };
            let color_blend_attachment = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)
                .blend_enable(key.blend != 0)
                .src_color_blend_factor(src)
                .dst_color_blend_factor(dst)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(srca)
                .dst_alpha_blend_factor(dsta)
                .alpha_blend_op(vk::BlendOp::ADD)];
            let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
                .attachments(&color_blend_attachment);
            let compare_op = if key.depth {
                match key.zfunc {
                    0 => vk::CompareOp::NEVER,
                    1 => vk::CompareOp::LESS,
                    2 => vk::CompareOp::EQUAL,
                    3 => vk::CompareOp::LESS_OR_EQUAL,
                    4 => vk::CompareOp::GREATER,
                    5 => vk::CompareOp::NOT_EQUAL,
                    6 => vk::CompareOp::GREATER_OR_EQUAL,
                    7 => vk::CompareOp::ALWAYS,
                    _ => vk::CompareOp::LESS_OR_EQUAL,
                }
            } else {
                vk::CompareOp::ALWAYS
            };
            let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(key.depth)
                .depth_write_enable(key.zwrite)
                .depth_compare_op(compare_op)
                .depth_bounds_test_enable(false)
                .stencil_test_enable(false)
                .min_depth_bounds(0.0)
                .max_depth_bounds(1.0);
            let info = vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(&input_assembly)
                .viewport_state(&viewport_state)
                .rasterization_state(&raster)
                .multisample_state(&multisample)
                .depth_stencil_state(&depth_stencil)
                .color_blend_state(&color_blend)
                .dynamic_state(&dynamic)
                .layout(layout)
                .render_pass(render_pass)
                .subpass(0);
            let pipelines =
                device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None);
            pipelines
                .map(|p| p[0])
                .map_err(|(_, e)| anyhow!("create graphics pipeline: {e}"))
        };

        let mut map = std::collections::HashMap::new();
        for depth in [true, false] {
            for zwrite in [true, false] {
                for cull in 0u8..=2 {
                    for blend in 0u8..=4 {
                        let zfuncs: &[u8] = if depth {
                            &[0, 1, 2, 3, 4, 5, 6, 7]
                        } else {
                            &[0]
                        };
                        for &zfunc in zfuncs {
                            let key = ViewStateKey {
                                depth,
                                zwrite,
                                cull,
                                blend,
                                zfunc,
                            };
                            map.insert(key, make(key)?);
                        }
                    }
                }
            }
        }
        device.destroy_shader_module(vert.module, None);
        device.destroy_shader_module(frag.module, None);
        Ok(map)
    }
}

unsafe fn create_shader_module(device: &ash::Device, spirv: &[u32]) -> Result<vk::ShaderModule> {
    let info = vk::ShaderModuleCreateInfo::default().code(spirv);
    Ok(device.create_shader_module(&info, None)?)
}

fn create_command_pool(device: &ash::Device, family: u32) -> Result<vk::CommandPool> {
    let info = vk::CommandPoolCreateInfo::default()
        .queue_family_index(family)
        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
    unsafe { Ok(device.create_command_pool(&info, None)?) }
}

unsafe fn transition_image(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    range: vk::ImageSubresourceRange,
) {
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(range)
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TOP_OF_PIPE,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

#[allow(clippy::too_many_arguments)]
unsafe fn transition_range(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    from: vk::ImageLayout,
    to: vk::ImageLayout,
    base_mip: u32,
    level_count: u32,
) {
    let src_access = if from == vk::ImageLayout::UNDEFINED {
        vk::AccessFlags::empty()
    } else {
        vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ
    };
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(from)
        .new_layout(to)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(
            vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .base_mip_level(base_mip)
                .level_count(level_count)
                .base_array_layer(0)
                .layer_count(1),
        )
        .src_access_mask(src_access)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ);
    device.cmd_pipeline_barrier(
        cb,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[barrier],
    );
}

fn read_spv(bytes: &[u8]) -> Result<Vec<u32>> {
    if !bytes.len().is_multiple_of(4) {
        return Err(anyhow!("SPIR-V blob is not 32-bit aligned"));
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

/// Load the Vulkan loader. On macOS the entry point lives in the bundled
/// `libvulkan.1.dylib` (LunarG SDK / KosmicKrisp), not in the default
/// `libvulkan.dylib` name that `Entry::load` assumes.
fn load_vulkan_entry() -> Result<ash::Entry> {
    #[cfg(target_os = "macos")]
    {
        let mut candidates: Vec<String> = Vec::new();
        if let Ok(explicit) = std::env::var("NFS4_VULKAN_LIB") {
            candidates.push(explicit);
        }
        candidates.push("@executable_path/../Frameworks/libvulkan.1.dylib".into());
        candidates.push("libvulkan.1.dylib".into());
        candidates.push("libvulkan.dylib".into());
        for candidate in &candidates {
            match unsafe { ash::Entry::load_from(candidate) } {
                Ok(entry) => {
                    log::info!("Vulkan loader: {candidate}");
                    return Ok(entry);
                }
                Err(e) => log::debug!("Vulkan loader {candidate}: {e}"),
            }
        }
    }
    unsafe { ash::Entry::load() }.context("load Vulkan loader (install the Vulkan runtime / ICD)")
}

fn write_png(path: &std::path::Path, width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(rgba)?;
    Ok(())
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.destroy_overlay_resources();
            for t in &self.textures {
                if t.dead {
                    continue;
                }
                self.device.destroy_image_view(t.view, None);
                self.device.destroy_image(t.image, None);
                self.device.free_memory(t.memory, None);
            }
            for t in &self.texture_cache {
                self.device.destroy_image_view(t.view, None);
                self.device.destroy_image(t.image, None);
                self.device.free_memory(t.memory, None);
            }
            for fb in &self.framebuffers {
                self.device.destroy_framebuffer(*fb, None);
            }
            for v in &self.swapchain_views {
                self.device.destroy_image_view(*v, None);
            }
            self.device.destroy_image_view(self.depth_view, None);
            self.device.destroy_image(self.depth_image, None);
            self.device.free_memory(self.depth_memory, None);
            // Retail cleanup (0x1002D2F0/0x1002D620) destroys the MSAA colour
            // target image/view/memory explicitly; keep parity here.
            self.device.destroy_image_view(self.msaa_color_view, None);
            self.device.destroy_image(self.msaa_color_image, None);
            self.device.free_memory(self.msaa_color_memory, None);
            if let Some(image) = self.frame_copy_image {
                self.device.destroy_image(image, None);
            }
            if let Some(memory) = self.frame_copy_memory {
                self.device.free_memory(memory, None);
            }
            self.release_fullscreen_exclusive();
            self.swapchain_fn.destroy_swapchain(self.swapchain, None);
            for p in self.pipelines.values() {
                self.device.destroy_pipeline(*p, None);
            }
            self.pipelines.clear();
            self.device
                .destroy_pipeline_layout(self.pipeline_layout, None);
            self.device.destroy_render_pass(self.render_pass, None);
            self.device
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.device
                .destroy_descriptor_set_layout(self.descriptor_layout, None);
            self.device.destroy_sampler(self.default_sampler, None);
            self.device.destroy_sampler(self.point_sampler, None);
            self.device.destroy_sampler(self.repeat_sampler, None);
            self.device.destroy_sampler(self.point_repeat_sampler, None);
            for b in &self.vertex_buffers {
                b.destroy(&self.device);
            }
            for b in &self.index_buffers {
                b.destroy(&self.device);
            }
            for b in &self.retired_vertex_buffers {
                b.destroy(&self.device);
            }
            for b in &self.retired_index_buffers {
                b.destroy(&self.device);
            }
            self.upload_buffer.destroy(&self.device);
            for slot in &self.upload_slots {
                self.device.destroy_fence(slot.fence, None);
            }
            self.uniform_buffer.destroy(&self.device);
            for s in &self.image_available {
                self.device.destroy_semaphore(*s, None);
            }
            for s in &self.render_finished {
                self.device.destroy_semaphore(*s, None);
            }
            for f in &self.in_flight {
                self.device.destroy_fence(*f, None);
            }
            self.device.destroy_command_pool(self.command_pool, None);
            self.device.destroy_device(None);
            self.surface_fn.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

/// `VkPastPresentationTimingGOOGLE` (40 bytes) as consumed by retail
/// `0x100229E0` (`vkGetPastPresentationTimingGOOGLE`).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[allow(dead_code)]
struct PastPresentationTimingGoogle {
    present_id: u32,
    _padding: u32,
    desired_present_time_ns: u64,
    actual_present_time_ns: u64,
    earliest_present_time_ns: u64,
    present_margin_ns: u64,
}

/// Retail `0x100229E0` / `0x10022900` present-timing window (GOOGLE display
/// timing path).  Only actual-present timestamps that strictly advance are
/// counted as intervals; every non-zero timestamp contributes a margin sample.
#[derive(Default)]
#[allow(dead_code)]
struct PresentTimingWindow {
    window_start_ns: u64,
    last_actual_ns: u64,
    interval_sum_ns: u64,
    interval_min_ns: u64,
    interval_max_ns: u64,
    interval_count: u32,
    margin_sum_ns: u64,
    margin_count: u32,
    actual_samples: u32,
}

#[allow(dead_code)]
impl PresentTimingWindow {
    fn reset(&mut self, now_ns: u64) {
        *self = Self {
            window_start_ns: now_ns,
            ..Self::default()
        };
    }

    fn record(&mut self, timing: &PastPresentationTimingGoogle) {
        if timing.actual_present_time_ns == 0 {
            return;
        }
        if self.last_actual_ns != 0 && timing.actual_present_time_ns > self.last_actual_ns {
            let delta = timing.actual_present_time_ns - self.last_actual_ns;
            self.interval_sum_ns += delta;
            if self.interval_count == 0 || delta < self.interval_min_ns {
                self.interval_min_ns = delta;
            }
            if self.interval_count == 0 || delta > self.interval_max_ns {
                self.interval_max_ns = delta;
            }
            self.interval_count += 1;
        }
        self.actual_samples += 1;
        self.margin_sum_ns += timing.present_margin_ns;
        self.margin_count += 1;
        self.last_actual_ns = timing.actual_present_time_ns;
    }

    /// Returns the retail `[PRESENT_TIMING] ...` line once the 1 s window has
    /// elapsed (0x100229E0) and resets the window (0x10022900).
    fn maybe_log(&mut self, now_ns: u64, refresh_ns: u64) -> Option<String> {
        if self.window_start_ns == 0 {
            self.window_start_ns = now_ns;
            return None;
        }
        if now_ns.saturating_sub(self.window_start_ns) < 1_000_000_000 {
            return None;
        }
        let line = if self.interval_count != 0 && self.interval_sum_ns != 0 {
            let actual_hz =
                self.interval_count as f64 * 1_000_000_000.0 / self.interval_sum_ns as f64;
            let avg_us = (self.interval_sum_ns / self.interval_count as u64) / 1000;
            let min_us = self.interval_min_ns / 1000;
            let max_us = self.interval_max_ns / 1000;
            let margin_us = if self.margin_count != 0 {
                (self.margin_sum_ns / self.margin_count as u64) / 1000
            } else {
                0
            };
            format!(
                "[PRESENT_TIMING] actualSamples={} actualHz={:.2} interval(us avg/min/max)={}/{}/{} margin(us avg)={} refresh(us)={}",
                self.actual_samples,
                actual_hz,
                avg_us,
                min_us,
                max_us,
                margin_us,
                refresh_ns / 1000
            )
        } else {
            "[PRESENT_TIMING] no completed actual-present timestamps in this window.".to_string()
        };
        self.reset(now_ns);
        Some(line)
    }
}

/// Retail `0x10025DE0` / `0x10022840` present-wait pacing window
/// (`VK_KHR_present_wait` path; unreachable in the default final config
/// because `byte_110CF70C` is forced to 0).
#[derive(Default)]
#[allow(dead_code)]
struct PresentPacingWindow {
    window_start_ns: u64,
    completed: u32,
    timeouts: u32,
    errors: u32,
    wait_sum_ticks: u64,
    wait_min_ticks: u64,
    wait_max_ticks: u64,
}

#[allow(dead_code)]
impl PresentPacingWindow {
    fn record(&mut self, result: i32, start_ticks: u64, end_ticks: u64) {
        match result {
            0 => {
                let delta = end_ticks.saturating_sub(start_ticks);
                self.wait_sum_ticks += delta;
                if self.completed == 0 || delta < self.wait_min_ticks {
                    self.wait_min_ticks = delta;
                }
                if self.completed == 0 || delta > self.wait_max_ticks {
                    self.wait_max_ticks = delta;
                }
                self.completed += 1;
            }
            2 => self.timeouts += 1,
            _ => self.errors += 1,
        }
    }

    /// Returns the retail `[PRESENT_PACING] ...` line once one QPC frequency
    /// (1 s) has elapsed and resets the counters (0x10022840).
    fn maybe_log(&mut self, now_ns: u64, qpc_frequency: u64) -> Option<String> {
        if self.window_start_ns == 0 {
            self.window_start_ns = now_ns;
            return None;
        }
        if qpc_frequency == 0 || now_ns.saturating_sub(self.window_start_ns) < qpc_frequency {
            return None;
        }
        let elapsed_s = (now_ns - self.window_start_ns) as f64 / qpc_frequency as f64;
        let rate = self.completed as f64 / elapsed_s;
        let (avg_us, min_us, max_us) = if self.completed != 0 {
            (
                (self.wait_sum_ticks * 1_000_000 / qpc_frequency) / self.completed as u64,
                self.wait_min_ticks * 1_000_000 / qpc_frequency,
                self.wait_max_ticks * 1_000_000 / qpc_frequency,
            )
        } else {
            (0, 0, 0)
        };
        let line = format!(
            "[PRESENT_PACING] completed={} ({:.2}/s) timeouts={} errors={} wait(us avg/min/max)={}/{}/{}",
            self.completed, rate, self.timeouts, self.errors, avg_us, min_us, max_us
        );
        *self = Self {
            window_start_ns: now_ns,
            ..Self::default()
        };
        Some(line)
    }
}

// End of the Vulkan backend.

#[cfg(test)]
mod tests {
    use super::{
        alternate_present_mode, choose_present_mode, desired_swapchain_images,
        overlay_composite_layers, overlay_layer_pass_mode, plan_overlay_completion,
        retail_anisotropy_level, retail_mip_levels, retail_msaa_samples, OverlayFrameState,
        OverlayLayerPassMode, PastPresentationTimingGoogle, PresentPacingWindow,
        PresentTimingWindow, RenderPassPhase,
    };
    use ash::vk;

    #[test]
    fn mip_policy_matches_retail_sub_1002c1c0() {
        assert_eq!(retail_mip_levels(1, 1), 1);
        assert_eq!(retail_mip_levels(64, 64), 1);
        assert_eq!(retail_mip_levels(32, 256), 1);
        assert_eq!(retail_mip_levels(256, 32), 1);
        assert_eq!(retail_mip_levels(128, 128), 8);
        assert_eq!(retail_mip_levels(256, 256), 9);
        assert_eq!(retail_mip_levels(256, 128), 9);
        assert_eq!(retail_mip_levels(512, 512), 10);
    }

    #[test]
    fn present_mode_and_image_count_match_retail_100249e0() {
        let all = [
            vk::PresentModeKHR::FIFO,
            vk::PresentModeKHR::MAILBOX,
            vk::PresentModeKHR::IMMEDIATE,
        ];
        assert_eq!(
            choose_present_mode(&all, false).as_raw(),
            vk::PresentModeKHR::FIFO.as_raw()
        );
        assert_eq!(
            choose_present_mode(&all, true).as_raw(),
            vk::PresentModeKHR::MAILBOX.as_raw()
        );
        assert_eq!(
            choose_present_mode(
                &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::IMMEDIATE],
                true
            )
            .as_raw(),
            vk::PresentModeKHR::IMMEDIATE.as_raw()
        );
        assert_eq!(
            choose_present_mode(&[vk::PresentModeKHR::FIFO], true).as_raw(),
            vk::PresentModeKHR::FIFO.as_raw()
        );
        // FSE alternate retry: MAILBOX <-> IMMEDIATE when both are present.
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::MAILBOX, &all).map(|m| m.as_raw()),
            Some(vk::PresentModeKHR::IMMEDIATE.as_raw())
        );
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::IMMEDIATE, &all).map(|m| m.as_raw()),
            Some(vk::PresentModeKHR::MAILBOX.as_raw())
        );
        assert_eq!(
            alternate_present_mode(vk::PresentModeKHR::FIFO, &all).map(|m| m.as_raw()),
            None
        );
        assert_eq!(
            alternate_present_mode(
                vk::PresentModeKHR::MAILBOX,
                &[vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX]
            )
            .map(|m| m.as_raw()),
            None
        );
        let mut caps = vk::SurfaceCapabilitiesKHR::default();
        caps.min_image_count = 2;
        caps.max_image_count = 8;
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::MAILBOX, false),
            3
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::MAILBOX, true),
            4
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, false),
            2
        );
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, true),
            3
        );
        caps.min_image_count = 4;
        caps.max_image_count = 3;
        assert_eq!(
            desired_swapchain_images(&caps, vk::PresentModeKHR::FIFO, true),
            3
        );
    }

    #[test]
    fn quality_config_matches_retail_1002cf10_and_100238b0() {
        assert_eq!(retail_msaa_samples(0), 1);
        assert_eq!(retail_msaa_samples(1), 2);
        assert_eq!(retail_msaa_samples(2), 4);
        assert_eq!(retail_msaa_samples(3), 8);
        assert_eq!(retail_msaa_samples(8), 8);
        assert_eq!(retail_anisotropy_level(0), 0);
        assert_eq!(retail_anisotropy_level(1), 1);
        assert_eq!(retail_anisotropy_level(2), 2);
        assert_eq!(retail_anisotropy_level(3), 3);
        assert_eq!(retail_anisotropy_level(4), 4);
        assert_eq!(retail_anisotropy_level(16), 4);
        assert_eq!(retail_anisotropy_level(-1), 0);
    }

    #[test]
    fn overlay_layer_clear_load_selection_matches_retail_1002e030() {
        assert_eq!(overlay_layer_pass_mode(false), OverlayLayerPassMode::Clear);
        assert_eq!(overlay_layer_pass_mode(true), OverlayLayerPassMode::Load);

        let mut state = OverlayFrameState::default();
        // First entry into each layer in a frame clears; re-entry loads.
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Clear);
        assert!(state.active);
        assert_eq!(state.current_layer, 2);
        assert!(!state.layer1_used);
        assert_eq!(state.enter_layer(1), OverlayLayerPassMode::Clear);
        assert!(state.layer1_used);
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Load);
        assert_eq!(state.enter_layer(1), OverlayLayerPassMode::Load);
        state.finish_composite();
        assert!(!state.active);
        assert_eq!(state.current_layer, 0);
        assert!(!state.layer1_used);
        state.reset();
        assert_eq!(state.enter_layer(2), OverlayLayerPassMode::Clear);
    }

    #[test]
    fn overlay_composite_order_and_empty_composite_state_machine() {
        assert_eq!(overlay_composite_layers(true), &[1, 2]);
        assert_eq!(overlay_composite_layers(false), &[2]);

        // Main pass without overlay: close it and run an empty composite pass
        // (no layer draws) solely to reach PRESENT_SRC_KHR; content unchanged.
        let main = plan_overlay_completion(RenderPassPhase::Main, false);
        assert!(main.end_open_pass);
        assert!(main.run_composite_pass);
        assert!(!main.draw_layers);
        assert!(!main.draw_layer1);

        // Overlay pass: layer 2 always, layer 1 only when used and first.
        let layer2_only = plan_overlay_completion(RenderPassPhase::Overlay(2), false);
        assert!(layer2_only.end_open_pass);
        assert!(layer2_only.run_composite_pass);
        assert!(layer2_only.draw_layers);
        assert!(!layer2_only.draw_layer1);

        let both = plan_overlay_completion(RenderPassPhase::Overlay(2), true);
        assert!(both.draw_layers);
        assert!(both.draw_layer1);

        // Already closed (composite_overlay ran before end_frame) is a no-op.
        let closed = plan_overlay_completion(RenderPassPhase::Closed, false);
        assert!(!closed.end_open_pass);
        assert!(!closed.run_composite_pass);
        assert!(!closed.draw_layers);

        // An open composite pass is only closed, never re-created.
        let composite = plan_overlay_completion(RenderPassPhase::Composite, false);
        assert!(composite.end_open_pass);
        assert!(!composite.run_composite_pass);
        assert!(!composite.draw_layers);
    }

    #[test]
    fn present_timing_window_matches_retail_100229e0() {
        assert_eq!(size_of::<PastPresentationTimingGoogle>(), 40);
        let mut window = PresentTimingWindow::default();
        window.reset(1_000);
        let mut t = PastPresentationTimingGoogle::default();
        // Zero actual timestamps are ignored completely.
        window.record(&t);
        assert_eq!(window.actual_samples, 0);
        t.actual_present_time_ns = 100_000_000;
        t.present_margin_ns = 1_000_000;
        window.record(&t);
        assert_eq!(window.interval_count, 0);
        assert_eq!(window.actual_samples, 1);
        t.actual_present_time_ns = 116_666_667;
        t.present_margin_ns = 2_000_000;
        window.record(&t);
        t.actual_present_time_ns = 133_333_334;
        t.present_margin_ns = 3_000_000;
        window.record(&t);
        // Non-advancing timestamp still counts a margin sample but no interval.
        t.actual_present_time_ns = 133_333_334;
        t.present_margin_ns = 4_000_000;
        window.record(&t);
        assert_eq!(window.interval_count, 2);
        assert_eq!(window.actual_samples, 4);
        assert_eq!(window.margin_count, 4);
        // Less than 1 s: no log yet.
        assert!(window.maybe_log(999_999_999, 16_666_667).is_none());
        let line = window
            .maybe_log(1_000_001_000, 16_666_667)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_TIMING] actualSamples=4 actualHz=60.00 interval(us avg/min/max)=16666/16666/16666 margin(us avg)=2500 refresh(us)=16666"
        );
        // Window reset: last timestamp is cleared, so the next sample has no
        // interval until a second timestamp arrives.
        let mut fresh = PastPresentationTimingGoogle::default();
        fresh.actual_present_time_ns = 200_000_000;
        window.record(&fresh);
        assert_eq!(window.interval_count, 0);
        assert_eq!(window.actual_samples, 1);

        // No interval samples: retail prints the dedicated no-completed line.
        let mut empty = PresentTimingWindow::default();
        empty.reset(0);
        empty.window_start_ns = 1;
        let line = empty
            .maybe_log(1_000_000_001, 16_666_667)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_TIMING] no completed actual-present timestamps in this window."
        );
    }

    #[test]
    fn present_pacing_window_matches_retail_10025de0() {
        let mut pacing = PresentPacingWindow::default();
        pacing.window_start_ns = 1_000;
        pacing.record(0, 100_000, 150_000);
        pacing.record(0, 150_000, 250_000);
        pacing.record(2, 0, 0);
        pacing.record(-1, 0, 0);
        assert!(pacing.maybe_log(9_999_999, 10_000_000).is_none());
        let line = pacing
            .maybe_log(10_001_000, 10_000_000)
            .expect("1 s window");
        assert_eq!(
            line,
            "[PRESENT_PACING] completed=2 (2.00/s) timeouts=1 errors=1 wait(us avg/min/max)=7500/5000/10000"
        );
        // Counters reset after the log.
        assert_eq!(pacing.completed, 0);
        assert_eq!(pacing.timeouts, 0);
        assert_eq!(pacing.errors, 0);
    }
}
