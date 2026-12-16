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
