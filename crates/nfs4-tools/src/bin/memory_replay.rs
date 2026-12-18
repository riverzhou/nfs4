//! Memory-only frame replay.
//!
//! Input is a `NFS4MEMJ` snapshot written by the 32-bit THRASH driver while
//! the game was running.  The file contains a baseline of the driver's state
//! (including CPU texture shadows) and the ordered THRASH-level operations of
//! one frame.  No RenderDoc/XML/manifest data is read here.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;
use nfs4_gfx::memjournal::{self, Event, Snapshot};
use nfs4_gfx::{Texture, ThrashDriver};

#[derive(Parser, Debug)]
#[command(about = "Replay a NFS4MEMJ in-memory THRASH frame snapshot")]
struct Args {
    /// NFS4MEMJ snapshot path (e.g. build/recon/menu.mfs)
    snapshot: PathBuf,
    /// PNG written by replaying the frame
    #[arg(long)]
    out: PathBuf,
}

fn apply_baseline(driver: &mut ThrashDriver, baseline: &memjournal::DriverBaseline) -> Result<()> {
    driver
        .journal_apply_baseline(baseline)
        .context("reconstructing driver baseline from memory snapshot")
}

fn apply_event(driver: &mut ThrashDriver, ev: Event) -> Result<()> {
    match ev {
        Event::SetLogicalRect(x, y, w, h) => driver.set_logical_rect(x as u32, y as u32, w, h),
        Event::ClearDepthRect(x, y, w, h) => driver.clear_depth_rect(x, y, w, h),
        Event::SetPointFilter(on) => driver.set_point_filter(on),
        Event::SetState { key, kind, bits } => {
            driver.set_state(key, memjournal::state_from_kind(kind, bits))
        }
        Event::SetOverlayActive(active) => driver.set_overlay_active(active),
        Event::SetTexture(slot) => driver.set_texture(slot.map(Texture)),
        Event::AllocTexture {
            slot,
            width,
            height,
        } => {
            let got = driver.alloc_texture_empty(width, height)?;
            if got.0 != slot {
                bail!("texture slot mismatch: event {slot}, replay {got:?}");
            }
        }
        Event::UpdateTexture {
            slot,
            width,
            height,
            bytes,
        } => driver.update_texture(Texture(slot), width, height, &bytes)?,
        Event::ResetTextures => driver.reset_textures(),
        Event::FreeTexture(slot) => driver.free_texture(Texture(slot)),
        Event::ClearLiveState706 => driver.clear_live_state706(),
        Event::SetClearColor(c) => driver.set_clear_color(c),
        Event::SetClearGamma(g) => driver.set_clear_gamma(g),
        Event::ClearWindow => driver.clear_window(),
        Event::BeginFrame => {
            if !driver.begin_frame()? {
                bail!("begin_frame returned false in replay");
            }
        }
        Event::EndFrame => driver.end_frame()?,
        Event::BeginOverlayHud(layer) => driver.begin_overlay_hud(layer)?,
        Event::SwitchOverlayLayer(layer) => driver.switch_overlay_layer(layer)?,
        Event::CompositeOverlay(layer1_used) => driver.composite_overlay(layer1_used)?,
        Event::DrawMesh {
            vertices,
            indices,
            tint,
        } => driver.draw_mesh(&vertices, &indices, tint)?,
        Event::DrawLineVertices { a, b, width, tint } => {
            driver.draw_line_vertices(a, b, width, tint)?
        }
        Event::SetHudFitArea(area) => driver
            .renderer_mut()
            .set_hud_fit_area(area.map(|r| (r.x.max(0) as u32, r.y.max(0) as u32, r.w, r.h))),
        Event::SetGamma(g) => driver.renderer_mut().set_gamma(g),
        Event::SetPerspectiveCorrection(on) => driver.renderer_mut().set_perspective_correction(on),
    }
    Ok(())
}

#[cfg(windows)]
fn hidden_window(width: u32, height: u32) -> Result<isize> {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: isize,
            menu: isize,
            instance: isize,
            param: *mut c_void,
        ) -> isize;
    }

    // The live driver is DPI-aware before it creates the game window.  Without
    // this the hidden replay window is virtualized to 1924x1061 on a 200%
    // display and the swapchain/image would no longer be 3840x2160.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(-4isize);
    }
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    let title: Vec<u16> = "nfs4 memory replay\0".encode_utf16().collect();
    // WS_POPUP: outer size == client size (the live game window is borderless),
    // deliberately not shown.
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0x8000_0000,
            0,
            0,
            width as i32,
            height as i32,
            0,
            0,
            0,
            null_mut(),
        )
    };
    if hwnd == 0 {
        bail!("CreateWindowExW failed for memory replay window");
    }
    Ok(hwnd)
}

#[cfg(windows)]
fn destroy_window(hwnd: isize) {
    #[link(name = "user32")]
    extern "system" {
        fn DestroyWindow(hwnd: isize) -> i32;
    }
    unsafe {
        DestroyWindow(hwnd);
    }
}

fn run(args: Args) -> Result<()> {
    // Accept either a standalone NFS4MEMJ file or a full raw process memory
    // dump with the NFS4MEMJ block still live in the recorder's heap buffer.
    let snap = match memjournal::load_snapshot(&args.snapshot) {
        Ok(snap) => snap,
        Err(direct_err) => {
            let blob = std::fs::read(&args.snapshot)
                .with_context(|| format!("reading memory dump {}", args.snapshot.display()))?;
            match memjournal::find_snapshot_in_dump(&blob) {
                Some((offset, snap)) => {
                    println!(
                        "embedded NFS4MEMJ found in raw memory dump at file offset {offset:#x}"
                    );
                    snap
                }
                None => {
                    return Err(direct_err).with_context(|| {
                        format!(
                            "{} is neither a NFS4MEMJ snapshot nor a memory dump containing one",
                            args.snapshot.display()
                        )
                    });
                }
            }
        }
    };
    let Snapshot {
        width,
        height,
        frame_index,
        baseline,
        events,
    } = snap;
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        bail!("bad snapshot extent {width}x{height}");
    }

    #[cfg(windows)]
    {
        let hwnd = hidden_window(width, height)?;
        nfs4_gfx::set_frame_limit_fps(0);
        // Renderer::new freezes sample count / anisotropy into its pipelines.
        // These process-global settings must therefore be primed *before*
        // creating the fresh driver; setting them in apply_baseline is too late.
        nfs4_gfx::set_msaa_config(baseline.msaa_config);
        nfs4_gfx::set_anisotropy_config(baseline.anisotropy_config);
        let mut driver = ThrashDriver::new_win32(hwnd, width, height)
            .context("creating Vulkan renderer for memory replay")?;
        apply_baseline(&mut driver, &baseline)?;
        // request_capture is consumed by the recorded EndFrame event below.
        driver.capture_frame(&args.out);
        let mut draws = 0u32;
        let mut verts = 0usize;
        let mut texture_updates = 0usize;
        for ev in events {
            if matches!(ev, Event::DrawMesh { .. } | Event::DrawLineVertices { .. }) {
                draws += 1;
                if let Event::DrawMesh { ref vertices, .. } = ev {
                    verts += vertices.len();
                }
            }
            if matches!(ev, Event::UpdateTexture { .. }) {
                texture_updates += 1;
            }
            apply_event(&mut driver, ev)?;
        }
        destroy_window(hwnd);
        if !args.out.exists() {
            bail!(
                "replay finished without PNG: {} (snapshot frame {frame_index})",
                args.out.display()
            );
        }
        println!(
            "memory replay: frame={frame_index} size={width}x{height} draws={draws} verts={verts} texture_updates={texture_updates} -> {}",
            args.out.display()
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (args, hwnd_placeholder());
        bail!("memory_replay currently requires Windows (Win32 hidden window)");
    }
}

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("memory_replay: {e:#}");
        std::process::exit(1);
    }
}
