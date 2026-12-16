//! Headless replay of the reconstructed `ready1` frame.
//!
//! Input: `manifest.json` produced by `tools/frame_recon/build_manifest.py`.
//! The manifest is the exact captured command stream restricted to the main
//! render pass, plus the extracted 40-byte vertex ring, textures and the
//! own WGSL shader (compiled offline by build.rs).  Nothing here knows about
//! NFS4 or FRD; this is a generic "replay a recorded Vulkan frame" tool.

#![allow(dead_code)]

use std::path::PathBuf;
use std::ptr;

use anyhow::{anyhow, Context, Result};
use ash::{vk, Device, Entry, Instance};
use clap::Parser;
use serde::Deserialize;

#[derive(Parser, Debug)]
#[command(about = "Replay the reconstructed ready1 Vulkan frame headlessly")]
struct Args {
    #[arg(long, default_value = "build/frame/ready1/manifest.json")]
    manifest: PathBuf,
    #[arg(long)]
    out: Option<PathBuf>,
    #[arg(long, default_value_t = 0, help = "stop after N draws (0 = all)")]
    max_draws: u32,
    #[arg(long, default_value_t = false)]
    validation: bool,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    width: u32,
    height: u32,
    vertices: String,
    vertex_count: usize,
    stride: u64,
    clear: [f32; 4],
    depth_clear: f32,
    images: Vec<ImageDef>,
    sets: Vec<SetDef>,
    pipelines: Vec<PipelineDef>,
    samplers: Vec<SamplerDef>,
    push: Vec<PushDef>,
    #[serde(default)]
    overlay: Option<OverlayDef>,
    commands: Vec<Cmd>,
}

#[derive(Debug, Deserialize)]
struct ImageDef {
    id: u32,
    width: u32,
    height: u32,
    mips: u32,
    file: String,
    bytes: u64,
}

#[derive(Debug, Deserialize)]
struct SetDef {
    id: u32,
    image: Option<u32>,
    sampler: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct SamplerDef {
    id: u32,
    mag_filter: u32,
    min_filter: u32,
    mipmap_mode: u32,
    address_u: u32,
    address_v: u32,
    address_w: u32,
    #[serde(default = "one")]
    max_anisotropy: f32,
    #[serde(default)]
    min_lod: f32,
    #[serde(default = "twelve")]
    max_lod: f32,
}

fn one() -> f32 {
    1.0
}
fn twelve() -> f32 {
    12.0
}

#[derive(Debug, Deserialize)]
struct Blend {
    enable: bool,
    src_color: u32,
    dst_color: u32,
    color_op: u32,
    src_alpha: u32,
    dst_alpha: u32,
    alpha_op: u32,
    write_mask: u32,
}

#[derive(Debug, Deserialize)]
struct PipelineDef {
    id: u32,
    samples: u32,
    topology: u32,
    cull: u32,
    front: u32,
    depth_test: bool,
    depth_write: bool,
    depth_compare: u32,
    depth_bias_enable: bool,
    blend: Option<Blend>,
}

#[derive(Debug, Deserialize)]
struct PushDef {
    raw: String,
}

#[derive(Debug, Deserialize)]
struct OverlayDef {
    pipeline: u32,
    set: u32,
    push: String,
    first: u32,
    count: u32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Cmd {
    Begin {
        clear: serde_json::Value,
    },
    Pipeline {
        id: u32,
    },
    Set {
        id: u32,
    },
    Push {
        record: usize,
        raw: String,
    },
    DepthBias {
        constant: f32,
        clamp: f32,
        slope: f32,
    },
    Draw {
        first: u32,
        count: u32,
    },
}

struct Texture {
    image: vk::Image,
    view: vk::ImageView,
    memory: vk::DeviceMemory,
    width: u32,
    height: u32,
    mips: u32,
}

struct Target {
    image: vk::Image,
    view: vk::ImageView,
    memory: vk::DeviceMemory,
    width: u32,
    height: u32,
    format: vk::Format,
}

fn filter(v: u32) -> vk::Filter {
    match v {
        0 => vk::Filter::NEAREST,
        _ => vk::Filter::LINEAR,
    }
}

fn mipmap_mode(v: u32) -> vk::SamplerMipmapMode {
    match v {
        0 => vk::SamplerMipmapMode::NEAREST,
        _ => vk::SamplerMipmapMode::LINEAR,
    }
}

fn address(v: u32) -> vk::SamplerAddressMode {
    match v {
        0 => vk::SamplerAddressMode::REPEAT,
        1 => vk::SamplerAddressMode::MIRRORED_REPEAT,
        2 => vk::SamplerAddressMode::CLAMP_TO_EDGE,
        3 => vk::SamplerAddressMode::CLAMP_TO_BORDER,
        4 => vk::SamplerAddressMode::MIRROR_CLAMP_TO_EDGE,
        _ => vk::SamplerAddressMode::CLAMP_TO_EDGE,
    }
}

fn compare_op(v: u32) -> vk::CompareOp {
    match v {
        0 => vk::CompareOp::NEVER,
        1 => vk::CompareOp::LESS,
        2 => vk::CompareOp::EQUAL,
        3 => vk::CompareOp::LESS_OR_EQUAL,
        4 => vk::CompareOp::GREATER,
        5 => vk::CompareOp::NOT_EQUAL,
        6 => vk::CompareOp::GREATER_OR_EQUAL,
        _ => vk::CompareOp::ALWAYS,
    }
}

fn blend_factor(v: u32) -> vk::BlendFactor {
    match v {
        0 => vk::BlendFactor::ZERO,
        1 => vk::BlendFactor::ONE,
        2 => vk::BlendFactor::SRC_COLOR,
        3 => vk::BlendFactor::ONE_MINUS_SRC_COLOR,
        4 => vk::BlendFactor::DST_COLOR,
        5 => vk::BlendFactor::ONE_MINUS_DST_COLOR,
        6 => vk::BlendFactor::SRC_ALPHA,
        7 => vk::BlendFactor::ONE_MINUS_SRC_ALPHA,
        8 => vk::BlendFactor::DST_ALPHA,
        9 => vk::BlendFactor::ONE_MINUS_DST_ALPHA,
        10 => vk::BlendFactor::CONSTANT_COLOR,
        11 => vk::BlendFactor::ONE_MINUS_CONSTANT_COLOR,
        12 => vk::BlendFactor::CONSTANT_ALPHA,
        13 => vk::BlendFactor::ONE_MINUS_CONSTANT_ALPHA,
        14 => vk::BlendFactor::SRC_ALPHA_SATURATE,
        _ => vk::BlendFactor::ONE,
    }
}

fn blend_op(v: u32) -> vk::BlendOp {
    match v {
        0 => vk::BlendOp::ADD,
        1 => vk::BlendOp::SUBTRACT,
        2 => vk::BlendOp::REVERSE_SUBTRACT,
        _ => vk::BlendOp::ADD,
    }
}

struct Gpu {
    entry: Entry,
    instance: Instance,
    device: Device,
    physical: vk::PhysicalDevice,
    queue: vk::Queue,
    queue_family: u32,
    mem_props: vk::PhysicalDeviceMemoryProperties,
}

impl Gpu {
    fn new(validation: bool) -> Result<Self> {
        unsafe {
            let entry = Entry::load().context("loading Vulkan")?;
            let app = vk::ApplicationInfo::default()
                .application_name(c"nfs4-frame-replay")
                .application_version(vk::make_api_version(0, 1, 0, 0))
                .engine_name(c"nfs4")
                .engine_version(vk::make_api_version(0, 1, 0, 0))
                .api_version(vk::make_api_version(0, 1, 3, 0));
            let mut layers: Vec<*const i8> = Vec::new();
            let layer_names = [c"VK_LAYER_KHRONOS_validation"];
            if validation {
                layers.push(layer_names[0].as_ptr());
            }
            let instance = entry
                .create_instance(
                    &vk::InstanceCreateInfo::default()
                        .application_info(&app)
                        .enabled_layer_names(&layers),
                    None,
                )
                .context("vkCreateInstance")?;
            let physicals = instance.enumerate_physical_devices()?;
            let mut chosen = None;
            for p in physicals {
                let props = instance.get_physical_device_properties(p);
                let queues = instance.get_physical_device_queue_family_properties(p);
                for (i, q) in queues.iter().enumerate() {
                    if q.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                        chosen = Some((
                            p,
                            i as u32,
                            props
                                .device_name_as_c_str()
                                .map(|c| c.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                        ));
                        break;
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }
            let (physical, queue_family, name) =
                chosen.ok_or_else(|| anyhow!("no Vulkan graphics queue"))?;
            println!("device: {name}");
            let priorities = [1.0f32];
            let queue_info = vk::DeviceQueueCreateInfo::default()
                .queue_family_index(queue_family)
                .queue_priorities(&priorities);
            let device = instance
                .create_device(
                    physical,
                    &vk::DeviceCreateInfo::default().queue_create_infos(&[queue_info]),
                    None,
                )
                .context("vkCreateDevice")?;
            let queue = device.get_device_queue(queue_family, 0);
            let mem_props = instance.get_physical_device_memory_properties(physical);
            Ok(Self {
                entry,
                instance,
                device,
                physical,
                queue,
                queue_family,
                mem_props,
            })
        }
    }

    fn memory_type(&self, bits: u32, wanted: vk::MemoryPropertyFlags) -> Result<u32> {
        for i in 0..self.mem_props.memory_type_count {
            if bits & (1 << i) != 0
                && self.mem_props.memory_types[i as usize]
                    .property_flags
                    .contains(wanted)
            {
                return Ok(i);
            }
        }
        Err(anyhow!("no memory type for flags {:#x}", wanted.as_raw()))
    }

    unsafe fn create_image(
        &self,
        width: u32,
        height: u32,
        mips: u32,
        format: vk::Format,
        samples: vk::SampleCountFlags,
        usage: vk::ImageUsageFlags,
    ) -> Result<Target> {
        let image = self.device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D {
                    width,
                    height,
                    depth: 1,
                })
                .mip_levels(mips)
                .array_layers(1)
                .samples(samples)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?;
        let req = self.device.get_image_memory_requirements(image);
        let idx = self.memory_type(req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
        let memory = self.device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(idx),
            None,
        )?;
        self.device.bind_image_memory(image, memory, 0)?;
        let view = self.device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: if format == vk::Format::D32_SFLOAT {
                        vk::ImageAspectFlags::DEPTH
                    } else {
                        vk::ImageAspectFlags::COLOR
                    },
                    base_mip_level: 0,
                    level_count: mips,
                    base_array_layer: 0,
                    layer_count: 1,
                }),
            None,
        )?;
        Ok(Target {
            image,
            view,
            memory,
            width,
            height,
            format,
        })
    }
}

fn validate_manifest(m: &Manifest) -> Result<()> {
    let mut main_draws = 0u32;
    let mut main_vertices = 0u32;
    for c in &m.commands {
        if let Cmd::Draw { count, .. } = c {
            main_draws += 1;
            main_vertices += *count;
        }
    }
    let overlay_draws = u32::from(m.overlay.is_some());
    let overlay_vertices = m.overlay.as_ref().map(|o| o.count).unwrap_or(0);
    let draws = main_draws + overlay_draws;
    let vertices = main_vertices + overlay_vertices;
    if draws != 576 || vertices != 16_926 {
        anyhow::bail!(
            "manifest mismatch: {draws} draws / {vertices} vertices (expected 576 / 16926)"
        );
    }
    if m.images.len() != 77 || m.sets.len() != 85 || m.pipelines.len() != 7 || m.push.len() != 39 {
        anyhow::bail!(
            "manifest mismatch: {} images / {} sets / {} pipelines / {} push (expected 77/85/7/39)",
            m.images.len(),
            m.sets.len(),
            m.pipelines.len(),
            m.push.len()
        );
    }
    let meta =
        std::fs::metadata(&m.vertices).with_context(|| format!("vertex ring {}", m.vertices))?;
    let expected_bytes = m.vertex_count as u64 * m.stride;
    if meta.len() != expected_bytes {
        anyhow::bail!(
            "vertex ring {} has {} bytes, expected {}",
            m.vertices,
            meta.len(),
            expected_bytes
        );
    }
    println!(
        "manifest: {draws} draws / {vertices} vertices / {} images / {} sets / {} pipelines / {} push",
        m.images.len(),
        m.sets.len(),
        m.pipelines.len(),
        m.push.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let manifest_text = std::fs::read_to_string(&args.manifest)
        .with_context(|| format!("reading {}", args.manifest.display()))?;
    let m: Manifest = serde_json::from_str(&manifest_text)?;
    validate_manifest(&m)?;
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from("build/recon/replay.png"));
    let w = m.width;
    let h = m.height;

    let gpu = Gpu::new(args.validation)?;
    unsafe { run(&gpu, &m, w, h, &out, args.max_draws) }
}

unsafe fn run(
    gpu: &Gpu,
    m: &Manifest,
    w: u32,
    h: u32,
    out: &PathBuf,
    max_draws: u32,
) -> Result<()> {
    let device = &gpu.device;

    let pool = device.create_command_pool(
        &vk::CommandPoolCreateInfo::default()
            .queue_family_index(gpu.queue_family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
        None,
    )?;

    // ---- textures ---------------------------------------------------------
    let mut textures: std::collections::HashMap<u32, Texture> = std::collections::HashMap::new();
    let staging_cmds = device.allocate_command_buffers(
        &vk::CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1),
    )?;
    let upload_cmd = staging_cmds[0];
    device.begin_command_buffer(
        upload_cmd,
        &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
    )?;

    let mut staging_buffers: Vec<(vk::Buffer, vk::DeviceMemory)> = Vec::new();
    for def in &m.images {
        let bytes = std::fs::read(&def.file).with_context(|| format!("reading {}", def.file))?;
        let tex = gpu.create_image(
            def.width,
            def.height,
            def.mips.max(1),
            vk::Format::R8G8B8A8_UNORM,
            vk::SampleCountFlags::TYPE_1,
            vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST,
        )?;
        // staging buffer
        let buffer = device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(bytes.len() as u64)
                .usage(vk::BufferUsageFlags::TRANSFER_SRC)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )?;
        let req = device.get_buffer_memory_requirements(buffer);
        let idx = gpu.memory_type(
            req.memory_type_bits,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let mem = device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(idx),
            None,
        )?;
        device.bind_buffer_memory(buffer, mem, 0)?;
        let ptr =
            device.map_memory(mem, 0, bytes.len() as u64, vk::MemoryMapFlags::empty())? as *mut u8;
        ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        device.unmap_memory(mem);
        staging_buffers.push((buffer, mem));

        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: def.mips.max(1),
            base_array_layer: 0,
            layer_count: 1,
        };
        device.cmd_pipeline_barrier(
            upload_cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .image(tex.image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::empty())
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        let mut offset = 0u64;
        let mut copies = Vec::new();
        for level in 0..def.mips.max(1) {
            let lw = (def.width >> level).max(1);
            let lh = (def.height >> level).max(1);
            copies.push(
                vk::BufferImageCopy::default()
                    .buffer_offset(offset)
                    .buffer_row_length(0)
                    .buffer_image_height(0)
                    .image_subresource(vk::ImageSubresourceLayers {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        mip_level: level,
                        base_array_layer: 0,
                        layer_count: 1,
                    })
                    .image_extent(vk::Extent3D {
                        width: lw,
                        height: lh,
                        depth: 1,
                    }),
            );
            offset += (lw as u64) * (lh as u64) * 4;
        }
        device.cmd_copy_buffer_to_image(
            upload_cmd,
            buffer,
            tex.image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &copies,
        );
        device.cmd_pipeline_barrier(
            upload_cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image(tex.image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ)],
        );
        textures.insert(
            def.id,
            Texture {
                image: tex.image,
                view: tex.view,
                memory: tex.memory,
                width: def.width,
                height: def.height,
                mips: def.mips.max(1),
            },
        );
    }
    device.end_command_buffer(upload_cmd)?;
    let upload_fence = device.create_fence(&vk::FenceCreateInfo::default(), None)?;
    device.queue_submit(
        gpu.queue,
        &[vk::SubmitInfo::default().command_buffers(&[upload_cmd])],
        upload_fence,
    )?;
    device.wait_for_fences(&[upload_fence], true, u64::MAX)?;
    for (b, mem) in staging_buffers {
        device.destroy_buffer(b, None);
        device.free_memory(mem, None);
    }
    device.destroy_fence(upload_fence, None);

    // fallback 1x1 white texture for sets whose image has no extracted content
    let fallback = {
        let t = gpu.create_image(
            1,
            1,
            1,
            vk::Format::R8G8B8A8_UNORM,
            vk::SampleCountFlags::TYPE_1,
            vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST,
        )?;
        let bytes = [0u8, 0, 0, 0];
        let buffer = device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(4)
                .usage(vk::BufferUsageFlags::TRANSFER_SRC),
            None,
        )?;
        let req = device.get_buffer_memory_requirements(buffer);
        let idx = gpu.memory_type(
            req.memory_type_bits,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let mem = device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(idx),
            None,
        )?;
        device.bind_buffer_memory(buffer, mem, 0)?;
        let ptr = device.map_memory(mem, 0, 4, vk::MemoryMapFlags::empty())? as *mut u8;
        ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, 4);
        device.unmap_memory(mem);
        let cmd = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1),
        )?[0];
        device.begin_command_buffer(
            cmd,
            &vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
        )?;
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .image(t.image)
                .subresource_range(range)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        device.cmd_copy_buffer_to_image(
            cmd,
            buffer,
            t.image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[vk::BufferImageCopy::default()
                .image_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .image_extent(vk::Extent3D {
                    width: 1,
                    height: 1,
                    depth: 1,
                })],
        );
        device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image(t.image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ)],
        );
        device.end_command_buffer(cmd)?;
        device.queue_submit(
            gpu.queue,
            &[vk::SubmitInfo::default().command_buffers(&[cmd])],
            vk::Fence::null(),
        )?;
        device.queue_wait_idle(gpu.queue)?;
        device.destroy_buffer(buffer, None);
        device.free_memory(mem, None);
        t
    };

    // ---- samplers ---------------------------------------------------------
    let mut samplers: std::collections::HashMap<u32, vk::Sampler> =
        std::collections::HashMap::new();
    for def in &m.samplers {
        let s = device.create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(filter(def.mag_filter))
                .min_filter(filter(def.min_filter))
                .mipmap_mode(mipmap_mode(def.mipmap_mode))
                .address_mode_u(address(def.address_u))
                .address_mode_v(address(def.address_v))
                .address_mode_w(address(def.address_w))
                .anisotropy_enable(def.max_anisotropy > 1.0)
                .max_anisotropy(def.max_anisotropy.max(1.0))
                .min_lod(def.min_lod)
                .max_lod(def.max_lod)
                .border_color(vk::BorderColor::FLOAT_TRANSPARENT_BLACK),
            None,
        )?;
        samplers.insert(def.id, s);
    }

    // ---- per-draw uniform state ------------------------------------------
    // The shader's 60-byte state block is fed through a dynamic uniform buffer
    // instead of vkCmdPushConstants.  This keeps the shader in WGSL (Naga has
    // no push-constant address space) while preserving the captured values.
    let mut states: Vec<[u8; 60]> = Vec::new();
    let mut current_state = [0u8; 60];
    for c in &m.commands {
        match c {
            Cmd::Push { raw, .. } => {
                let b = hex(raw)?;
                if b.len() != 60 {
                    anyhow::bail!("push constant record has {} bytes", b.len());
                }
                current_state.copy_from_slice(&b);
            }
            Cmd::Draw { .. } => states.push(current_state),
            _ => {}
        }
    }
    if let Some(ov) = &m.overlay {
        let b = hex(&ov.push)?;
        if b.len() != 60 {
            anyhow::bail!("overlay push constant has {} bytes", b.len());
        }
        current_state.copy_from_slice(&b);
        states.push(current_state);
    }
    if states.len() != 576 {
        anyhow::bail!("expected 576 draw states, got {}", states.len());
    }
    let ubo_align = gpu
        .instance
        .get_physical_device_properties(gpu.physical)
        .limits
        .min_uniform_buffer_offset_alignment;
    let ubo_stride = if ubo_align > 256 { ubo_align } else { 256 };
    let ubo_size = ubo_stride * states.len() as u64;
    let ubo = device.create_buffer(
        &vk::BufferCreateInfo::default()
            .size(ubo_size)
            .usage(vk::BufferUsageFlags::UNIFORM_BUFFER)
            .sharing_mode(vk::SharingMode::EXCLUSIVE),
        None,
    )?;
    let ubo_req = device.get_buffer_memory_requirements(ubo);
    let ubo_idx = gpu.memory_type(
        ubo_req.memory_type_bits,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let ubo_mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default()
            .allocation_size(ubo_req.size)
            .memory_type_index(ubo_idx),
        None,
    )?;
    device.bind_buffer_memory(ubo, ubo_mem, 0)?;
    {
        let ptr = device.map_memory(ubo_mem, 0, ubo_size, vk::MemoryMapFlags::empty())? as *mut u8;
        for (i, state) in states.iter().enumerate() {
            ptr::copy_nonoverlapping(state.as_ptr(), ptr.add(i * ubo_stride as usize), 60);
        }
        device.unmap_memory(ubo_mem);
    }

    // ---- descriptors ------------------------------------------------------
    let set_layout = device.create_descriptor_set_layout(
        &vk::DescriptorSetLayoutCreateInfo::default().bindings(&[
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
        ]),
        None,
    )?;
    let pool_sizes = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(m.sets.len() as u32 + 1),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(m.sets.len() as u32 + 1),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
            .descriptor_count(m.sets.len() as u32 + 1),
    ];
    let desc_pool = device.create_descriptor_pool(
        &vk::DescriptorPoolCreateInfo::default()
            .max_sets(m.sets.len() as u32 + 1)
            .pool_sizes(&pool_sizes),
        None,
    )?;
    let layouts = vec![set_layout; m.sets.len()];
    let allocated = device.allocate_descriptor_sets(
        &vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(desc_pool)
            .set_layouts(&layouts),
    )?;
    let mut set_map: std::collections::HashMap<u32, vk::DescriptorSet> =
        std::collections::HashMap::new();
    for (def, set) in m.sets.iter().zip(allocated.iter()) {
        let (view, sampler) = match def.image.and_then(|i| textures.get(&i)) {
            Some(t) => (
                t.view,
                def.sampler
                    .and_then(|s| samplers.get(&s).copied())
                    .or_else(|| samplers.values().next().copied())
                    .unwrap_or(vk::Sampler::null()),
            ),
            None => (
                fallback.view,
                samplers
                    .values()
                    .next()
                    .copied()
                    .unwrap_or(vk::Sampler::null()),
            ),
        };
        let image_info = [vk::DescriptorImageInfo::default()
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
            .image_view(view)];
        let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
        let buffer_info = [vk::DescriptorBufferInfo::default()
            .buffer(ubo)
            .offset(0)
            .range(60)];
        device.update_descriptor_sets(
            &[
                vk::WriteDescriptorSet::default()
                    .dst_set(*set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&image_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(*set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&sampler_info),
                vk::WriteDescriptorSet::default()
                    .dst_set(*set)
                    .dst_binding(2)
                    .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                    .buffer_info(&buffer_info),
            ],
            &[],
        );
        set_map.insert(def.id, *set);
    }
    // ---- render targets / pass -------------------------------------------
    let msaa_color = gpu.create_image(
        w,
        h,
        1,
        vk::Format::B8G8R8A8_UNORM,
        vk::SampleCountFlags::TYPE_8,
        vk::ImageUsageFlags::COLOR_ATTACHMENT,
    )?;
    let msaa_depth = gpu.create_image(
        w,
        h,
        1,
        vk::Format::D32_SFLOAT,
        vk::SampleCountFlags::TYPE_8,
        vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
    )?;
    let resolve = gpu.create_image(
        w,
        h,
        1,
        vk::Format::B8G8R8A8_UNORM,
        vk::SampleCountFlags::TYPE_1,
        vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC,
    )?;

    let attachments = [
        vk::AttachmentDescription::default()
            .format(vk::Format::B8G8R8A8_UNORM)
            .samples(vk::SampleCountFlags::TYPE_8)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
        vk::AttachmentDescription::default()
            .format(vk::Format::D32_SFLOAT)
            .samples(vk::SampleCountFlags::TYPE_8)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        vk::AttachmentDescription::default()
            .format(vk::Format::B8G8R8A8_UNORM)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::DONT_CARE)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL),
    ];
    let color_refs = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let depth_ref = vk::AttachmentReference::default()
        .attachment(1)
        .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
    let resolve_ref = [vk::AttachmentReference::default()
        .attachment(2)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_refs)
        .depth_stencil_attachment(&depth_ref)
        .resolve_attachments(&resolve_ref);
    let dep = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(vk::PipelineStageFlags::TOP_OF_PIPE)
        .dst_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        )];
    let render_pass = device.create_render_pass(
        &vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&[subpass])
            .dependencies(&dep),
        None,
    )?;
    let framebuffer = device.create_framebuffer(
        &vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&[msaa_color.view, msaa_depth.view, resolve.view])
            .width(w)
            .height(h)
            .layers(1),
        None,
    )?;

    // Retail image 4513: the 1-sample overlay source.  Its captured initial
    // contents are all zero, and pass 1 clears it to transparent black; a
    // cleared 1-sample image is therefore the exact input of the overlay draw.
    let overlay_tex = gpu.create_image(
        w,
        h,
        1,
        vk::Format::B8G8R8A8_UNORM,
        vk::SampleCountFlags::TYPE_1,
        vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST,
    )?;
    {
        let clear_cmd = device.allocate_command_buffers(
            &vk::CommandBufferAllocateInfo::default()
                .command_pool(pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1),
        )?[0];
        device.begin_command_buffer(
            clear_cmd,
            &vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
        )?;
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        device.cmd_pipeline_barrier(
            clear_cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .image(overlay_tex.image)
                .subresource_range(range)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
        );
        device.cmd_clear_color_image(
            clear_cmd,
            overlay_tex.image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &vk::ClearColorValue { float32: [0.0; 4] },
            &[range],
        );
        device.cmd_pipeline_barrier(
            clear_cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image(overlay_tex.image)
                .subresource_range(range)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ)],
        );
        device.end_command_buffer(clear_cmd)?;
        let fence = device.create_fence(&vk::FenceCreateInfo::default(), None)?;
        device.queue_submit(
            gpu.queue,
            &[vk::SubmitInfo::default().command_buffers(&[clear_cmd])],
            fence,
        )?;
        device.wait_for_fences(&[fence], true, u64::MAX)?;
        device.destroy_fence(fence, None);
    }

    if let Some(ov) = &m.overlay {
        if let Some(set) = set_map.get(&ov.set) {
            let sampler = m
                .sets
                .iter()
                .find(|s| s.id == ov.set)
                .and_then(|s| s.sampler)
                .and_then(|id| samplers.get(&id).copied())
                .or_else(|| samplers.values().next().copied())
                .unwrap_or(vk::Sampler::null());
            let image_info = [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(overlay_tex.view)];
            let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
            let buffer_info = [vk::DescriptorBufferInfo::default()
                .buffer(ubo)
                .offset(0)
                .range(60)];
            device.update_descriptor_sets(
                &[
                    vk::WriteDescriptorSet::default()
                        .dst_set(*set)
                        .dst_binding(0)
                        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                        .image_info(&image_info),
                    vk::WriteDescriptorSet::default()
                        .dst_set(*set)
                        .dst_binding(1)
                        .descriptor_type(vk::DescriptorType::SAMPLER)
                        .image_info(&sampler_info),
                    vk::WriteDescriptorSet::default()
                        .dst_set(*set)
                        .dst_binding(2)
                        .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                        .buffer_info(&buffer_info),
                ],
                &[],
            );
        }
    }

    // The overlay pass is the retail pass 2: one 1-sample color attachment,
    // loadOp=LOAD, and a single full-screen draw sampling 4513.
    let overlay_attachments = [vk::AttachmentDescription::default()
        .format(vk::Format::B8G8R8A8_UNORM)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::LOAD)
        .store_op(vk::AttachmentStoreOp::STORE)
        .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
        .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
        .initial_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
        .final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)];
    let overlay_color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let overlay_subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&overlay_color_ref);
    let overlay_dep = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(vk::PipelineStageFlags::TOP_OF_PIPE)
        .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .src_access_mask(vk::AccessFlags::empty())
        .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
    let overlay_pass = device.create_render_pass(
        &vk::RenderPassCreateInfo::default()
            .attachments(&overlay_attachments)
            .subpasses(&[overlay_subpass])
            .dependencies(&overlay_dep),
        None,
    )?;
    let overlay_fb = device.create_framebuffer(
        &vk::FramebufferCreateInfo::default()
            .render_pass(overlay_pass)
            .attachments(&[resolve.view])
            .width(w)
            .height(h)
            .layers(1),
        None,
    )?;

    // ---- shaders / pipelines ---------------------------------------------
    // Our own WGSL, compiled to SPIR-V by build.rs.  No retail driver shader
    // is read at build or run time.
    let spv = include_bytes!(concat!(env!("OUT_DIR"), "/frame.spv"));
    let module = device.create_shader_module(
        &vk::ShaderModuleCreateInfo::default()
            .code(ash::util::read_spv(&mut std::io::Cursor::new(spv))?.as_slice()),
        None,
    )?;
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(module)
            .name(c"vs_main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(module)
            .name(c"fs_main"),
    ];
    let pipeline_layout = device.create_pipeline_layout(
        &vk::PipelineLayoutCreateInfo::default().set_layouts(&[set_layout]),
        None,
    )?;
    let bindings = [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(40)
        .input_rate(vk::VertexInputRate::VERTEX)];
    let attrs = [
        vk::VertexInputAttributeDescription::default()
            .location(0)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(0),
        vk::VertexInputAttributeDescription::default()
            .location(1)
            .binding(0)
            .format(vk::Format::B8G8R8A8_UNORM)
            .offset(16),
        vk::VertexInputAttributeDescription::default()
            .location(2)
            .binding(0)
            .format(vk::Format::B8G8R8A8_UNORM)
            .offset(20),
        vk::VertexInputAttributeDescription::default()
            .location(3)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(24),
        vk::VertexInputAttributeDescription::default()
            .location(4)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(32),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attrs);
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
        .primitive_restart_enable(false);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let dynamic_states = [
        vk::DynamicState::VIEWPORT,
        vk::DynamicState::SCISSOR,
        vk::DynamicState::DEPTH_BIAS,
    ];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

    let mut pipelines: std::collections::HashMap<u32, vk::Pipeline> =
        std::collections::HashMap::new();
    for p in &m.pipelines {
        let is_overlay = m
            .overlay
            .as_ref()
            .map(|o| o.pipeline == p.id)
            .unwrap_or(false);
        let pass = if is_overlay {
            overlay_pass
        } else {
            render_pass
        };
        let sample_count = if p.samples == 1 {
            vk::SampleCountFlags::TYPE_1
        } else {
            vk::SampleCountFlags::TYPE_8
        };
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::CLOCKWISE)
            .depth_bias_enable(p.depth_bias_enable)
            .depth_bias_constant_factor(0.0)
            .depth_bias_clamp(0.0)
            .depth_bias_slope_factor(0.0)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(sample_count)
            .sample_shading_enable(false);
        let depth = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(p.depth_test)
            .depth_write_enable(p.depth_write)
            .depth_compare_op(compare_op(p.depth_compare))
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false);
        let blend = p.blend.as_ref();
        let att = vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(blend.map(|b| b.enable).unwrap_or(false))
            .src_color_blend_factor(
                blend
                    .map(|b| blend_factor(b.src_color))
                    .unwrap_or(vk::BlendFactor::ONE),
            )
            .dst_color_blend_factor(
                blend
                    .map(|b| blend_factor(b.dst_color))
                    .unwrap_or(vk::BlendFactor::ZERO),
            )
            .color_blend_op(
                blend
                    .map(|b| blend_op(b.color_op))
                    .unwrap_or(vk::BlendOp::ADD),
            )
            .src_alpha_blend_factor(
                blend
                    .map(|b| blend_factor(b.src_alpha))
                    .unwrap_or(vk::BlendFactor::ONE),
            )
            .dst_alpha_blend_factor(
                blend
                    .map(|b| blend_factor(b.dst_alpha))
                    .unwrap_or(vk::BlendFactor::ZERO),
            )
            .alpha_blend_op(
                blend
                    .map(|b| blend_op(b.alpha_op))
                    .unwrap_or(vk::BlendOp::ADD),
            )
            .color_write_mask(vk::ColorComponentFlags::RGBA);
        let color_blend = vk::PipelineColorBlendStateCreateInfo::default()
            .logic_op_enable(false)
            .attachments(std::slice::from_ref(&att));
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&raster)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth)
            .color_blend_state(&color_blend)
            .dynamic_state(&dynamic)
            .layout(pipeline_layout)
            .render_pass(pass)
            .subpass(0);
        let created = device
            .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
            .map_err(|(_, e)| anyhow!("vkCreateGraphicsPipelines: {e:?}"))?;
        pipelines.insert(p.id, created[0]);
    }

    // ---- vertex buffer ----------------------------------------------------
    let vertex_bytes = std::fs::read(&m.vertices).context("reading vertex ring")?;
    let vertex_size = (m.vertex_count as u64) * m.stride;
    let vertex_buffer = device.create_buffer(
        &vk::BufferCreateInfo::default()
            .size(vertex_size)
            .usage(vk::BufferUsageFlags::VERTEX_BUFFER)
            .sharing_mode(vk::SharingMode::EXCLUSIVE),
        None,
    )?;
    let req = device.get_buffer_memory_requirements(vertex_buffer);
    let idx = gpu.memory_type(
        req.memory_type_bits,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let vb_mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default()
            .allocation_size(req.size)
            .memory_type_index(idx),
        None,
    )?;
    device.bind_buffer_memory(vertex_buffer, vb_mem, 0)?;
    let ptr = device.map_memory(vb_mem, 0, vertex_size, vk::MemoryMapFlags::empty())? as *mut u8;
    ptr::copy_nonoverlapping(
        vertex_bytes.as_ptr(),
        ptr,
        (vertex_size as usize).min(vertex_bytes.len()),
    );
    device.unmap_memory(vb_mem);

    // ---- command buffer ---------------------------------------------------
    let cmd = device.allocate_command_buffers(
        &vk::CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1),
    )?[0];
    device.begin_command_buffer(
        cmd,
        &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
    )?;

    let clear_color = vk::ClearValue {
        color: vk::ClearColorValue { float32: m.clear },
    };
    let clear_depth = vk::ClearValue {
        depth_stencil: vk::ClearDepthStencilValue {
            depth: m.depth_clear,
            stencil: 0,
        },
    };
    let clears = [clear_color, clear_depth, clear_color];
    device.cmd_begin_render_pass(
        cmd,
        &vk::RenderPassBeginInfo::default()
            .render_pass(render_pass)
            .framebuffer(framebuffer)
            .render_area(vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: vk::Extent2D {
                    width: w,
                    height: h,
                },
            })
            .clear_values(&clears),
        vk::SubpassContents::INLINE,
    );
    device.cmd_set_viewport(
        cmd,
        0,
        &[vk::Viewport {
            x: 0.0,
            y: 0.0,
            width: w as f32,
            height: h as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        }],
    );
    device.cmd_set_scissor(
        cmd,
        0,
        &[vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: w,
                height: h,
            },
        }],
    );
    device.cmd_bind_vertex_buffers(cmd, 0, &[vertex_buffer], &[0]);

    let mut draws = 0u32;
    let mut state_index = 0usize;
    let mut current_set: Option<vk::DescriptorSet> = None;
    for c in &m.commands {
        match c {
            Cmd::Begin { .. } => {}
            Cmd::Pipeline { id } => {
                if let Some(p) = pipelines.get(id) {
                    device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, *p);
                }
            }
            Cmd::Set { id } => {
                current_set = set_map.get(id).copied();
            }
            Cmd::Push { .. } => {
                // The per-draw state is already in the dynamic UBO; the draw
                // command binds the matching offset.
            }
            Cmd::DepthBias {
                constant,
                clamp,
                slope,
            } => {
                device.cmd_set_depth_bias(cmd, *constant, *clamp, *slope);
            }
            Cmd::Draw { first, count } => {
                if max_draws != 0 && draws >= max_draws {
                    break;
                }
                if let Some(set) = current_set.or_else(|| set_map.values().next().copied()) {
                    let offset = state_index as u64 * ubo_stride;
                    device.cmd_bind_descriptor_sets(
                        cmd,
                        vk::PipelineBindPoint::GRAPHICS,
                        pipeline_layout,
                        0,
                        &[set],
                        &[offset as u32],
                    );
                }
                device.cmd_draw(cmd, *count, 1, *first, 0);
                draws += 1;
                state_index += 1;
            }
        }
    }
    device.cmd_end_render_pass(cmd);

    // Retail pass 2: load the resolved image, run the full-screen overlay draw
    // (sampling the cleared 4513), then leave it ready for the readback.
    if let Some(ov) = &m.overlay {
        device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
                .new_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .image(resolve.image)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .dst_access_mask(
                    vk::AccessFlags::COLOR_ATTACHMENT_READ
                        | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                )],
        );
        device.cmd_begin_render_pass(
            cmd,
            &vk::RenderPassBeginInfo::default()
                .render_pass(overlay_pass)
                .framebuffer(overlay_fb)
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: vk::Extent2D {
                        width: w,
                        height: h,
                    },
                }),
            vk::SubpassContents::INLINE,
        );
        device.cmd_set_viewport(
            cmd,
            0,
            &[vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: w as f32,
                height: h as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            }],
        );
        device.cmd_set_scissor(
            cmd,
            0,
            &[vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: vk::Extent2D {
                    width: w,
                    height: h,
                },
            }],
        );
        device.cmd_bind_vertex_buffers(cmd, 0, &[vertex_buffer], &[0]);
        if let Some(p) = pipelines.get(&ov.pipeline) {
            device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, *p);
        }
        if let Some(s) = set_map.get(&ov.set) {
            let offset = (states.len() as u64 - 1) * ubo_stride;
            device.cmd_bind_descriptor_sets(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                pipeline_layout,
                0,
                &[*s],
                &[offset as u32],
            );
        }
        device.cmd_draw(cmd, ov.count, 1, ov.first, 0);
        draws += 1;
        device.cmd_end_render_pass(cmd);
    }

    // readback
    let readback_size = (w as u64) * (h as u64) * 4;
    let readback = device.create_buffer(
        &vk::BufferCreateInfo::default()
            .size(readback_size)
            .usage(vk::BufferUsageFlags::TRANSFER_DST),
        None,
    )?;
    let req = device.get_buffer_memory_requirements(readback);
    let idx = gpu.memory_type(
        req.memory_type_bits,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let rb_mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default()
            .allocation_size(req.size)
            .memory_type_index(idx),
        None,
    )?;
    device.bind_buffer_memory(readback, rb_mem, 0)?;
    device.cmd_pipeline_barrier(
        cmd,
        vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .image(resolve.image)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::TRANSFER_READ)],
    );
    device.cmd_copy_image_to_buffer(
        cmd,
        resolve.image,
        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        readback,
        &[vk::BufferImageCopy::default()
            .buffer_offset(0)
            .buffer_row_length(0)
            .buffer_image_height(0)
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
    device.end_command_buffer(cmd)?;
    let fence = device.create_fence(&vk::FenceCreateInfo::default(), None)?;
    device.queue_submit(
        gpu.queue,
        &[vk::SubmitInfo::default().command_buffers(&[cmd])],
        fence,
    )?;
    device.wait_for_fences(&[fence], true, u64::MAX)?;
    device.queue_wait_idle(gpu.queue)?;

    let ptr =
        device.map_memory(rb_mem, 0, readback_size, vk::MemoryMapFlags::empty())? as *const u8;
    let raw = std::slice::from_raw_parts(ptr, readback_size as usize);
    let mut rgba = vec![0u8; raw.len()];
    for i in (0..raw.len()).step_by(4) {
        rgba[i] = raw[i + 2];
        rgba[i + 1] = raw[i + 1];
        rgba[i + 2] = raw[i];
        rgba[i + 3] = 255;
    }
    let file = std::fs::File::create(out)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&rgba)?;
    println!("wrote {} ({}x{}, {} draws)", out.display(), w, h, draws);
    Ok(())
}

fn hex(s: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for chunk in bytes.chunks(2) {
        let hi = (chunk[0] as char)
            .to_digit(16)
            .ok_or_else(|| anyhow!("bad hex"))?;
        let lo = (chunk[1] as char)
            .to_digit(16)
            .ok_or_else(|| anyhow!("bad hex"))?;
        out.push((hi * 16 + lo) as u8);
    }
    Ok(out)
}
