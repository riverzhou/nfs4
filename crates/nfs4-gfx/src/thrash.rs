//! The NFS4 "THRASH" graphics interface, implemented on top of Vulkan.
//!
//! The retail game talks to a renderer module (`d3da.dll`, `softtria.dll`, ...)
//! through a flat set of `stdcall` exports named `_THRASH_*@N`. The game
//! transforms vertices on the CPU and hands the driver screen-space
//! `D3DTLVERTEX`-shaped vertices plus a texture handle and a small state
//! machine. This module reproduces that contract as a safe Rust API; the
//! Vulkan translation lives in [`crate::renderer`].
//!
//! Naming and enum values follow the original headers as recovered from the
//! AZHS renderer reimplementation (`Source/AZX/RendererModule.Basic.hxx`).

use anyhow::Result;

use crate::renderer::{Renderer, TextureId};

/// Transformed vertex, byte-compatible with the game's `RVX`/`D3DTLVERTEX`:
///
/// ```text
/// +0x00  f32 x, y, z       screen-space position, z in [0,1]
/// +0x0c  f32 rhw           1/w
/// +0x10  u32 color         diffuse, D3DCOLOR 0xAARRGGBB
/// +0x14  u32 specular      specular colour (unused by the Vulkan backend)
/// +0x18  f32 u, v          texture coordinates
/// size = 0x20
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rvx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub color: u32,
    pub specular: u32,
    pub u: f32,
    pub v: f32,
}

impl Rvx {
    pub fn new(x: f32, y: f32, z: f32, rhw: f32, color: u32, u: f32, v: f32) -> Self {
        Self {
            x,
            y,
            z,
            rhw,
            color,
            specular: 0,
            u,
            v,
        }
    }

    /// Build from clip-space coordinates produced by `glam`.
    #[inline]
    pub fn from_clip(
        clip: glam::Vec4,
        width: f32,
        height: f32,
        color: u32,
        u: f32,
        v: f32,
    ) -> Self {
        if clip.w.abs() < 1e-7 {
            return Self::new(0.0, 0.0, 1.0, 0.0, color, u, v);
        }
        let ndc = clip.truncate() / clip.w;
        Self::new(
            (ndc.x * 0.5 + 0.5) * width,
            (0.5 + ndc.y * 0.5) * height,
            ndc.z,
            1.0 / clip.w,
            color,
            u,
            v,
        )
    }
}

pub const fn d3dcolor(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

pub const COLOR_WHITE: u32 = 0xFFFF_FFFF;
pub const COLOR_BLACK: u32 = 0xFF00_0000;

/// Texture handle in the THRASH driver's address space (`u32` like the
/// original `RendererTexture*`, but an index in our implementation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Texture(pub u32);

/// Subset of the original `RENDERER_MODULE_*` state constants that the
/// rebuilt engine uses today. Values are kept identical to AZHS.
pub mod state {
    pub const TEXTURE_FILTER: u32 = 1;
    pub const TEXTURE_BLEND: u32 = 2;
    pub const TEXTURE_ADDRESS: u32 = 3;
    pub const ZBUFFER: u32 = 4;
    pub const ZWRITE: u32 = 5;
    pub const CULL: u32 = 6;
    pub const FOG: u32 = 7;
    pub const ALPHA_BLEND: u32 = 8;
    pub const ALPHA_TEST: u32 = 9;
    pub const SHADE: u32 = 10;
}

pub struct ThrashDriver {
    renderer: Renderer,
    texture_slots: Vec<Option<TextureId>>,
    current_texture: Option<Texture>,
    pub state: ThrashState,
    pub clear_color: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct ThrashState {
    pub depth_test: bool,
    pub depth_write: bool,
    pub alpha_blend: bool,
    pub cull: bool,
    pub fog: bool,
    pub texture_filter_linear: bool,
    pub alpha_test: bool,
}

impl Default for ThrashState {
    fn default() -> Self {
        Self {
            depth_test: true,
            depth_write: true,
            alpha_blend: true,
            cull: false,
            fog: false,
            texture_filter_linear: true,
            alpha_test: false,
        }
    }
}

impl ThrashDriver {
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        let renderer = Renderer::new(window, width, height)?;
        Ok(Self {
            renderer,
            texture_slots: Vec::new(),
            current_texture: None,
            state: ThrashState::default(),
            clear_color: 0,
        })
    }

    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    pub fn alloc_texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<Texture> {
        let id = self.renderer.create_texture(width, height, rgba)?;
        let handle = Texture(self.texture_slots.len() as u32);
        self.texture_slots.push(Some(id));
        Ok(handle)
    }

    pub fn set_texture(&mut self, texture: Option<Texture>) {
        self.current_texture = texture;
    }

    pub fn set_state(&mut self, state: u32, value: u32) {
        match state {
            state::ZBUFFER => self.state.depth_test = value != 0,
            state::ZWRITE => self.state.depth_write = value != 0,
            state::ALPHA_BLEND => self.state.alpha_blend = value != 0,
            state::CULL => self.state.cull = value != 0,
            state::FOG => self.state.fog = value != 0,
            state::TEXTURE_FILTER => self.state.texture_filter_linear = value != 0,
            state::ALPHA_TEST => self.state.alpha_test = value != 0,
            _ => log::trace!("unhandled THRASH state 0x{state:x} = 0x{value:x}"),
        }
    }

    pub fn set_clear_color(&mut self, argb: u32) {
        self.clear_color = argb;
    }

    /// `_THRASH_clearwindow@0`.
    pub fn clear_window(&mut self) {
        let c = self.clear_color;
        self.renderer.clear_color = [
            ((c >> 16) & 0xFF) as f32 / 255.0,
            ((c >> 8) & 0xFF) as f32 / 255.0,
            (c & 0xFF) as f32 / 255.0,
            ((c >> 24) & 0xFF) as f32 / 255.0,
        ];
    }

    pub fn begin_frame(&mut self) -> Result<bool> {
        self.renderer.begin_frame()
    }

    pub fn end_frame(&mut self) -> Result<()> {
        self.renderer.end_frame()
    }

    pub fn request_resize(&mut self, width: u32, height: u32) {
        self.renderer.request_resize(width, height);
    }

    /// Capture the next presented frame as a PNG (debug/verification aid).
    pub fn capture_frame(&mut self, path: impl Into<std::path::PathBuf>) {
        self.renderer.request_capture(path);
    }

    /// Upload a block of transformed vertices once (returns the first vertex).
    pub fn upload_vertices(&mut self, vertices: &[Rvx]) -> u32 {
        self.renderer.push_vertices(vertices)
    }

    /// Draw indices against previously uploaded vertices, with the currently
    /// selected texture.
    pub fn draw_indices(
        &mut self,
        first_vertex: u32,
        indices: &[u32],
        tint: [f32; 4],
    ) -> Result<()> {
        if indices.is_empty() {
            return Ok(());
        }
        let tex = self
            .current_texture
            .and_then(|t| self.texture_slots.get(t.0 as usize).copied().flatten())
            .unwrap_or_else(|| self.renderer.white_texture());
        let first_index = self.renderer.push_indices(indices);
        self.renderer.draw_range(
            first_vertex,
            first_index,
            indices.len() as u32,
            tex,
            tint,
            !self.state.depth_test,
        )
    }

    pub fn draw_mesh(&mut self, vertices: &[Rvx], indices: &[u32], tint: [f32; 4]) -> Result<()> {
        let tex = self
            .current_texture
            .and_then(|t| self.texture_slots.get(t.0 as usize).copied().flatten())
            .unwrap_or_else(|| self.renderer.white_texture());
        self.renderer
            .draw(vertices, indices, tex, tint, !self.state.depth_test)
    }

    pub fn draw_triangles(&mut self, vertices: &[Rvx], tint: [f32; 4]) -> Result<()> {
        let indices: Vec<u32> = (0..vertices.len() as u32).collect();
        self.draw_mesh(vertices, &indices, tint)
    }

    /// Axis-aligned textured quad in screen space (menus, HUD, fonts).
    pub fn draw_quad(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        uv: [f32; 4],
        color: u32,
        tint: [f32; 4],
    ) -> Result<()> {
        let verts = [
            Rvx::new(x, y, 0.0, 1.0, color, uv[0], uv[1]),
            Rvx::new(x + w, y, 0.0, 1.0, color, uv[2], uv[1]),
            Rvx::new(x + w, y + h, 0.0, 1.0, color, uv[2], uv[3]),
            Rvx::new(x, y + h, 0.0, 1.0, color, uv[0], uv[3]),
        ];
        let indices = [0u32, 1, 2, 0, 2, 3];
        self.draw_mesh(&verts, &indices, tint)
    }

    pub fn stats(&self) -> (u32, u32) {
        (self.renderer.draw_calls, self.renderer.triangles)
    }

    pub fn extent(&self) -> (u32, u32) {
        let e = self.renderer.extent();
        (e.width, e.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rvx_layout_is_32_bytes() {
        assert_eq!(std::mem::size_of::<Rvx>(), 32);
        assert_eq!(std::mem::offset_of!(Rvx, rhw), 12);
        assert_eq!(std::mem::offset_of!(Rvx, color), 16);
        assert_eq!(std::mem::offset_of!(Rvx, u), 24);
    }

    #[test]
    fn color_packing() {
        assert_eq!(d3dcolor(255, 0, 128, 255), 0xFF00_80FF);
    }
}
