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
use ash::vk;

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
/// THRASH state value: the ABI passes `void*`, so keep the three meanings apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StateValue {
    U32(u32),
    F32(f32),
    /// Pointer payload (texture, palette, lambdas, guard bands).
    Ptr(*mut core::ffi::c_void),
}

impl StateValue {
    pub fn as_u32(self) -> u32 {
        match self {
            StateValue::U32(v) => v,
            StateValue::F32(v) => v.to_bits(),
            StateValue::Ptr(p) => p as usize as u32,
        }
    }

    pub fn as_ptr(self) -> *mut core::ffi::c_void {
        match self {
            StateValue::Ptr(p) => p,
            StateValue::U32(v) => v as usize as *mut core::ffi::c_void,
            StateValue::F32(v) => v.to_bits() as usize as *mut core::ffi::c_void,
        }
    }

    pub fn as_f32(self) -> f32 {
        match self {
            StateValue::F32(v) => v,
            StateValue::U32(v) => f32::from_bits(v),
            StateValue::Ptr(p) => p as usize as f32,
        }
    }
}

impl From<u32> for StateValue {
    fn from(v: u32) -> Self {
        StateValue::U32(v)
    }
}

impl From<f32> for StateValue {
    fn from(v: f32) -> Self {
        StateValue::F32(v)
    }
}

impl From<*mut core::ffi::c_void> for StateValue {
    fn from(p: *mut core::ffi::c_void) -> Self {
        StateValue::Ptr(p)
    }
}

/// Pipeline cache key, mirroring vulkana's `d/z/c/b` combinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewStateKey {
    pub depth: bool,
    pub zwrite: bool,
    /// 0 = off, 1 = cull CCW, 2 = cull CW.
    pub cull: u8,
    /// 0 = blending off, 1 = alpha, 2 = additive, 3 = darken, 4 = multiply.
    pub blend: u8,
}

pub mod state {
    // Values recovered from AZHS `RendererModule.Basic.hxx` / the retail DX7
    // renderer. The high 16 bits may carry a texture stage index.
    pub const TEXTURE: u32 = 1;
    pub const CULL: u32 = 2;
    pub const ZBUFFER: u32 = 4;
    pub const SHADE: u32 = 6;
    pub const TEXTURE_FILTER: u32 = 7;
    pub const ALPHA_BLEND: u32 = 10;
    /// Retail accepts both 0x0A and 0x68 ("ALPHA_BLEND_PRESET") for blending;
    /// the game uses 0x68 for every in-race toggle.
    pub const ALPHA_BLEND_PRESET: u32 = 0x68;
    pub const TEXTURE_ADDRESS: u32 = 13;
    pub const FOG: u32 = 21;
    /// Gamma modifier, float bit pattern (AZHS `SELECT_GAMMA_CONTROL_STATE`).
    pub const GAMMA: u32 = 46;
    /// Flip rate / toggle state.
    pub const TOGGLE: u32 = 60;
    /// Depth bias, float bit pattern (vulkana depthBiasRaw / 32768).
    pub const DEPTH_BIAS: u32 = 24;
    /// Alpha function (D3D CMP_* encoding).
    pub const ALPHA_FUNC: u32 = 64;
    pub const ALPHA_TEST: u32 = 36;
    pub const ZWRITE: u32 = 57;
    /// Retail accepts both 0x39 and 0x6A ("Z_WRITE_ENABLE"); the game uses
    /// 0x6A for every in-race toggle.
    pub const ZWRITE_ALT: u32 = 0x6A;
    /// Queried by the game for guard-band tuning.
    pub const GUARD_BAND: u32 = 63;
}

pub struct ThrashDriver {
    renderer: Renderer,
    texture_slots: Vec<Option<TextureId>>,
    current_texture: Option<Texture>,
    scratch: Option<(Texture, u32, u32)>,
    upload_failed: bool,
    lock_pending: Option<Vec<u8>>,
    states: std::collections::HashMap<u32, StateValue>,
    pub state: ThrashState,
    pub clear_color: u32,
    alpha_func: u32,
    alpha_ref: f32,
    fog_mode: u32,
    fog_density: f32,
    fog_near: f32,
    fog_far: f32,
    fog_depth_near: f32,
    fog_depth_far: f32,
    fog_color: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct ThrashState {
    pub depth_test: bool,
    pub depth_write: bool,
    pub alpha_blend: bool,
    pub cull: u8,
    pub fog: bool,
    pub texture_filter_linear: bool,
    pub alpha_test: bool,
    pub blend_mode: u8,
}

impl Default for ThrashState {
    fn default() -> Self {
        Self {
            depth_test: true,
            depth_write: true,
            alpha_blend: true,
            cull: 0,
            fog: false,
            texture_filter_linear: true,
            alpha_test: false,
            blend_mode: 1,
        }
    }
}

impl ThrashDriver {
    #[cfg(feature = "sdl")]
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        Ok(Self::wrap(Renderer::new(window, width, height)?))
    }

    #[cfg(windows)]
    pub fn new_win32(hwnd: isize, width: u32, height: u32) -> Result<Self> {
        Ok(Self::wrap(Renderer::new_win32(hwnd, width, height)?))
    }

    fn wrap(renderer: Renderer) -> Self {
        Self {
            renderer,
            texture_slots: Vec::new(),
            current_texture: None,
            scratch: None,
            upload_failed: false,
            lock_pending: None,
            states: std::collections::HashMap::new(),
            state: ThrashState::default(),
            clear_color: 0,
            alpha_func: 5, // D3DCMP_GREATER
            alpha_ref: 0.0,
            fog_mode: 0,
            fog_density: 1.0,
            fog_near: 0.0,
            fog_far: 1000.0,
            fog_depth_near: 0.0,
            fog_depth_far: 1.0,
            fog_color: [0.0, 0.0, 0.0],
        }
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

    /// Nearest-neighbour sampling for HUD art (retail upscales tiny HUD sprites
    /// with point sampling).
    /// Clear depth inside a screen rect (secondary views).
    pub fn clear_depth_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.renderer.clear_depth_rect(x, y, w, h);
    }

    pub fn set_point_filter(&mut self, on: bool) {
        self.renderer.set_point_filter(on);
    }

    /// Enable/disable per-frame readback for `read_rect`.
    pub fn enable_readback(&mut self, enabled: bool) {
        self.renderer.set_readback(enabled);
    }

    /// Allocate an uninitialised texture (`THRASH_talloc`).
    pub fn alloc_texture_empty(&mut self, width: u32, height: u32) -> Result<Texture> {
        let pixels = vec![0u8; width as usize * height as usize * 4];
        self.alloc_texture(width, height, &pixels)
    }

    /// Replace a texture's pixels (`THRASH_tupdate`).
    pub fn update_texture(
        &mut self,
        texture: Texture,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let slot = self
            .texture_slots
            .get(texture.0 as usize)
            .copied()
            .flatten()
            .ok_or_else(|| anyhow::anyhow!("invalid THRASH texture handle"))?;
        self.renderer.update_texture(slot, width, height, rgba)
    }

    /// Drop all texture handles (`THRASH_treset`).
    pub fn reset_textures(&mut self) {
        self.texture_slots.clear();
        self.current_texture = None;
        self.scratch = None;
    }

    /// Set the 4:3 logical viewport used by the game (letterbox).
    pub fn set_logical_rect(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.renderer.set_logical_rect(x, y, width, height);
    }

    /// Retail race widescreen: HUD/2D draws are fitted into a 4:3 area.
    pub fn set_hud_fit(&mut self, enabled: bool) {
        self.renderer.set_hud_fit(enabled);
    }

    /// Experimental Hor+ world squeeze.
    pub fn set_hor_plus(&mut self, enabled: bool) {
        self.renderer.set_hor_plus(enabled);
    }

    /// Screen-space clip rectangle (`THRASH_clip`).
    pub fn set_clip(&mut self, rect: Option<(i32, i32, i32, i32)>) {
        self.renderer.set_scissor(rect.map(|(x0, y0, x1, y1)| {
            let x = x0.max(0);
            let y = y0.max(0);
            vk::Rect2D {
                offset: vk::Offset2D { x, y },
                extent: vk::Extent2D {
                    width: (x1 - x0).max(0) as u32,
                    height: (y1 - y0).max(0) as u32,
                },
            }
        }));
    }

    /// Blit a raw RGBA rectangle to the window (`THRASH_writerect`).
    pub fn write_rect(
        &mut self,
        x: f32,
        y: f32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        if rgba.len() < width as usize * height as usize * 4 {
            return Err(anyhow::anyhow!("writerect: short pixel buffer"));
        }
        let needs_new = match self.scratch {
            Some((_, w, h)) => w != width || h != height,
            None => true,
        };
        if needs_new {
            let tex = self.alloc_texture_empty(width, height)?;
            self.scratch = Some((tex, width, height));
        }
        let (tex, _, _) = self.scratch.unwrap();
        self.update_texture(tex, width, height, rgba)?;
        let prev = self.current_texture;
        self.set_texture(Some(tex));
        self.draw_quad(
            x,
            y,
            width as f32,
            height as f32,
            [0.0, 0.0, 1.0, 1.0],
            COLOR_WHITE,
            [1.0; 4],
        )?;
        self.set_texture(prev);
        Ok(())
    }

    /// Update a sub-rectangle of a texture (`THRASH_tupdaterect`).
    pub fn update_texture_rect(
        &mut self,
        texture: Texture,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        let slot = self
            .texture_slots
            .get(texture.0 as usize)
            .copied()
            .flatten()
            .ok_or_else(|| anyhow::anyhow!("invalid THRASH texture handle"))?;
        self.renderer
            .update_texture_rect(slot, x, y, width, height, rgba)
    }

    /// Lock the window into a CPU buffer (`THRASH_lockwindow`). The original
    /// returns a pointer to the DirectDraw back buffer; we hand out an owned
    /// RGBA shadow which `unlock_window` uploads as a full-screen blit.
    pub fn lock_window(&mut self) -> WindowLock {
        let (w, h) = self.extent();
        WindowLock {
            width: w,
            height: h,
            stride: (w * 4) as usize,
            pixels: vec![0u8; (w * h * 4) as usize],
        }
    }

    /// Queue the locked buffer for upload (`THRASH_unlockwindow`).
    pub fn unlock_window(&mut self, lock: WindowLock) {
        self.lock_pending = Some(lock.pixels);
    }

    /// Apply a queued lock/unlock upload. Called by the engine after the frame
    /// has begun (draw commands are only valid inside a render pass).
    pub fn flush_pending(&mut self) -> Result<()> {
        if let Some(pixels) = self.lock_pending.take() {
            let (w, h) = self.extent();
            self.write_rect(0.0, 0.0, w, h, &pixels)?;
        }
        Ok(())
    }

    /// Read ARGB pixels from the last presented frame (`THRASH_readrect`).
    pub fn read_rect(&self, x: u32, y: u32, width: u32, height: u32) -> Option<Vec<u32>> {
        let (rgba, w, h) = self.renderer.last_frame_rgba()?;
        if x + width > w || y + height > h {
            return None;
        }
        let mut out = Vec::with_capacity((width * height) as usize);
        for row in 0..height {
            for col in 0..width {
                let i = (((y + row) * w + (x + col)) * 4) as usize;
                let (r, g, b, a) = (rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]);
                out.push(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32);
            }
        }
        Some(out)
    }

    /// `_THRASH_setstate@8`: the low 16 bits select the state, the high 16
    /// bits may carry a texture stage. Unknown states are still recorded so
    /// `get_state` (and therefore the game) sees a stable value.
    /// Store a THRASH state value.
    ///
    /// The original passes `void*`: most states are u32, some (gamma, fog
    /// density) are float bit patterns, and a few (texture/palette/lambdas/
    /// guard bands) are pointers. `StateValue` keeps that distinction.
    pub fn set_state(&mut self, state: u32, value: impl Into<StateValue>) {
        let value = value.into();
        let key = state & 0xFFFF;
        self.states.insert(key, value);
        let value = value.as_u32();
        match key {
            state::ZBUFFER => self.state.depth_test = value != 0,
            state::ZWRITE | state::ZWRITE_ALT => self.state.depth_write = value != 0,
            state::ALPHA_BLEND => self.state.alpha_blend = value != 0,
            state::ALPHA_BLEND_PRESET => {
                // Retail (sub_100346D0 + pipeline table): the preset picks the
                // blend factors, it does NOT enable/disable blending.  The game
                // sends 0 for normal alpha blending most of the time, so treating
                // 0 as "off" turned smoke and the sky haze opaque.
                self.state.blend_mode = match value {
                    1 => 2, // SRC_ALPHA / ONE            (additive)
                    2 => 4, // DST_COLOR / ZERO            (modulate)
                    3 => 3, // ZERO / ONE_MINUS_SRC_ALPHA  (darken)
                    _ => 1, // SRC_ALPHA / ONE_MINUS_SRC_ALPHA (alpha)
                };
            }
            state::CULL => self.state.cull = value.min(2) as u8,
            state::TEXTURE_ADDRESS => {
                // Retail sub_100337D0 keeps two sampler variants and selects by
                // this state: 1 = tiling (REPEAT), anything else = clamp.
                // Sampler selection stays at the previous, verified behaviour
                // (clamp) until retail's two sampler variants are identified from
                // its sampler-creation code instead of guessed from state values.
                let _ = value;
                self.renderer.set_wrap_mode(false);
            }
            state::FOG => {
                // SELECT_FOG_STATE: 0 off, 1 vertex, 2 linear, 4 exp, 8 exp2.
                // Keep retail's raw encoding: 2 linear, 4 exp, 8 exp2.
                self.fog_mode = match value {
                    2 | 4 | 8 => value,
                    _ => 0,
                };
                self.state.fog = self.fog_mode != 0;
                self.apply_fog();
            }
            14 => {
                // SELECT_FOG_DENSITY: small integers are divisors, otherwise float bits.
                // Retail sub_10020490 case 0x0E: a small integer is a divisor
                // (density = 1/value), anything else is float bits.
                self.fog_density = if (1..=0xFFFF).contains(&value) {
                    1.0 / value as f32
                } else {
                    f32::from_bits(value)
                };
                self.apply_fog();
            }
            15 => {
                let r = ((value >> 16) & 0xFF) as f32 / 255.0;
                let g = ((value >> 8) & 0xFF) as f32 / 255.0;
                let b = (value & 0xFF) as f32 / 255.0;
                self.fog_color = [r, g, b];
                self.apply_fog();
            }
            22 => {
                self.fog_near = f32::from_bits(value);
                self.apply_fog();
            }
            23 => {
                self.fog_far = f32::from_bits(value);
                self.apply_fog();
            }
            state::DEPTH_BIAS => self.renderer.set_depth_bias(f32::from_bits(value)),
            state::GAMMA => self.renderer.set_gamma(f32::from_bits(value)),
            0x4B => {
                self.fog_depth_near = f32::from_bits(value);
                self.renderer
                    .set_fog_depth(self.fog_depth_near, self.fog_depth_far);
            }
            0x4C => {
                self.fog_depth_far = f32::from_bits(value);
                self.renderer
                    .set_fog_depth(self.fog_depth_near, self.fog_depth_far);
            }
            state::ALPHA_TEST => {
                // SELECT_ALPHA_TEST_STATE: 0 disables, otherwise it is the reference (0..255).
                self.state.alpha_test = value != 0;
                self.alpha_ref = value as f32 / 255.0;
                self.apply_alpha_test();
            }
            state::ALPHA_FUNC => {
                // SELCT_ALPHA_FUNCTION: 0..7 D3DCMP, driver stores function 1..8.
                self.alpha_func = (value.min(7) + 1).max(1);
                self.apply_alpha_test();
            }
            state::TEXTURE_FILTER => {
                self.state.texture_filter_linear = value != 0;
                self.renderer
                    .set_point_filter(!self.state.texture_filter_linear);
            }
            _ => log::trace!("THRASH state 0x{key:x} = 0x{value:x}"),
        }
        self.renderer.set_view_key(self.view_state_key());
    }

    fn apply_alpha_test(&mut self) {
        let func = if self.state.alpha_test {
            self.alpha_func.max(1)
        } else {
            0
        };
        self.renderer.set_alpha_test(func, self.alpha_ref);
    }

    /// Diagnostic: log the fog parameters actually pushed to the shader.
    fn log_fog(&self, why: &str) {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        if std::env::var_os("THRASH_FOG_TRACE").is_none() {
            return;
        }
        let n = N.fetch_add(1, Ordering::Relaxed);
        if n < 12 || n % 600 == 0 {
            log::info!(
                "fog[{why}] #{n}: mode={} density={:.6} near={:.3} far={:.3} color=({:.3},{:.3},{:.3}) depthNear={:.3} depthFar={:.3}",
                self.fog_mode,
                self.fog_density,
                self.fog_near,
                self.fog_far,
                self.fog_color[0],
                self.fog_color[1],
                self.fog_color[2],
                self.fog_depth_near,
                self.fog_depth_far,
            );
        }
    }

    fn apply_fog(&mut self) {
        self.log_fog("apply");
        self.renderer.set_fog(
            self.fog_mode,
            self.fog_density,
            self.fog_near,
            self.fog_far,
            self.fog_color,
        );
    }

    /// `_THRASH_getstate@4`.
    pub fn get_state(&self, state: u32) -> u32 {
        self.states
            .get(&(state & 0xFFFF))
            .map(|v| v.as_u32())
            .unwrap_or(0)
    }

    /// Float-typed state (gamma 46, fog density 14).
    pub fn set_state_f32(&mut self, state: u32, value: f32) {
        self.set_state(state, value);
    }

    pub fn get_state_f32(&self, state: u32) -> f32 {
        self.states
            .get(&(state & 0xFFFF))
            .map(|v| v.as_f32())
            .unwrap_or(0.0)
    }

    /// GPU fog parameters (mode 0 off, 1 linear, 2 exp, 3 exp2).
    pub fn set_fog(&mut self, mode: u32, density: f32, near: f32, far: f32, color: [f32; 3]) {
        self.renderer.set_fog(mode, density, near, far, color);
    }

    /// Convenience wrapper for the alpha test (state 36=enable, 64=func).
    pub fn set_alpha_test(&mut self, func: u32, reference: f32) {
        self.renderer.set_alpha_test(func, reference);
    }

    /// Pipeline-relevant render state (vulkana keys pipelines by these four).
    pub fn view_state_key(&self) -> ViewStateKey {
        ViewStateKey {
            depth: self.state.depth_test,
            zwrite: self.state.depth_write,
            cull: self.state.cull,
            blend: if self.state.alpha_blend {
                self.state.blend_mode
            } else {
                0
            },
        }
    }

    pub fn state_snapshot(&self) -> &std::collections::HashMap<u32, StateValue> {
        &self.states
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
        self.upload_failed = false;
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
        match self.renderer.push_vertices(vertices) {
            Some(first) => first,
            None => {
                self.upload_failed = true;
                0
            }
        }
    }

    /// Draw indices against previously uploaded vertices, with the currently
    /// selected texture.
    pub fn draw_indices(
        &mut self,
        first_vertex: u32,
        indices: &[u32],
        tint: [f32; 4],
    ) -> Result<()> {
        if self.upload_failed || indices.is_empty() {
            return Ok(());
        }
        let tex = self
            .current_texture
            .and_then(|t| self.texture_slots.get(t.0 as usize).copied().flatten())
            .unwrap_or_else(|| self.renderer.white_texture());
        let Some(first_index) = self.renderer.push_indices(indices) else {
            return Ok(());
        };
        // Stage markers do not map 1:1 to world/UI order inside a frame, so the
        // depth-test heuristic stays authoritative for pipeline selection.
        let ui = !self.state.depth_test;
        self.renderer.draw_range(
            first_vertex,
            first_index,
            indices.len() as u32,
            tex,
            tint,
            ui,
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

    /// Screen-space line as a thin quad (HUD needles, debug vectors).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        width: f32,
        color: u32,
        tint: [f32; 4],
    ) -> Result<()> {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let nx = -dy / len * width * 0.5;
        let ny = dx / len * width * 0.5;
        let verts = [
            Rvx::new(x0 + nx, y0 + ny, 0.0, 1.0, color, 0.0, 0.0),
            Rvx::new(x1 + nx, y1 + ny, 0.0, 1.0, color, 0.0, 0.0),
            Rvx::new(x1 - nx, y1 - ny, 0.0, 1.0, color, 0.0, 0.0),
            Rvx::new(x0 - nx, y0 - ny, 0.0, 1.0, color, 0.0, 0.0),
        ];
        let indices = [0u32, 1, 2, 0, 2, 3];
        let prev = self.current_texture;
        self.set_texture(None);
        self.draw_mesh(&verts, &indices, tint)?;
        self.set_texture(prev);
        Ok(())
    }

    /// Axis-aligned textured quad in screen space (menus, HUD, fonts).
    #[allow(clippy::too_many_arguments)]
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

    /// Textured quad rotated by `angle` radians around its centre (screen
    /// space). Used for the heading-up minimap.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_quad_rotated(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        uv: [f32; 4],
        angle: f32,
        color: u32,
        tint: [f32; 4],
    ) -> Result<()> {
        let (cx, cy) = (x + w * 0.5, y + h * 0.5);
        let (s, c) = angle.sin_cos();
        let rot = |px: f32, py: f32| -> (f32, f32) {
            (
                cx + (px - cx) * c - (py - cy) * s,
                cy + (px - cx) * s + (py - cy) * c,
            )
        };
        let (x0, y0) = rot(x, y);
        let (x1, y1) = rot(x + w, y);
        let (x2, y2) = rot(x + w, y + h);
        let (x3, y3) = rot(x, y + h);
        let verts = [
            Rvx::new(x0, y0, 0.0, 1.0, color, uv[0], uv[1]),
            Rvx::new(x1, y1, 0.0, 1.0, color, uv[2], uv[1]),
            Rvx::new(x2, y2, 0.0, 1.0, color, uv[2], uv[3]),
            Rvx::new(x3, y3, 0.0, 1.0, color, uv[0], uv[3]),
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

/// CPU shadow of the window returned by [`ThrashDriver::lock_window`].
#[derive(Debug, Clone)]
pub struct WindowLock {
    pub width: u32,
    pub height: u32,
    /// Bytes per row (width * 4).
    pub stride: usize,
    /// Tightly packed RGBA8, top-down.
    pub pixels: Vec<u8>,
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

    #[test]
    fn state_value_keeps_float_bits() {
        let v = StateValue::from(1.5f32);
        assert_eq!(v.as_f32(), 1.5);
        assert_eq!(v.as_u32(), 1.5f32.to_bits());
        assert_eq!(StateValue::from(7u32).as_u32(), 7);
    }

    #[test]
    fn state_value_pointer_roundtrip() {
        let mut word = 0xDEAD_BEEFu32;
        let ptr = &mut word as *mut u32 as *mut core::ffi::c_void;
        let v = StateValue::from(ptr);
        assert_eq!(v.as_ptr(), ptr);
        assert_eq!(v.as_u32(), ptr as usize as u32);
    }

    #[test]
    fn state_ids_match_azhs() {
        assert_eq!(state::ZBUFFER, 4);
        assert_eq!(state::ZWRITE, 57);
        assert_eq!(state::CULL, 2);
        assert_eq!(state::ALPHA_BLEND, 10);
        assert_eq!(state::GAMMA, 46);
        assert_eq!(state::TOGGLE, 60);
    }
}
