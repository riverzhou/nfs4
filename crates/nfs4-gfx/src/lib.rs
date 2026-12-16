//! NFS4 graphics: a Vulkan implementation of the game's THRASH driver
//! interface.
//!
//! * [`thrash`] — the game-facing API (`RVX` vertices, textures, state).
//! * [`renderer`] — the Vulkan 1.1 backend (swapchain, pipelines, uploads).

pub mod renderer;
pub mod thrash;

pub use renderer::{
    set_frame_limit_fps, set_present_mode_mailbox, set_triple_buffer, Renderer, TextureId,
};
pub use thrash::{d3dcolor, Rvx, Texture, ThrashDriver};

/// Optional world/UI stage hint supplied by the host driver. The THRASH layer
/// asks for it before every draw so the HUD can be identified exactly instead of
/// guessing from render state.
static UI_STAGE_HINT: std::sync::atomic::AtomicI8 = std::sync::atomic::AtomicI8::new(-1);

/// `Some(true)` = HUD/2D stage, `Some(false)` = world stage, `None` = unknown.
pub fn ui_stage_hint() -> Option<bool> {
    match UI_STAGE_HINT.load(std::sync::atomic::Ordering::Relaxed) {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub fn set_ui_stage_hint(stage: Option<bool>) {
    let v = match stage {
        Some(false) => 0,
        Some(true) => 1,
        None => -1,
    };
    UI_STAGE_HINT.store(v, std::sync::atomic::Ordering::Relaxed);
}
