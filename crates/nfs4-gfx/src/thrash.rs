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
use std::sync::Arc;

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
    /// D3D/Vulkan compare op 0..7 for state 40 (default 3 = LESS_EQUAL).
    pub zfunc: u8,
}

pub mod state {
    // Values recovered from AZHS `RendererModule.Basic.hxx` / the retail DX7
    // renderer. The high 16 bits may carry a texture stage index.
    pub const TEXTURE: u32 = 1;
    pub const CULL: u32 = 2;
    pub const ZBUFFER: u32 = 4;
    pub const Z_FUNC: u32 = 40;
    pub const SHADE: u32 = 6;
    pub const TEXTURE_FILTER: u32 = 7;
    pub const ALPHA_BLEND: u32 = 10;
    /// Retail accepts 0x38 and 0x68 ("ALPHA_BLEND_PRESET") for blending;
    /// the game uses 0x68 for every in-race toggle.
    pub const ALPHA_BLEND_PRESET: u32 = 0x68;
    pub const ALPHA_BLEND_PRESET_ALT: u32 = 0x38;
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

/// Retail `sub_100346D0`: only cull values 0..2 are used; larger values are
/// treated as no culling.
fn retail_cull(value: u32) -> u8 {
    if value <= 2 {
        value as u8
    } else {
        0
    }
}

/// Retail state 0x15 keeps enable (0/1) and type (2=linear, 4=exp, 8=exp2)
/// separate.  Translate to this renderer's 0/1/2/3 encoding.
fn retail_fog_mode(enabled: bool, fog_type: u32) -> u32 {
    if !enabled {
        return 0;
    }
    match fog_type {
        2 => 1,
        4 => 2,
        8 => 3,
        _ => 0,
    }
}

/// Retail state 0x18/0x66: clamp the integer raw bias to 16 and apply it in
/// depth units (retail shader: f32(min(raw,16))/32768).
fn retail_depth_bias(raw: u32) -> f32 {
    raw.min(16) as f32 / 32768.0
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
    /// Game gamma used for clear color gamma correction (retail 0x10034F40
    /// uses pow(c, 1/max(gamma,0.25)), same exponent as the shader).
    clear_gamma: f32,
    alpha_func: u32,
    alpha_ref: f32,
    /// State 0x18/0x66 converted to NDC bias; only applied while depth test
    /// (state 4 / byte_11095B7E) is enabled, matching sub_10034C30.
    depth_bias: f32,
    fog_mode: u32,
    /// Retail keeps the fog enable flag (state 21 value 0/1) separate from the
    /// fog type (value 2/4/8).  `fog_mode` is the renderer-facing encoding.
    fog_enabled: bool,
    fog_type: u32,
    fog_density: f32,
    fog_near: f32,
    fog_far: f32,
    fog_depth_near: f32,
    fog_depth_far: f32,
    fog_color: [f32; 3],
    /// Raw state 0x38/0x68 preset (0..3); the pipeline mapping in
    /// `state.blend_mode` loses the raw value needed by the race overlay gate.
    blend_preset_raw: u32,
    /// Retail byte_110CF76E: split overlay render pass active.  Bit4 of the
    /// fragment flags (overlay force opaque) is `overlay_active && !alpha_blend`.
    state706_live: bool,

    overlay_active: bool,
    /// CPU copies of every texture slot, kept only when the memory snapshot
    /// recorder is enabled.  They make a self-contained baseline possible.
    texture_shadow: Vec<Option<crate::memjournal::TextureShadow>>,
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
    /// State 40 depth compare op (0..7, default 3 = LESS_OR_EQUAL).
    pub zfunc: u8,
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
            zfunc: 3,
        }
    }
}

/// Retail 0x10034F40 clear color: state 3 stores 0x00RRGGBB, alpha is
/// always 1.0, components are clamped to [0,1] then raised to
/// 1/max(gamma, 0.25) (the same inverse-gamma exponent as the shader).
pub(crate) fn gamma_clear_color(argb: u32, gamma: f32) -> [f32; 4] {
    let g = if gamma.is_finite() && gamma > 0.0 {
        gamma.max(0.25)
    } else {
        1.0
    };
    let inv = 1.0 / g;
    let mut c = [
        ((argb >> 16) & 0xFF) as f32 / 255.0,
        ((argb >> 8) & 0xFF) as f32 / 255.0,
        (argb & 0xFF) as f32 / 255.0,
    ];
    for v in &mut c {
        *v = v.clamp(0.0, 1.0).powf(inv);
    }
    [c[0], c[1], c[2], 1.0]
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
            clear_gamma: 1.0,
            alpha_func: 5, // D3DCMP_GREATER
            alpha_ref: 0.0,
            depth_bias: 0.0,
            fog_mode: 0,
            fog_enabled: false,
            fog_type: 2, // static retail default: linear
            fog_density: 1.0,
            fog_near: 0.0,
            fog_far: 1000.0,
            fog_depth_near: 0.0,
            fog_depth_far: 1.0,
            fog_color: [0.0, 0.0, 0.0],
            blend_preset_raw: 0,
            state706_live: false,
            overlay_active: false,
            texture_shadow: Vec::new(),
        }
    }

    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    pub fn renderer_mut(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    /// Capture the complete logical baseline of this driver for the memory
    /// journal.  Call this at a frame boundary (after `end_frame`): render
    /// passes are closed and the texture shadows are stable.
    pub fn journal_make_baseline(&self) -> crate::memjournal::DriverBaseline {
        let mut states = Vec::with_capacity(self.states.len());
        for (k, v) in &self.states {
            states.push((*k, crate::memjournal::state_kind(*v), v.as_u32()));
        }
        crate::memjournal::DriverBaseline {
            msaa_config: crate::renderer::current_msaa_config(),
            anisotropy_config: crate::renderer::current_anisotropy_config(),
            states,
            state: self.state,
            clear_color: self.clear_color,
            clear_gamma: self.clear_gamma,
            alpha_func: self.alpha_func,
            alpha_ref: self.alpha_ref,
            depth_bias: self.depth_bias,
            fog_mode: self.fog_mode,
            fog_enabled: self.fog_enabled,
            fog_type: self.fog_type,
            fog_density: self.fog_density,
            fog_near: self.fog_near,
            fog_far: self.fog_far,
            fog_depth_near: self.fog_depth_near,
            fog_depth_far: self.fog_depth_far,
            fog_color: self.fog_color,
            blend_preset_raw: self.blend_preset_raw,
            state706_live: self.state706_live,
            overlay_active: self.overlay_active,
            current_texture: self.current_texture.map(|t| t.0),
            textures: self.texture_shadow.clone(),
            visual: self.renderer.journal_visual_baseline(),
        }
    }

    /// Reconstruct the baseline on a fresh driver.  Used by `memory_replay`;
    /// no game process or capture stream is involved.
    pub fn journal_apply_baseline(&mut self, b: &crate::memjournal::DriverBaseline) -> Result<()> {
        self.states.clear();
        for (k, kind, bits) in &b.states {
            self.states
                .insert(*k, crate::memjournal::state_from_kind(*kind, *bits));
        }
        self.state = b.state;
        self.clear_color = b.clear_color;
        self.clear_gamma = b.clear_gamma;
        self.alpha_func = b.alpha_func;
        self.alpha_ref = b.alpha_ref;
        self.depth_bias = b.depth_bias;
        self.fog_mode = b.fog_mode;
        self.fog_enabled = b.fog_enabled;
        self.fog_type = b.fog_type;
        self.fog_density = b.fog_density;
        self.fog_near = b.fog_near;
        self.fog_far = b.fog_far;
        self.fog_depth_near = b.fog_depth_near;
        self.fog_depth_far = b.fog_depth_far;
        self.fog_color = b.fog_color;
        self.blend_preset_raw = b.blend_preset_raw;
        self.state706_live = b.state706_live;
        self.overlay_active = b.overlay_active;
        self.upload_failed = false;
        self.scratch = None;
        self.lock_pending = None;

        self.texture_slots.clear();
        self.texture_shadow.clear();
        self.current_texture = None;
        for (i, t) in b.textures.iter().enumerate() {
            let handle = match t {
                Some(t) => self.alloc_texture(t.width, t.height, &t.rgba)?,
                None => {
                    let h = self.alloc_texture_empty(1, 1)?;
                    self.free_texture(h);
                    h
                }
            };
            if handle.0 as usize != i {
                anyhow::bail!(
                    "baseline texture slot mismatch: expected {i}, got {}",
                    handle.0
                );
            }
        }
        self.current_texture = b.current_texture.map(Texture);
        self.renderer.journal_restore_visual(&b.visual);
        Ok(())
    }

    pub fn alloc_texture(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<Texture> {
        let id = self.renderer.create_texture(width, height, rgba)?;
        let handle = Texture(self.texture_slots.len() as u32);
        self.texture_slots.push(Some(id));
        let shadow = if crate::memjournal::enabled() {
            Some(crate::memjournal::TextureShadow {
                width,
                height,
                rgba: Arc::new(rgba.to_vec()),
            })
        } else {
            None
        };
        self.texture_shadow.push(shadow);
        crate::memjournal::record(crate::memjournal::Event::AllocTexture {
            slot: handle.0,
            width,
            height,
        });
        if rgba.iter().any(|&b| b != 0) {
            crate::memjournal::record(crate::memjournal::Event::UpdateTexture {
                slot: handle.0,
                width,
                height,
                bytes: rgba.to_vec(),
            });
        }
        Ok(handle)
    }

    pub fn set_texture(&mut self, texture: Option<Texture>) {
        self.current_texture = texture;
        // Retail 0x10020CA0 calls sub_100362A0 (batch flush) when the handle
        // changes; that clears byte_11095B27 after the accumulated batch.
        self.state706_live = false;
        self.apply_flags();
        crate::memjournal::record(crate::memjournal::Event::SetTexture(texture.map(|t| t.0)));
    }

    /// Nearest-neighbour sampling for HUD art (retail upscales tiny HUD sprites
    /// with point sampling).
    /// Clear depth inside a screen rect (secondary views).
    pub fn clear_depth_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.renderer.clear_depth_rect(x, y, w, h);
        crate::memjournal::record(crate::memjournal::Event::ClearDepthRect(x, y, w, h));
    }

    pub fn set_point_filter(&mut self, on: bool) {
        self.renderer.set_point_filter(on);
        crate::memjournal::record(crate::memjournal::Event::SetPointFilter(on));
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
        let result = self.renderer.update_texture(slot, width, height, rgba);
        if result.is_ok() && crate::memjournal::enabled() {
            if let Some(entry) = self.texture_shadow.get_mut(texture.0 as usize) {
                *entry = Some(crate::memjournal::TextureShadow {
                    width,
                    height,
                    rgba: Arc::new(rgba.to_vec()),
                });
            }
            crate::memjournal::record(crate::memjournal::Event::UpdateTexture {
                slot: texture.0,
                width,
                height,
                bytes: rgba.to_vec(),
            });
        }
        result
    }

    /// Drop all texture handles (`THRASH_treset`).
    pub fn reset_textures(&mut self) {
        self.renderer.reset_textures();
        self.texture_slots.clear();
        self.texture_shadow.clear();
        self.current_texture = None;
        self.scratch = None;
        crate::memjournal::record(crate::memjournal::Event::ResetTextures);
    }

    /// Destroy one texture handle (`THRASH_tfree`).
    pub fn free_texture(&mut self, texture: Texture) {
        let idx = texture.0 as usize;
        if let Some(slot) = self.texture_slots.get(idx).copied().flatten() {
            self.renderer.free_texture(slot);
            if let Some(s) = self.texture_slots.get_mut(idx) {
                *s = None;
            }
            if let Some(s) = self.texture_shadow.get_mut(idx) {
                *s = None;
            }
            crate::memjournal::record(crate::memjournal::Event::FreeTexture(texture.0));
        }
        if self.current_texture == Some(texture) {
            self.current_texture = None;
        }
        if let Some((scratch, _, _)) = self.scratch {
            if scratch == texture {
                self.scratch = None;
            }
        }
    }

    /// Set the 4:3 logical viewport used by the game (letterbox).
    pub fn set_logical_rect(&mut self, x: u32, y: u32, width: u32, height: u32) {
        self.renderer.set_logical_rect(x, y, width, height);
        crate::memjournal::record(crate::memjournal::Event::SetLogicalRect(
            x as i32, y as i32, width, height,
        ));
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
        let stored = value.into();
        let key = state & 0xFFFF;
        self.states.insert(key, stored);
        let value = stored.as_u32();
        // Retail byte_11095B27 is a one-batch colour-key flag: sub_10020490
        // sets it on setstate(0x2C2) and sub_100362A0 clears it after the
        // flushed batch is drawn (any state change flushes).  Keeping it
        // glued to states[0x2C2] discards dark pixels of cars for the whole
        // race (missing car parts); the live flag matches the retail flush.
        if key == 0x2C2 {
            self.state706_live = value != 0;
        } else {
            self.state706_live = false;
        }
        match key {
            state::ZBUFFER => {
                self.state.depth_test = value != 0;
                self.renderer.set_depth_bias(if self.state.depth_test {
                    self.depth_bias
                } else {
                    0.0
                });
            }
            state::ZWRITE | state::ZWRITE_ALT => self.state.depth_write = value != 0,
            state::Z_FUNC => {
                // Retail state 40: values > 7 use default 3; the 0..7 value
                // is the VkCompareOp/D3D compare code directly.
                self.state.zfunc = if value <= 7 { value as u8 } else { 3 };
            }
            state::ALPHA_BLEND => self.state.alpha_blend = value != 0,
            state::ALPHA_BLEND_PRESET | state::ALPHA_BLEND_PRESET_ALT => {
                self.blend_preset_raw = value;
                // Retail (sub_100346D0 + pipeline table): the preset picks the
                // blend factors, it does NOT enable/disable blending.  The game
                // sends 0 for normal alpha blending most of the time, so treating
                // 0 as "off" turned smoke and the sky haze opaque.
                // 0x100346D0 index mapping: preset 1 -> index 2
                // (SRC_ALPHA/ONE coloured, ONE/ONE alpha), preset 2 -> index 4
                // (ZERO/ONE_MINUS_SRC_ALPHA, alpha ZERO/ONE_MINUS), preset 3
                // -> index 3 (DST_COLOR/ZERO, alpha DST_ALPHA/ZERO), other ->
                // index 1 (SRC_ALPHA/ONE_MINUS_SRC_ALPHA).
                self.state.blend_mode = match value {
                    1 => 2,
                    2 => 4,
                    3 => 3,
                    _ => 1,
                };
            }
            state::CULL => self.state.cull = retail_cull(value),
            state::FOG => {
                // Retail setstate 0x15: value 0 disables fog, value 1 enables
                // fog while preserving the previously selected type, and
                // values 2/4/8 select the type without changing the enable
                // flag (sub_10020490 case 0x15).  The shader compares the raw
                // type: 2 = linear, 4 = exp, 8 = exp2.
                match value {
                    0 => self.fog_enabled = false,
                    1 => self.fog_enabled = true,
                    2 | 4 | 8 => self.fog_type = value,
                    _ => {}
                }
                self.fog_mode = retail_fog_mode(self.fog_enabled, self.fog_type);
                self.state.fog = self.fog_mode != 0;
                self.apply_fog();
            }
            14 => {
                // SELECT_FOG_DENSITY: small integers are divisors, otherwise float bits.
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
            state::DEPTH_BIAS | 0x66 => {
                // Retail accepts both 0x18 and 0x66, clamps the integer to 16
                // and the vertex shader adds min(raw,16)/32768 to z.  Our
                // 64-bit host passes a float here; keep that path unchanged.
                let bias = match stored {
                    StateValue::F32(v) => v,
                    _ => retail_depth_bias(value),
                };
                self.depth_bias = bias;
                self.renderer
                    .set_depth_bias(if self.state.depth_test { bias } else { 0.0 });
            }
            state::GAMMA => {
                // The retail driver does not take gamma from THRASH state 46:
                // it reads the game's global 0x7C3D60 per draw.  Keep the
                // float spelling for our 64-bit host, which intentionally
                // uses this state for its own gamma; the x86 retail driver
                // polls 0x7C3D60 in gpu::ensure_frame instead.
                #[cfg(not(all(windows, target_arch = "x86")))]
                if let StateValue::F32(v) = stored {
                    self.renderer.set_gamma(v);
                }
                #[cfg(all(windows, target_arch = "x86"))]
                let _ = stored;
            }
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
                // Retail stores the whole value and uses its low byte as the
                // alpha reference (sub_10034C30).
                self.alpha_ref = (value & 0xFF) as f32 / 255.0;
                self.apply_alpha_test();
            }
            state::ALPHA_FUNC => {
                // SELCT_ALPHA_FUNCTION: 0..7 D3DCMP, driver stores function 1..8.
                self.alpha_func = (value.min(7) + 1).max(1);
                self.apply_alpha_test();
            }
            state::TEXTURE_FILTER => {
                // Retail 0x10020490 state 7 (FILTER_MODE) is cache-only:
                // the retail driver creates both repeat and clamp samplers
                // with linear mag/min filters and never changes the sampler
                // from this state.  Keep the cache but do not toggle point
                // filtering here (host callers can still call
                // set_point_filter directly for HUD art).
                self.state.texture_filter_linear = value != 0;
            }
            state::TEXTURE_ADDRESS => {
                // Retail sub_100337D0 / sub_100316D0: value == 1 selects
                // REPEAT, every other value selects CLAMP_TO_EDGE.
                self.renderer.set_texture_address_repeat(value == 1);
            }
            _ => log::trace!("THRASH state 0x{key:x} = 0x{value:x}"),
        }
        self.renderer.set_view_key(self.view_state_key());
        self.apply_flags();
        crate::memjournal::record(crate::memjournal::Event::SetState {
            key: state,
            kind: crate::memjournal::state_kind(stored),
            bits: stored.as_u32(),
        });
    }

    /// Retail sub_10034C30 fragment flags (bit2 perspective correction is
    /// maintained separately by the renderer's game-global poll):
    ///   bit0 state 706 (colour key discard)
    ///   bit1 alpha test enable
    ///   bit3 LIGHTING_SHADING == 2 (add specular)
    ///   bit4 race overlay force opaque (0x10034C30: split active && !alpha blend)
    ///   bit5 Z enable + Z write + alpha blend + blend preset != 3
    fn apply_flags(&mut self) {
        let mut bits = 0u32;
        if self.state706_live {
            bits |= 1;
        }
        if self.state.alpha_test {
            bits |= 2;
        }
        if self
            .states
            .get(&state::SHADE)
            .map(|v| v.as_u32() == 2)
            .unwrap_or(false)
        {
            bits |= 8;
        }
        if self.overlay_active && !self.state.alpha_blend {
            bits |= 16;
        }
        if self.state.depth_test
            && self.state.depth_write
            && self.state.alpha_blend
            && self.state.blend_mode != 3
        {
            bits |= 32;
        }
        self.renderer.set_non_perspective_flags(bits);
    }

    fn apply_alpha_test(&mut self) {
        let func = if self.state.alpha_test {
            self.alpha_func.max(1)
        } else {
            0
        };
        self.renderer.set_alpha_test(func, self.alpha_ref);
    }

    fn apply_fog(&mut self) {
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

    pub fn set_overlay_active(&mut self, active: bool) {
        if self.overlay_active != active {
            self.overlay_active = active;
            self.apply_flags();
        }
        crate::memjournal::record(crate::memjournal::Event::SetOverlayActive(active));
    }

    pub fn overlay_active(&self) -> bool {
        self.overlay_active
    }

    /// Retail 0x10029E80: finish the main render pass and begin the requested
    /// overlay layer (normally layer 2).  Sets `byte_110CF76E` (overlay active)
    /// and keeps the fragment flag bit4 in sync.
    pub fn begin_overlay_hud(&mut self, layer: u8) -> Result<()> {
        self.renderer.begin_overlay_hud(layer)?;
        if !self.overlay_active {
            self.overlay_active = true;
            self.apply_flags();
        }
        crate::memjournal::record(crate::memjournal::Event::BeginOverlayHud(layer));
        Ok(())
    }

    /// Retail 0x1002A130: switch overlay layers (0 is a no-op; re-entering the
    /// current layer is a no-op, and layer 1 is marked used).
    pub fn switch_overlay_layer(&mut self, layer: u8) -> Result<()> {
        let result = self.renderer.switch_overlay_layer(layer);
        if result.is_ok() {
            crate::memjournal::record(crate::memjournal::Event::SwitchOverlayLayer(layer));
        }
        result
    }

    /// Retail 0x1002A3A0: end the overlay pass, composite layer 1 when used
    /// followed by layer 2, and leave the swapchain image presented.
    pub fn composite_overlay(&mut self, layer1_used: bool) -> Result<()> {
        let result = self.renderer.composite_overlay(layer1_used);
        if self.overlay_active {
            self.overlay_active = false;
            self.apply_flags();
        }
        if result.is_ok() {
            crate::memjournal::record(crate::memjournal::Event::CompositeOverlay(layer1_used));
        }
        result
    }

    pub fn current_overlay_layer(&self) -> u8 {
        self.renderer.current_overlay_layer()
    }

    pub fn overlay_layer1_used(&self) -> bool {
        self.renderer.overlay_layer1_used()
    }

    pub fn blend_preset_raw(&self) -> u32 {
        self.blend_preset_raw
    }

    pub fn overlay_alpha_blend(&self) -> bool {
        self.state.alpha_blend
    }

    pub fn overlay_depth_write(&self) -> bool {
        self.state.depth_write
    }

    pub fn overlay_alpha_test(&self) -> bool {
        self.state.alpha_test
    }

    pub fn overlay_depth_test(&self) -> bool {
        self.state.depth_test
    }

    pub fn overlay_fog_enabled(&self) -> bool {
        self.fog_enabled
    }

    pub fn overlay_state706(&self) -> bool {
        self.state706_live
    }

    /// Retail sub_100362A0 flush side effect: clears the live colour-key
    /// flag (called from THRASH_flushwindow).
    pub fn clear_live_state706(&mut self) {
        if self.state706_live {
            self.state706_live = false;
            self.apply_flags();
        }
        crate::memjournal::record(crate::memjournal::Event::ClearLiveState706);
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
            zfunc: if self.state.depth_test {
                self.state.zfunc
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
        crate::memjournal::record(crate::memjournal::Event::SetClearColor(argb));
    }

    pub fn set_clear_gamma(&mut self, gamma: f32) {
        self.clear_gamma = if gamma.is_finite() && (0.25..=4.0).contains(&gamma) {
            gamma
        } else {
            1.0
        };
        crate::memjournal::record(crate::memjournal::Event::SetClearGamma(gamma));
    }

    /// `_THRASH_clearwindow@0`.
    pub fn clear_window(&mut self) {
        self.renderer.clear_color = gamma_clear_color(self.clear_color, self.clear_gamma);
        crate::memjournal::record(crate::memjournal::Event::ClearWindow);
    }

    pub fn begin_frame(&mut self) -> Result<bool> {
        self.upload_failed = false;
        let result = self.renderer.begin_frame();
        if result.is_ok() {
            crate::memjournal::record(crate::memjournal::Event::BeginFrame);
        }
        result
    }

    pub fn end_frame(&mut self) -> Result<()> {
        let result = self.renderer.end_frame();
        // end_frame auto-composites an open overlay pass; keep the driver's
        // byte_110CF76E mirror in sync for the next frame.
        if self.overlay_active && !self.renderer.overlay_pass_active() {
            self.overlay_active = false;
            self.apply_flags();
        }
        if result.is_ok() {
            crate::memjournal::record(crate::memjournal::Event::EndFrame);
        }
        result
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
        // 2d5a305: the renderer's pipeline key is whatever `set_state` pushed;
        // engine callers mutate `state.*` directly (legacy API), so reflect the
        // current struct here or those changes are silently ignored.
        self.renderer.set_view_key(self.view_state_key());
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
        self.renderer.set_view_key(self.view_state_key());
        let result = self.renderer.draw(vertices, indices, tex, tint, !self.state.depth_test);
        if result.is_ok() {
            crate::memjournal::record(crate::memjournal::Event::DrawMesh {
                vertices: vertices.to_vec(),
                indices: indices.to_vec(),
                tint,
            });
        }
        result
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

    /// Retail 0x10037FD0: expand a segment using the complete endpoint RVX
    /// attributes (x/y/z/rhw/color/specular/u/v) while keeping the current
    /// texture and render state.  Width is the caller-selected pixel width.
    pub fn draw_line_vertices(&mut self, a: Rvx, b: Rvx, width: f32, tint: [f32; 4]) -> Result<()> {
        if !(a.x.is_finite()
            && a.y.is_finite()
            && b.x.is_finite()
            && b.y.is_finite()
            && width.is_finite()
            && width > 0.0
            && tint.iter().all(|t| t.is_finite()))
        {
            return Ok(());
        }
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let len = (dx * dx + dy * dy).sqrt().max(1e-4);
        let nx = -dy / len * width * 0.5;
        let ny = dx / len * width * 0.5;
        let verts = [
            Rvx {
                x: a.x + nx,
                y: a.y + ny,
                ..a
            },
            Rvx {
                x: b.x + nx,
                y: b.y + ny,
                ..b
            },
            Rvx {
                x: b.x - nx,
                y: b.y - ny,
                ..b
            },
            Rvx {
                x: a.x - nx,
                y: a.y - ny,
                ..a
            },
        ];
        let indices = [0u32, 1, 2, 0, 2, 3];
        self.draw_mesh(&verts, &indices, tint)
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
        assert_eq!(state::ALPHA_BLEND_PRESET, 0x68);
        assert_eq!(state::ALPHA_BLEND_PRESET_ALT, 0x38);
    }

    #[test]
    fn retail_state_encodings_match_vulkana() {
        // state 13 selects repeat only when the value is exactly 1
        assert_eq!(state::TEXTURE_ADDRESS, 13);
        // state 0x66 is the depth-bias alias
        assert_eq!(state::DEPTH_BIAS, 0x18);
        // state 2 cull: values above 2 mean "no cull" in sub_100346D0
        assert_eq!(retail_cull(0), 0);
        assert_eq!(retail_cull(1), 1);
        assert_eq!(retail_cull(2), 2);
        assert_eq!(retail_cull(3), 0);
        assert_eq!(retail_cull(255), 0);
        // state 0x15: enable/type are independent; shader types are 2/4/8
        assert_eq!(retail_fog_mode(false, 2), 0);
        assert_eq!(retail_fog_mode(true, 2), 1);
        assert_eq!(retail_fog_mode(true, 4), 2);
        assert_eq!(retail_fog_mode(true, 8), 3);
        assert_eq!(retail_fog_mode(true, 1), 0);
        // state 0x18/0x66: raw integer clamp 16, /32768 depth units
        assert_eq!(retail_depth_bias(0), 0.0);
        assert_eq!(retail_depth_bias(12), 12.0 / 32768.0);
        assert_eq!(retail_depth_bias(16), 16.0 / 32768.0);
        assert_eq!(retail_depth_bias(0xFFFF), 16.0 / 32768.0);
    }
}

#[cfg(test)]
mod clear_color_tests {
    use super::gamma_clear_color;

    #[test]
    fn clear_color_matches_sub_10034f40_gamma() {
        let c = gamma_clear_color(0x00FF8000, 1.0);
        assert!((c[0] - 1.0).abs() < 1e-6);
        assert!((c[1] - 128.0 / 255.0).abs() < 1e-6);
        assert!((c[2] - 0.0).abs() < 1e-6);
        assert_eq!(c[3], 1.0);
        // gamma=2 => pow(c, 0.5)
        let c = gamma_clear_color(0x00408000, 2.0);
        assert!((c[0] - (64.0f32 / 255.0).sqrt()).abs() < 1e-6);
        assert!((c[1] - (128.0f32 / 255.0).sqrt()).abs() < 1e-6);
        assert_eq!(c[3], 1.0);
        // invalid/too-small gamma clamps to 0.25 or defaults to 1.0.
        let c0 = gamma_clear_color(0x00FFFFFF, 0.0);
        assert!((c0[0] - 1.0).abs() < 1e-6);
        let c_lo = gamma_clear_color(0x00808080, 0.1);
        assert!((c_lo[0] - (128.0f32 / 255.0).powf(4.0)).abs() < 1e-5);
    }
}
