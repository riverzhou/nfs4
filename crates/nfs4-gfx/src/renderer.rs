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
}
use ash::vk;

use crate::thrash::Rvx;

static DRAWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

const MAX_FRAMES_IN_FLIGHT: usize = 2;
const VERTEX_BUFFER_SIZE: u64 = 32 * 1024 * 1024;
const INDEX_BUFFER_SIZE: u64 = 8 * 1024 * 1024;
/// 48 bytes: viewport.xy + pad + tint.rgba + params.xyzw (x = depth bias), delivered through a dynamically
/// offset uniform buffer (WGSL has no push-constant address space).
const UNIFORM_DATA_SIZE: u64 = 96;

/// Highest visual standard: 4x MSAA on the scene pass.
const MSAA_SAMPLES: vk::SampleCountFlags = vk::SampleCountFlags::TYPE_4;

static ANISOTROPY_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
// The HUD alone issues a draw per label, tick and glyph run, and the scene over a
// thousand batches; 4096 was exhausted and later draws - the bottom half of the
// position list among them - were silently dropped every frame.
const MAX_DRAWS_PER_FRAME: u32 = 16384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

struct Texture {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    descriptor: vk::DescriptorSet,
    width: u32,
    height: u32,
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
        .ok_or_else(|| anyhow!("no suitable Vulkan memory type"))?;
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(req.size)
        .memory_type_index(idx);
    Ok(unsafe { device.allocate_memory(&info, None) }?)
}

/// One queued texture upload; recorded at the start of the next frame.
struct PendingUpload {
    image: vk::Image,
    offset: u64,
    width: u32,
    height: u32,
    first_use: bool,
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
    swapchain_images: Vec<vk::Image>,
    swapchain_views: Vec<vk::ImageView>,
    pub format: vk::Format,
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
    /// Batched texture uploads: one command buffer + one submit per batch
    /// instead of a full queue sync per texture (race loading did thousands).
    pending_uploads: Vec<PendingUpload>,
    uploaded_images: std::collections::HashSet<vk::Image>,
    upload_buffer: Buffer,
    upload_cursor: u64,
    descriptor_pool: vk::DescriptorPool,
    descriptor_layout: vk::DescriptorSetLayout,
    uniform_buffer: Buffer,
    uniform_cursor: u64,
    uniform_stride: u64,
    default_sampler: vk::Sampler,
    point_sampler: vk::Sampler,
    wrap_sampler: vk::Sampler,
    use_wrap: bool,
    wrap_descriptors: std::collections::HashMap<u32, vk::DescriptorSet>,
    /// Lazily created descriptor sets that bind `point_sampler`.
    point_descriptors: std::collections::HashMap<u32, vk::DescriptorSet>,
    use_point: bool,
    textures: Vec<Texture>,
    white_texture: TextureId,
    pub clear_color: [f32; 4],
    pub draw_calls: u32,
    pub triangles: u32,
    recreate: bool,
    current_pipeline: Option<bool>,
    min_image_count: u32,
    current_image: usize,
    capture_path: Option<PathBuf>,
    readback: bool,
    last_frame: Vec<u8>,
    last_frame_size: (u32, u32),
    scissor: Option<vk::Rect2D>,
    logical: vk::Rect2D,
    viewport_dirty: bool,
    /// Retail `RaceWidescreenMode=2`: HUD/2D draws are fitted into a 4:3 area so
    /// the wide screen expands the world instead of stretching the UI
    /// (sub_100299E0 + sub_10029A90 + sub_10029DA0).
    hud_fit: bool,
    hor_plus: bool,
    ui_viewport: bool,
    /// Whether `begin_frame` clears the colour/depth attachments.
    clear_enabled: bool,
    /// Snapshot of a frame the game wants kept on screen (the load-slide card).
    freeze_tex: Option<TextureId>,
    freeze_request: bool,
    freeze_auto: bool,
    freeze_best: u32,
    freeze_attempts: u32,
    freeze_ready: bool,
    last_present: Option<std::time::Instant>,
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

/// `Performance/MailboxPresentation` from vulkan.ini: retail only switches to
/// MAILBOX when the user asks for it.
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

        // Retail defaults to FIFO ("Presentation mode: FIFO") and only uses
        // MAILBOX when Performance/MailboxPresentation=1.  The preference is
        // set by the host before the swapchain is created.
        let want_mailbox = present_mode_preference();
        let present_mode = if want_mailbox && present_modes.contains(&vk::PresentModeKHR::MAILBOX) {
            vk::PresentModeKHR::MAILBOX
        } else if present_modes.contains(&vk::PresentModeKHR::FIFO) {
            vk::PresentModeKHR::FIFO
        } else {
            present_modes
                .first()
                .copied()
                .unwrap_or(vk::PresentModeKHR::FIFO)
        };

        let extent = choose_extent(&surface_caps, width, height);
        // Retail: "[TRIPLE_BUFFER] minImages=2 requestedImages=3"; with the option
        // off it stays at the surface minimum, with it on we ask for 3.
        let min_image_count = if triple_buffer_enabled() {
            (surface_caps.min_image_count + 1).max(3)
        } else {
            surface_caps.min_image_count.max(2)
        };
        log::info!(
            "TRIPLE_BUFFER enabled={} minImages={} requestedImages={}",
            triple_buffer_enabled() as u8,
            surface_caps.min_image_count,
            min_image_count
        );

        let swapchain_fn = ash::khr::swapchain::Device::new(&instance, &device);
        let (swapchain, swapchain_images) = create_swapchain(
            &swapchain_fn,
            &surface_caps,
            surface,
            min_image_count,
            format.format,
            present_mode,
            extent,
        )?;
        let swapchain_views = create_image_views(&device, &swapchain_images, format.format)?;

        let depth_format = pick_depth_format(&instance, physical);
        // The depth attachment must use the SAME sample count as the render pass
        // and the MSAA colour target; using a fixed constant here is what made
        // 8x MSAA crash on the NVIDIA driver.
        let sample_count = pick_sample_count(&instance, physical);
        log::info!("MSAA samples: {}", sample_count.as_raw());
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

        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let mut image_available = Vec::new();
        let mut render_finished = Vec::new();
        let mut in_flight = Vec::new();
        for _ in 0..MAX_FRAMES_IN_FLIGHT {
            image_available.push(device.create_semaphore(&semaphore_info, None)?);
            render_finished.push(device.create_semaphore(&semaphore_info, None)?);
            in_flight.push(device.create_fence(&fence_info, None)?);
        }

        let anisotropy = ANISOTROPY_ENABLED.load(std::sync::atomic::Ordering::Relaxed);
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
            .max_anisotropy(if anisotropy {
                // Highest visual standard: use the device's maximum anisotropy.
                limits.max_sampler_anisotropy
            } else {
                1.0
            })
            .mip_lod_bias(
                std::env::var("NFS4_MIP_BIAS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.0),
            )
            .min_lod(0.0)
            .max_lod(12.0);
        let default_sampler = device.create_sampler(&sampler_info, None)?;
        // Nearest-neighbour sampler for HUD art: the retail HUD sprites are tiny
        // (e.g. 61x38) and are upscaled with point sampling, giving the blocky
        // look the reference screenshots show.
        // Tiled textures (state 13 == 1, e.g. the minimap grid) need REPEAT
        // addressing; retail keeps two sampler variants selected by that state
        // (sub_100337D0 indexes 8*(state != 1) into the sampler table).
        let wrap_sampler = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .anisotropy_enable(anisotropy)
                .max_anisotropy(if anisotropy {
                    limits.max_sampler_anisotropy
                } else {
                    1.0
                }),
            None,
        )?;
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
            flags: 2,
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
            swapchain_views,
            format: format.format,
            extent,
            render_pass,
            pipeline_layout,
            pipelines,
            view_key: crate::thrash::ViewStateKey {
                depth: true,
                zwrite: true,
                cull: 0,
                blend: 1,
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
            pending_uploads: Vec::new(),
            uploaded_images: std::collections::HashSet::new(),
            upload_buffer,
            upload_cursor: 0,
            descriptor_pool,
            descriptor_layout,
            uniform_buffer,
            uniform_cursor: 0,
            uniform_stride,
            default_sampler,
            point_sampler,
            wrap_sampler,
            use_wrap: false,
            wrap_descriptors: std::collections::HashMap::new(),
            point_descriptors: std::collections::HashMap::new(),
            use_point: false,
            textures: Vec::new(),
            white_texture: TextureId(u32::MAX),
            clear_color: [0.0, 0.0, 0.0, 1.0],
            draw_calls: 0,
            triangles: 0,
            recreate: false,
            current_pipeline: None,
            min_image_count,
            current_image: 0,
            capture_path: None,
            readback: false,
            last_frame: Vec::new(),
            last_frame_size: (0, 0),
            scissor: None,
            viewport_dirty: true,
            hud_fit: false,
            hor_plus: false,
            ui_viewport: false,
            clear_enabled: true,
            freeze_tex: None,
            freeze_request: false,
            freeze_auto: false,
            freeze_best: 0,
            freeze_attempts: 0,
            freeze_ready: false,
            last_present: None,
            logical: vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            },
            window_size: (width, height),
            _extensions: extension_names,
        };

        let white = [255u8, 255, 255, 255];
        renderer.white_texture = renderer.create_texture(1, 1, &white)?;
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
        unsafe {
            // Retail generates a full mip chain (its log reports "mips=9" for a
            // 256x256 upload), so keep the blit chain here as well.
            let levels = 32 - width.max(height).leading_zeros();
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
        let size = rgba.len() as u64;
        if size > self.upload_buffer.size {
            return Err(anyhow!("texture too large for the upload staging buffer"));
        }
        if self.upload_cursor + size > self.upload_buffer.size {
            // The ring is reused only after the frame that consumed it finished,
            // which begin_frame's fence wait guarantees.
            self.upload_cursor = 0;
        }
        let offset = self.upload_cursor;
        std::ptr::copy_nonoverlapping(
            rgba.as_ptr(),
            self.upload_buffer.mapped.add(offset as usize),
            rgba.len(),
        );
        self.upload_cursor += size;
        let first_use = !self.uploaded_images.contains(&image);
        if first_use {
            self.uploaded_images.insert(image);
        }
        let _ = from_layout;
        self.pending_uploads.push(PendingUpload {
            image,
            offset,
            width,
            height,
            first_use,
        });
        Ok(())
    }

    /// Record every queued upload into `cb`; must run before the render pass.
    unsafe fn record_pending_uploads(&mut self, cb: vk::CommandBuffer) -> Result<()> {
        if self.pending_uploads.is_empty() {
            return Ok(());
        }
        let jobs = std::mem::take(&mut self.pending_uploads);
        for job in jobs {
            let range = vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .level_count(1)
                .layer_count(1);
            transition_image(
                &self.device,
                cb,
                job.image,
                if job.first_use {
                    vk::ImageLayout::UNDEFINED
                } else {
                    vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
                },
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                range,
            );
            let region = vk::BufferImageCopy::default()
                .buffer_offset(job.offset)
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
                    width: job.width,
                    height: job.height,
                    depth: 1,
                });
            self.device.cmd_copy_buffer_to_image(
                cb,
                self.upload_buffer.buffer,
                job.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
            let levels = 32 - job.width.max(job.height).leading_zeros();
            transition_range(
                &self.device,
                cb,
                job.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                0,
                1,
            );
            let mut mip = 1u32;
            while mip < levels {
                transition_range(
                    &self.device,
                    cb,
                    job.image,
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    mip,
                    1,
                );
                let sw = (job.width >> (mip - 1)).max(1) as i32;
                let sh = (job.height >> (mip - 1)).max(1) as i32;
                let dw = (job.width >> mip).max(1) as i32;
                let dh = (job.height >> mip).max(1) as i32;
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
                self.device.cmd_blit_image(
                    cb,
                    job.image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    job.image,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &[blit],
                    vk::Filter::LINEAR,
                );
                transition_range(
                    &self.device,
                    cb,
                    job.image,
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
            transition_image(
                &self.device,
                cb,
                job.image,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                all_levels,
            );
        }
        Ok(())
    }

    /// Submit every texture upload recorded so far.  Called before the first
    /// draw that could sample them and at frame boundaries.

    pub fn texture_size(&self, id: TextureId) -> Option<(u32, u32)> {
        self.textures
            .get(id.0 as usize)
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
                .ok_or_else(|| anyhow!("invalid texture handle"))?;
            (tex.width, tex.height, tex.image)
        };
        if x + width > tw || y + height > th || width == 0 || height == 0 {
            return Err(anyhow!("texture rect out of bounds"));
        }
        let bytes = width as u64 * height as u64 * 4;
        if rgba.len() as u64 != bytes {
            return Err(anyhow!("texture rect data size mismatch"));
        }
        unsafe {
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
            transition_image(
                &self.device,
                cb,
                image,
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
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
            transition_image(
                &self.device,
                cb,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                range,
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

    /// GPU fog: mode 0 off, 1 linear, 2 exp, 3 exp2 (see shader).
    /// Retail `[0x4B] FOG_DEPTH_NEAR` / `[0x4C] FOG_DEPTH_FAR`.
    pub fn set_fog_depth(&mut self, near: f32, far: f32) {
        self.fog_depth_near = near;
        self.fog_depth_far = far;
    }

    pub fn set_fog(&mut self, mode: u32, density: f32, near: f32, far: f32, color: [f32; 3]) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
        // Retail takes near/far verbatim: a degenerate range (far <= near)
        // simply disables linear fog instead of clamping to a narrow band.
        self.fog_near = near;
        self.fog_far = far;
        self.fog_color = color;
    }

    /// Select the state-derived pipeline (vulkana d/z/c/b key).
    /// Opt-in Hor+ world squeeze (experimental; see draw_range).
    pub fn set_hor_plus(&mut self, enabled: bool) {
        self.hor_plus = enabled;
    }

    /// Enable retail's HUD 4:3 fitting (race widescreen).
    pub fn set_hud_fit(&mut self, enabled: bool) {
        self.hud_fit = enabled;
        self.viewport_dirty = true;
    }

    /// The 4:3 area the HUD is fitted into, inside the logical rect.
    fn hud_rect(&self) -> vk::Rect2D {
        let l = self.logical;
        let (lw, lh) = (l.extent.width.max(1), l.extent.height.max(1));
        // Retail: fit only when the surface is wider than 4:3.
        if (lw as u64) * 3 <= (lh as u64) * 4 {
            return l;
        }
        let w = (lh as f32 * 4.0 / 3.0).round() as u32;
        let w = w.min(lw);
        vk::Rect2D {
            offset: vk::Offset2D {
                x: l.offset.x + ((lw - w) / 2) as i32,
                y: l.offset.y,
            },
            extent: vk::Extent2D {
                width: w,
                height: lh,
            },
        }
    }

    pub fn set_view_key(&mut self, key: crate::thrash::ViewStateKey) {
        self.view_key = key;
    }

    /// Gamma exponent for subsequent draws (THRASH state 46; 1.0 = off).
    pub fn set_gamma(&mut self, gamma: f32) {
        self.gamma = gamma.clamp(0.1, 4.0);
    }

    /// Alpha test (THRASH states 36/64 + reference); func 0 disables it.
    /// Retail fragment flags (bit 1 alpha test, bit 2 perspective UV,
    /// bit 0 colour key, bit 3 specular, bit 4 opaque, bit 5 discard alpha 0).
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags;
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
    pub fn set_freeze_auto(&mut self, enabled: bool) {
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

    pub fn begin_frame(&mut self) -> Result<bool> {
        unsafe {
            let fence = self.in_flight[self.frame];
            // Bounded wait: a stalled GPU or a lost device must not freeze the
            // game's thread forever.
            match self.device.wait_for_fences(&[fence], true, 2_000_000_000) {
                Ok(()) => {}
                Err(vk::Result::TIMEOUT) => {
                    log::warn!("fence wait timed out; skipping frame");
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            }

            let acquire = self.swapchain_fn.acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available[self.frame],
                vk::Fence::null(),
            );
            let image_index = match acquire {
                Ok((idx, _suboptimal)) => idx,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain()?;
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            };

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
            if let Err(e) = self.record_pending_uploads(cb) {
                log::warn!("texture uploads dropped: {e:#}");
                self.pending_uploads.clear();
            }
            self.device
                .cmd_begin_render_pass(cb, &rp, vk::SubpassContents::INLINE);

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
        let buffer = &self.vertex_buffers[self.frame];
        if self.vertex_cursor + bytes.len() as u64 > buffer.size {
            // Never fall back to offset 0: that draws stale vertices from the
            // start of the frame buffer and shows up as stray triangles.
            log::warn!("THRASH vertex buffer exhausted; dropping draw");
            return None;
        }
        let first = (self.vertex_cursor / size_of::<Rvx>() as u64) as u32;
        unsafe {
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
        let buffer = &self.index_buffers[self.frame];
        if self.index_cursor + bytes.len() as u64 > buffer.size {
            log::warn!("THRASH index buffer exhausted; dropping draw");
            return None;
        }
        let first = (self.index_cursor / size_of::<u32>() as u64) as u32;
        unsafe {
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
        if std::env::var("NFS4_DRAW_COUNT").is_ok() {
            DRAWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            log::trace!("draw_range: pipeline");
            let key = if ui {
                crate::thrash::ViewStateKey {
                    depth: false,
                    zwrite: false,
                    cull: 0,
                    blend: 1,
                }
            } else {
                self.view_key
            };
            let fallback = crate::thrash::ViewStateKey {
                depth: true,
                zwrite: true,
                cull: 0,
                blend: 1,
            };
            let p = *self
                .pipelines
                .get(&key)
                .unwrap_or_else(|| &self.pipelines[&fallback]);
            self.device
                .cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, p);
            let tex = self
                .textures
                .get(texture.0 as usize)
                .unwrap_or_else(|| &self.textures[self.white_texture.0 as usize]);
            if self.uniform_cursor + self.uniform_stride > self.uniform_buffer.size {
                log::warn!("THRASH uniform ring exhausted; dropping draw");
                return Ok(());
            }
            let mut data = [0u8; UNIFORM_DATA_SIZE as usize];
            data[0..4].copy_from_slice(&(self.logical.extent.width as f32).to_le_bytes());
            data[4..8].copy_from_slice(&(self.logical.extent.height as f32).to_le_bytes());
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
            // Hor+ factor for the world layer (see the vertex shader).
            let lw = self.logical.extent.width.max(1) as f64;
            let lh = self.logical.extent.height.max(1) as f64;
            let wide = lw * 3.0 > lh * 4.0;
            let hor_plus = if wide && !ui {
                (lh * 4.0 / (lw * 3.0)) as f32
            } else {
                1.0
            };
            let mut flags = self.flags;
            if wide && !ui {
                flags |= 64;
            } else {
                flags &= !64;
            }
            data[80..84].copy_from_slice(&flags.to_le_bytes());
            data[84..88].copy_from_slice(&hor_plus.to_le_bytes());
            data[88..92].copy_from_slice(&self.fog_depth_near.to_le_bytes());
            data[92..96].copy_from_slice(&self.fog_depth_far.to_le_bytes());
            std::ptr::copy_nonoverlapping(
                data.as_ptr(),
                self.uniform_buffer.mapped.add(self.uniform_cursor as usize),
                data.len(),
            );
            let dynamic_offset = self.uniform_cursor as u32;
            log::trace!("draw_range: descriptor offset {dynamic_offset}");
            let descriptor = if self.use_point {
                self.point_descriptor(texture)?
            } else if self.use_wrap {
                self.wrap_descriptor(texture)?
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
            let want_ui = ui && self.hud_fit;
            if self.viewport_dirty || want_ui != self.ui_viewport {
                let rect = if want_ui {
                    self.hud_rect()
                } else {
                    self.logical
                };
                let vp = vk::Viewport {
                    x: rect.offset.x as f32,
                    y: rect.offset.y as f32,
                    width: rect.extent.width as f32,
                    height: rect.extent.height as f32,
                    min_depth: 0.0,
                    max_depth: 1.0,
                };
                self.device.cmd_set_viewport(cb, 0, &[vp]);
                self.device.cmd_set_scissor(cb, 0, &[rect]);
                self.viewport_dirty = false;
                self.ui_viewport = want_ui;
            } else if let Some(rect) = self.scissor {
                self.device.cmd_set_scissor(cb, 0, &[rect]);
            } else {
                self.device.cmd_set_scissor(cb, 0, &[self.logical]);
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
    /// Select the REPEAT sampler (retail THRASH state 13 == 1).
    pub fn set_wrap_mode(&mut self, on: bool) {
        self.use_wrap = on;
    }

    pub fn set_point_filter(&mut self, on: bool) {
        self.use_point = on;
    }

    /// Descriptor for `texture` using the point sampler (created on demand).
    fn point_descriptor(&mut self, id: TextureId) -> Result<vk::DescriptorSet> {
        if let Some(d) = self.point_descriptors.get(&id.0) {
            return Ok(*d);
        }
        let tex = &self.textures[id.0 as usize];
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

    fn wrap_descriptor(&mut self, id: TextureId) -> Result<vk::DescriptorSet> {
        if let Some(d) = self.wrap_descriptors.get(&id.0) {
            return Ok(*d);
        }
        let tex = &self.textures[id.0 as usize];
        let set_layouts = [self.descriptor_layout];
        let set_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);
        let descriptor = unsafe { self.device.allocate_descriptor_sets(&set_info) }?[0];
        let image_info = [vk::DescriptorImageInfo::default()
            .image_view(tex.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(self.wrap_sampler)];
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
        self.wrap_descriptors.insert(id.0, descriptor);
        Ok(descriptor)
    }

    pub fn end_frame(&mut self) -> Result<()> {
        if std::env::var("NFS4_DRAW_COUNT").is_ok() {
            let n = DRAWS.swap(0, std::sync::atomic::Ordering::Relaxed);
            log::info!("draws this frame: {n}");
        }
        unsafe {
            let cb = self.command_buffers[self.frame];
            self.device.cmd_end_render_pass(cb);

            // Optional frame capture: copy the presented image into a host
            // visible buffer before handing it to the presentation engine.
            let mut capture = None;
            let want_freeze = self.freeze_request
                || (self.freeze_auto
                    && self.freeze_attempts < 3
                    && self.draw_calls > self.freeze_best
                    && self.draw_calls > 8);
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
                }
            }
            let want_capture = self.capture_path.is_some() || self.readback;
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
            let signal_semaphores = [self.render_finished[self.frame]];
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

            if let Some(fps) = Some(frame_limit_fps()).filter(|f| *f > 0) {
                let budget = std::time::Duration::from_micros(1_000_000 / fps as u64);
                if let Some(last) = self.last_present {
                    let elapsed = last.elapsed();
                    if elapsed < budget {
                        std::thread::sleep(budget - elapsed);
                    }
                }
                self.last_present = Some(std::time::Instant::now());
            }
            let present = self.swapchain_fn.queue_present(
                self.queue,
                &vk::PresentInfoKHR::default()
                    .wait_semaphores(&signal_semaphores)
                    .swapchains(&[self.swapchain])
                    .image_indices(&[self.current_image as u32]),
            );
            match present {
                Ok(false) => {}
                Ok(true) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain()?;
                }
                Err(e) => return Err(e.into()),
            }
            self.frame = (self.frame + 1) % MAX_FRAMES_IN_FLIGHT;
            self.frame_index += 1;
            if self.recreate {
                self.recreate_swapchain()?;
                self.recreate = false;
            }
        }
        Ok(())
    }

    pub fn extent(&self) -> vk::Extent2D {
        self.extent
    }

    /// Ask for the next presented frame to be written as a PNG.
    pub fn request_capture(&mut self, path: impl Into<PathBuf>) {
        self.capture_path = Some(path.into());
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

    unsafe fn recreate_swapchain(&mut self) -> Result<()> {
        let (w, h) = self.window_size;
        if w == 0 || h == 0 {
            return Ok(());
        }
        self.device.device_wait_idle()?;
        for fb in self.framebuffers.drain(..) {
            self.device.destroy_framebuffer(fb, None);
        }
        for view in self.swapchain_views.drain(..) {
            self.device.destroy_image_view(view, None);
        }
        self.swapchain_fn.destroy_swapchain(self.swapchain, None);
        self.device.destroy_image_view(self.depth_view, None);
        self.device.destroy_image(self.depth_image, None);
        self.device.free_memory(self.depth_memory, None);

        let caps = self
            .surface_fn
            .get_physical_device_surface_capabilities(self.physical, self.surface)?;
        let extent = choose_extent(&caps, w, h);
        let (swapchain, images) = create_swapchain(
            &self.swapchain_fn,
            &caps,
            self.surface,
            self.min_image_count,
            self.format,
            vk::PresentModeKHR::FIFO,
            extent,
        )?;
        self.swapchain = swapchain;
        self.swapchain_images = images;
        self.extent = extent;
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
        log::info!("swapchain recreated: {}x{}", extent.width, extent.height);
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
) -> Result<(vk::SwapchainKHR, Vec<vk::Image>)> {
    let info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(min_image_count)
        .image_format(format)
        .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(caps.current_transform)
        .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(vk::SwapchainKHR::null());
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

/// Highest MSAA the device supports, capped at 8x.
fn pick_sample_count(
    instance: &ash::Instance,
    physical: vk::PhysicalDevice,
) -> vk::SampleCountFlags {
    let props = unsafe { instance.get_physical_device_properties(physical) };
    let counts = props.limits.framebuffer_color_sample_counts;
    // Retail renders with 8x MSAA ("[LOAD_SLIDE][PASS ...] msaa=8"); the earlier
    // crash was a depth-image sample-count mismatch, not the format itself.
    for c in [
        vk::SampleCountFlags::TYPE_8,
        vk::SampleCountFlags::TYPE_4,
        vk::SampleCountFlags::TYPE_2,
    ] {
        if counts.contains(c) {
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
        device.bind_image_memory(image, memory, 0)?;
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
        let view = device.create_image_view(&view_info, None)?;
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
        device.bind_image_memory(image, memory, 0)?;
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
        let view = device.create_image_view(&view_info, None)?;
        Ok((image, memory, view))
    }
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
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR),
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
            // Factor sets match retail's four presets (see sub_1002F820's
            // pipeline variants / xmmword_1007D900..980).
            let (src, dst, srca, dsta) = match key.blend {
                2 => (
                    vk::BlendFactor::SRC_ALPHA,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                    vk::BlendFactor::ONE,
                ),
                3 => (
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
                ),
                4 => (
                    vk::BlendFactor::DST_COLOR,
                    vk::BlendFactor::ZERO,
                    vk::BlendFactor::DST_ALPHA,
                    vk::BlendFactor::ZERO,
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
            let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(key.depth)
                .depth_write_enable(key.zwrite)
                .depth_compare_op(if key.depth {
                    vk::CompareOp::LESS_OR_EQUAL
                } else {
                    vk::CompareOp::ALWAYS
                })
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
                        let key = ViewStateKey {
                            depth,
                            zwrite,
                            cull,
                            blend,
                        };
                        map.insert(key, make(key)?);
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
        .src_access_mask(vk::AccessFlags::TRANSFER_READ)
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
            for t in &self.textures {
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
            for b in &self.vertex_buffers {
                b.destroy(&self.device);
            }
            for b in &self.index_buffers {
                b.destroy(&self.device);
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

// End of the Vulkan backend.
