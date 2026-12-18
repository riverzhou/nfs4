//! In-memory frame journal for the memory replayer.
//!
//! This module knows nothing about RenderDoc or Vulkan capture files.  When
//! `NFS4_MEMORY_SNAPSHOT=<path>` is present in the *game process* the THRASH
//! driver keeps:
//!
//! * a baseline snapshot of its logical state at the end of each frame
//!   (including CPU shadows of every live texture),
//! * the ordered THRASH-level draw/state/texture operations of the following
//!   frame.
//!
//! Creating `<path>.trigger` asks the driver to write that baseline + event
//! tape to `<path>` at the next `present`.  A replayer can therefore call the
//! exact same `ThrashDriver` methods in order; it never reads a render-doc
//! container or an XML stream.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use ash::vk;

use crate::thrash::{StateValue, ThrashState, ViewStateKey};
use crate::Rvx;

pub const MAGIC: &[u8; 8] = b"NFS4MEMJ";
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl RectI {
    pub fn from_vk(r: vk::Rect2D) -> Self {
        Self {
            x: r.offset.x,
            y: r.offset.y,
            w: r.extent.width,
            h: r.extent.height,
        }
    }

    pub fn to_vk(self) -> vk::Rect2D {
        vk::Rect2D {
            offset: vk::Offset2D {
                x: self.x,
                y: self.y,
            },
            extent: vk::Extent2D {
                width: self.w,
                height: self.h,
            },
        }
    }
}

#[derive(Clone)]
pub struct TextureShadow {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
}

pub struct VisualBaseline {
    pub view_key: ViewStateKey,
    pub depth_bias: f32,
    pub gamma: f32,
    pub alpha_func: u32,
    pub alpha_reference: f32,
    pub fog_mode: u32,
    pub fog_density: f32,
    pub fog_near: f32,
    pub fog_far: f32,
    pub fog_depth_near: f32,
    pub fog_depth_far: f32,
    pub fog_color: [f32; 3],
    pub flags: u32,
    pub use_point: bool,
    pub use_repeat: bool,
    pub logical: RectI,
    pub hud_fit: Option<RectI>,
    pub scissor: Option<RectI>,
    pub clear_color: [f32; 4],
    pub freeze_auto: bool,
}

pub struct DriverBaseline {
    pub msaa_config: i32,
    pub anisotropy_config: i32,
    /// (key, kind: 0=U32 1=F32 2=Ptr, value bits)
    pub states: Vec<(u32, u8, u32)>,
    pub state: ThrashState,
    pub clear_color: u32,
    pub clear_gamma: f32,
    pub alpha_func: u32,
    pub alpha_ref: f32,
    pub depth_bias: f32,
    pub fog_mode: u32,
    pub fog_enabled: bool,
    pub fog_type: u32,
    pub fog_density: f32,
    pub fog_near: f32,
    pub fog_far: f32,
    pub fog_depth_near: f32,
    pub fog_depth_far: f32,
    pub fog_color: [f32; 3],
    pub blend_preset_raw: u32,
    pub state706_live: bool,
    pub overlay_active: bool,
    pub current_texture: Option<u32>,
    /// One entry per `ThrashDriver::texture_slots` position; `None` = free hole.
    pub textures: Vec<Option<TextureShadow>>,
    pub visual: VisualBaseline,
}

/// Replayable THRASH-level event.  Values are already the driver-internal
/// values (texture slots rather than game handles), so replay is a direct
/// call sequence on `ThrashDriver`.
pub enum Event {
    SetLogicalRect(i32, i32, u32, u32),
    ClearDepthRect(u32, u32, u32, u32),
    SetPointFilter(bool),
    SetState {
        key: u32,
        kind: u8,
        bits: u32,
    },
    SetOverlayActive(bool),
    SetTexture(Option<u32>),
    AllocTexture {
        slot: u32,
        width: u32,
        height: u32,
    },
    UpdateTexture {
        slot: u32,
        width: u32,
        height: u32,
        bytes: Vec<u8>,
    },
    ResetTextures,
    FreeTexture(u32),
    ClearLiveState706,
    SetClearColor(u32),
    SetClearGamma(f32),
    ClearWindow,
    BeginFrame,
    EndFrame,
    BeginOverlayHud(u8),
    SwitchOverlayLayer(u8),
    CompositeOverlay(bool),
    DrawMesh {
        vertices: Vec<Rvx>,
        indices: Vec<u32>,
        tint: [f32; 4],
    },
    DrawLineVertices {
        a: Rvx,
        b: Rvx,
        width: f32,
        tint: [f32; 4],
    },
    SetHudFitArea(Option<RectI>),
    SetGamma(f32),
    SetPerspectiveCorrection(bool),
}

impl Event {
    fn opcode(&self) -> u16 {
        match self {
            Event::SetLogicalRect(..) => 0,
            Event::ClearDepthRect(..) => 1,
            Event::SetPointFilter(_) => 2,
            Event::SetState { .. } => 3,
            Event::SetOverlayActive(_) => 4,
            Event::SetTexture(_) => 5,
            Event::AllocTexture { .. } => 6,
            Event::UpdateTexture { .. } => 7,
            Event::ResetTextures => 8,
            Event::FreeTexture(_) => 9,
            Event::ClearLiveState706 => 10,
            Event::SetClearColor(_) => 11,
            Event::SetClearGamma(_) => 12,
            Event::ClearWindow => 13,
            Event::BeginFrame => 14,
            Event::EndFrame => 15,
            Event::BeginOverlayHud(_) => 16,
            Event::SwitchOverlayLayer(_) => 17,
            Event::CompositeOverlay(_) => 18,
            Event::DrawMesh { .. } => 19,
            Event::DrawLineVertices { .. } => 20,
            Event::SetHudFitArea(_) => 21,
            Event::SetGamma(_) => 22,
            Event::SetPerspectiveCorrection(_) => 23,
        }
    }
}

pub fn state_kind(v: StateValue) -> u8 {
    match v {
        StateValue::U32(_) => 0,
        StateValue::F32(_) => 1,
        StateValue::Ptr(_) => 2,
    }
}

pub fn state_from_kind(kind: u8, bits: u32) -> StateValue {
    match kind {
        1 => StateValue::F32(f32::from_bits(bits)),
        2 => StateValue::Ptr(bits as usize as *mut core::ffi::c_void),
        _ => StateValue::U32(bits),
    }
}

struct Recorder {
    path: PathBuf,
    baseline: Option<DriverBaseline>,
    events: Vec<Event>,
    width: u32,
    height: u32,
    frame_index: u64,
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);
static ENABLED: AtomicBool = AtomicBool::new(false);
static INIT: OnceLock<()> = OnceLock::new();
/// Keep the last encoded snapshot in the process heap after writing the
/// convenience `.mfs` file.  A subsequent full process memory dump can then
/// contain the same `NFS4MEMJ` block and the replayer can read only that dump.
static LAST_SNAPSHOT: Mutex<Option<Vec<u8>>> = Mutex::new(None);

/// Initialise the recorder from `NFS4_MEMORY_SNAPSHOT`.  Must be called once
/// after the game process creates its driver.  Later calls are no-ops.
pub fn init_from_env() {
    INIT.get_or_init(|| {
        let Ok(path) = std::env::var("NFS4_MEMORY_SNAPSHOT") else {
            return;
        };
        if path.is_empty() {
            return;
        }
        if let Ok(mut slot) = RECORDER.lock() {
            *slot = Some(Recorder {
                path: PathBuf::from(path),
                baseline: None,
                events: Vec::new(),
                width: 0,
                height: 0,
                frame_index: 0,
            });
            ENABLED.store(true, Ordering::Release);
        }
    });
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}

pub fn record(event: Event) {
    if !enabled() {
        return;
    }
    if let Ok(mut slot) = RECORDER.lock() {
        if let Some(r) = slot.as_mut() {
            r.events.push(event);
        }
    }
}

pub fn set_baseline(baseline: DriverBaseline, width: u32, height: u32, frame_index: u64) {
    if !enabled() {
        return;
    }
    if let Ok(mut slot) = RECORDER.lock() {
        if let Some(r) = slot.as_mut() {
            r.baseline = Some(baseline);
            r.events.clear();
            r.width = width;
            r.height = height;
            r.frame_index = frame_index;
        }
    }
}

pub fn trigger_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".trigger");
    PathBuf::from(s)
}

pub fn live_png_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".live.png");
    PathBuf::from(s)
}

/// Path where the driver should write the live frame corresponding to the
/// pending trigger.  `None` when no trigger is pending.
pub fn pending_live_png_path() -> Option<PathBuf> {
    if !enabled() {
        return None;
    }
    let slot = RECORDER.lock().ok()?;
    let r = slot.as_ref()?;
    if trigger_path(&r.path).exists() {
        Some(live_png_path(&r.path))
    } else {
        None
    }
}

/// True when the external trigger exists for the configured path.
pub fn trigger_pending() -> bool {
    if !enabled() {
        return false;
    }
    if let Ok(slot) = RECORDER.lock() {
        return slot
            .as_ref()
            .map(|r| trigger_path(&r.path).exists())
            .unwrap_or(false);
    }
    false
}

/// If the trigger exists, save the current interval (baseline + events incl.
/// the already-recorded EndFrame), remove the trigger, and install
/// `next_baseline` for the following frame.  Returns the snapshot path.
pub fn finish_frame(
    next_baseline: DriverBaseline,
    width: u32,
    height: u32,
    frame_index: u64,
) -> Option<PathBuf> {
    if !enabled() {
        return None;
    }
    let mut slot = RECORDER.lock().ok()?;
    let r = slot.as_mut()?;
    let trigger = trigger_path(&r.path);
    let fired = trigger.exists();
    let mut saved = None;
    if fired {
        if let Some(baseline) = r.baseline.as_ref() {
            match save_snapshot(
                &r.path,
                baseline,
                &r.events,
                r.width,
                r.height,
                r.frame_index,
            ) {
                Ok(()) => {
                    let _ = std::fs::write(
                        {
                            let mut s = r.path.as_os_str().to_os_string();
                            s.push(".done");
                            PathBuf::from(s)
                        },
                        format!("events={} frame={}\n", r.events.len(), r.frame_index),
                    );
                    saved = Some(r.path.clone());
                }
                Err(e) => {
                    let _ = std::fs::write(
                        {
                            let mut s = r.path.as_os_str().to_os_string();
                            s.push(".error");
                            PathBuf::from(s)
                        },
                        format!("{e:#}\n"),
                    );
                }
            }
        }
        let _ = std::fs::remove_file(trigger);
    }
    r.baseline = Some(next_baseline);
    r.events.clear();
    r.width = width;
    r.height = height;
    r.frame_index = frame_index;
    saved
}

// ---------------------------------------------------------------------------
// binary encoding
// ---------------------------------------------------------------------------

struct Writer {
    b: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Self { b: Vec::new() }
    }
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.u32(v.len() as u32);
        self.b.extend_from_slice(v);
    }
    fn rect(&mut self, r: RectI) {
        self.i32(r.x);
        self.i32(r.y);
        self.u32(r.w);
        self.u32(r.h);
    }
    fn opt_rect(&mut self, r: Option<RectI>) {
        match r {
            Some(r) => {
                self.u8(1);
                self.rect(r);
            }
            None => self.u8(0),
        }
    }
    fn rvx(&mut self, v: &Rvx) {
        for x in [
            v.x,
            v.y,
            v.z,
            v.rhw,
            f32::from_bits(v.color),
            f32::from_bits(v.specular),
            v.u,
            v.v,
        ] {
            self.f32(x);
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, p: 0 }
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.p.checked_add(n)?;
        if end > self.b.len() {
            return None;
        }
        let s = &self.b[self.p..end];
        self.p = end;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let n = self.u32()? as usize;
        Some(self.take(n)?.to_vec())
    }
    fn rect(&mut self) -> Option<RectI> {
        Some(RectI {
            x: self.i32()?,
            y: self.i32()?,
            w: self.u32()?,
            h: self.u32()?,
        })
    }
    fn opt_rect(&mut self) -> Option<Option<RectI>> {
        match self.u8()? {
            0 => Some(None),
            1 => Some(Some(self.rect()?)),
            _ => None,
        }
    }
    fn rvx(&mut self) -> Option<Rvx> {
        let x = self.f32()?;
        let y = self.f32()?;
        let z = self.f32()?;
        let rhw = self.f32()?;
        let color = self.f32()?.to_bits();
        let specular = self.f32()?.to_bits();
        let u = self.f32()?;
        let v = self.f32()?;
        Some(Rvx {
            x,
            y,
            z,
            rhw,
            color,
            specular,
            u,
            v,
        })
    }
}

fn w_view(w: &mut Writer, v: &ViewStateKey) {
    w.u8(v.depth as u8);
    w.u8(v.zwrite as u8);
    w.u8(v.cull);
    w.u8(v.blend);
    w.u8(v.zfunc);
}
fn r_view(r: &mut Reader) -> Option<ViewStateKey> {
    Some(ViewStateKey {
        depth: r.u8()? != 0,
        zwrite: r.u8()? != 0,
        cull: r.u8()?,
        blend: r.u8()?,
        zfunc: r.u8()?,
    })
}
fn w_state(w: &mut Writer, s: &ThrashState) {
    w.u8(s.depth_test as u8);
    w.u8(s.depth_write as u8);
    w.u8(s.alpha_blend as u8);
    w.u8(s.cull);
    w.u8(s.fog as u8);
    w.u8(s.texture_filter_linear as u8);
    w.u8(s.alpha_test as u8);
    w.u8(s.blend_mode);
    w.u8(s.zfunc);
}
fn r_state(r: &mut Reader) -> Option<ThrashState> {
    Some(ThrashState {
        depth_test: r.u8()? != 0,
        depth_write: r.u8()? != 0,
        alpha_blend: r.u8()? != 0,
        cull: r.u8()?,
        fog: r.u8()? != 0,
        texture_filter_linear: r.u8()? != 0,
        alpha_test: r.u8()? != 0,
        blend_mode: r.u8()?,
        zfunc: r.u8()?,
    })
}

fn encode_baseline(b: &DriverBaseline) -> Vec<u8> {
    let mut w = Writer::new();
    w.i32(b.msaa_config);
    w.i32(b.anisotropy_config);
    w.u32(b.states.len() as u32);
    for (k, kind, bits) in &b.states {
        w.u32(*k);
        w.u8(*kind);
        w.u32(*bits);
    }
    w_state(&mut w, &b.state);
    w.u32(b.clear_color);
    w.f32(b.clear_gamma);
    w.u32(b.alpha_func);
    w.f32(b.alpha_ref);
    w.f32(b.depth_bias);
    w.u32(b.fog_mode);
    w.u8(b.fog_enabled as u8);
    w.u32(b.fog_type);
    w.f32(b.fog_density);
    w.f32(b.fog_near);
    w.f32(b.fog_far);
    w.f32(b.fog_depth_near);
    w.f32(b.fog_depth_far);
    w.f32(b.fog_color[0]);
    w.f32(b.fog_color[1]);
    w.f32(b.fog_color[2]);
    w.u32(b.blend_preset_raw);
    w.u8(b.state706_live as u8);
    w.u8(b.overlay_active as u8);
    match b.current_texture {
        Some(t) => {
            w.u8(1);
            w.u32(t);
        }
        None => w.u8(0),
    }
    w.u32(b.textures.len() as u32);
    for t in &b.textures {
        match t {
            Some(t) => {
                w.u8(1);
                w.u32(t.width);
                w.u32(t.height);
                w.bytes(&t.rgba);
            }
            None => w.u8(0),
        }
    }
    let v = &b.visual;
    w_view(&mut w, &v.view_key);
    w.f32(v.depth_bias);
    w.f32(v.gamma);
    w.u32(v.alpha_func);
    w.f32(v.alpha_reference);
    w.u32(v.fog_mode);
    w.f32(v.fog_density);
    w.f32(v.fog_near);
    w.f32(v.fog_far);
    w.f32(v.fog_depth_near);
    w.f32(v.fog_depth_far);
    w.f32(v.fog_color[0]);
    w.f32(v.fog_color[1]);
    w.f32(v.fog_color[2]);
    w.u32(v.flags);
    w.u8(v.use_point as u8);
    w.u8(v.use_repeat as u8);
    w.rect(v.logical);
    w.opt_rect(v.hud_fit);
    w.opt_rect(v.scissor);
    for c in v.clear_color {
        w.f32(c);
    }
    w.u8(v.freeze_auto as u8);
    w.b
}

fn decode_baseline(bytes: &[u8]) -> Option<DriverBaseline> {
    let mut r = Reader::new(bytes);
    let msaa_config = r.i32()?;
    let anisotropy_config = r.i32()?;
    let nstates = r.u32()? as usize;
    let mut states = Vec::with_capacity(nstates.min(65536));
    for _ in 0..nstates {
        states.push((r.u32()?, r.u8()?, r.u32()?));
    }
    let state = r_state(&mut r)?;
    let clear_color = r.u32()?;
    let clear_gamma = r.f32()?;
    let alpha_func = r.u32()?;
    let alpha_ref = r.f32()?;
    let depth_bias = r.f32()?;
    let fog_mode = r.u32()?;
    let fog_enabled = r.u8()? != 0;
    let fog_type = r.u32()?;
    let fog_density = r.f32()?;
    let fog_near = r.f32()?;
    let fog_far = r.f32()?;
    let fog_depth_near = r.f32()?;
    let fog_depth_far = r.f32()?;
    let fog_color = [r.f32()?, r.f32()?, r.f32()?];
    let blend_preset_raw = r.u32()?;
    let state706_live = r.u8()? != 0;
    let overlay_active = r.u8()? != 0;
    let current_texture = match r.u8()? {
        0 => None,
        1 => Some(r.u32()?),
        _ => return None,
    };
    let ntex = r.u32()? as usize;
    if ntex > 65536 {
        return None;
    }
    let mut textures = Vec::with_capacity(ntex);
    for _ in 0..ntex {
        match r.u8()? {
            0 => textures.push(None),
            1 => {
                let width = r.u32()?;
                let height = r.u32()?;
                let bytes = r.bytes()?;
                textures.push(Some(TextureShadow {
                    width,
                    height,
                    rgba: Arc::new(bytes),
                }));
            }
            _ => return None,
        }
    }
    let view_key = r_view(&mut r)?;
    let depth_bias_v = r.f32()?;
    let gamma = r.f32()?;
    let alpha_func_v = r.u32()?;
    let alpha_reference = r.f32()?;
    let fog_mode_v = r.u32()?;
    let fog_density_v = r.f32()?;
    let fog_near_v = r.f32()?;
    let fog_far_v = r.f32()?;
    let fog_depth_near_v = r.f32()?;
    let fog_depth_far_v = r.f32()?;
    let fog_color_v = [r.f32()?, r.f32()?, r.f32()?];
    let flags = r.u32()?;
    let use_point = r.u8()? != 0;
    let use_repeat = r.u8()? != 0;
    let logical = r.rect()?;
    let hud_fit = r.opt_rect()?;
    let scissor = r.opt_rect()?;
    let clear_color_v = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
    let freeze_auto = r.u8()? != 0;
    if r.p != bytes.len() {
        return None;
    }
    Some(DriverBaseline {
        msaa_config,
        anisotropy_config,
        states,
        state,
        clear_color,
        clear_gamma,
        alpha_func,
        alpha_ref,
        depth_bias,
        fog_mode,
        fog_enabled,
        fog_type,
        fog_density,
        fog_near,
        fog_far,
        fog_depth_near,
        fog_depth_far,
        fog_color,
        blend_preset_raw,
        state706_live,
        overlay_active,
        current_texture,
        textures,
        visual: VisualBaseline {
            view_key,
            depth_bias: depth_bias_v,
            gamma,
            alpha_func: alpha_func_v,
            alpha_reference,
            fog_mode: fog_mode_v,
            fog_density: fog_density_v,
            fog_near: fog_near_v,
            fog_far: fog_far_v,
            fog_depth_near: fog_depth_near_v,
            fog_depth_far: fog_depth_far_v,
            fog_color: fog_color_v,
            flags,
            use_point,
            use_repeat,
            logical,
            hud_fit,
            scissor,
            clear_color: clear_color_v,
            freeze_auto,
        },
    })
}

fn encode_event(w: &mut Writer, e: &Event) {
    w.u16(e.opcode());
    match e {
        Event::SetLogicalRect(x, y, ww, hh) => {
            w.i32(*x);
            w.i32(*y);
            w.u32(*ww);
            w.u32(*hh);
        }
        Event::ClearDepthRect(x, y, ww, hh) => {
            w.u32(*x);
            w.u32(*y);
            w.u32(*ww);
            w.u32(*hh);
        }
        Event::SetPointFilter(b) => w.u8(*b as u8),
        Event::SetState { key, kind, bits } => {
            w.u32(*key);
            w.u8(*kind);
            w.u32(*bits);
        }
        Event::SetOverlayActive(b) => w.u8(*b as u8),
        Event::SetTexture(t) => match t {
            Some(t) => {
                w.u8(1);
                w.u32(*t);
            }
            None => w.u8(0),
        },
        Event::AllocTexture {
            slot,
            width,
            height,
        } => {
            w.u32(*slot);
            w.u32(*width);
            w.u32(*height);
        }
        Event::UpdateTexture {
            slot,
            width,
            height,
            bytes,
        } => {
            w.u32(*slot);
            w.u32(*width);
            w.u32(*height);
            w.bytes(bytes);
        }
        Event::ResetTextures | Event::ClearWindow | Event::BeginFrame | Event::EndFrame => {}
        Event::FreeTexture(t) => w.u32(*t),
        Event::ClearLiveState706 => {}
        Event::SetClearColor(c) => w.u32(*c),
        Event::SetClearGamma(g) => w.f32(*g),
        Event::BeginOverlayHud(l) | Event::SwitchOverlayLayer(l) => w.u8(*l),
        Event::CompositeOverlay(b) => w.u8(*b as u8),
        Event::DrawMesh {
            vertices,
            indices,
            tint,
        } => {
            w.u32(vertices.len() as u32);
            for v in vertices {
                w.rvx(v);
            }
            w.u32(indices.len() as u32);
            for i in indices {
                w.u32(*i);
            }
            for t in tint {
                w.f32(*t);
            }
        }
        Event::DrawLineVertices { a, b, width, tint } => {
            w.rvx(a);
            w.rvx(b);
            w.f32(*width);
            for t in tint {
                w.f32(*t);
            }
        }
        Event::SetHudFitArea(r) => w.opt_rect(*r),
        Event::SetGamma(g) => w.f32(*g),
        Event::SetPerspectiveCorrection(b) => w.u8(*b as u8),
    }
}

fn decode_event(r: &mut Reader) -> Option<Event> {
    let op = r.u16()?;
    Some(match op {
        0 => Event::SetLogicalRect(r.i32()?, r.i32()?, r.u32()?, r.u32()?),
        1 => Event::ClearDepthRect(r.u32()?, r.u32()?, r.u32()?, r.u32()?),
        2 => Event::SetPointFilter(r.u8()? != 0),
        3 => Event::SetState {
            key: r.u32()?,
            kind: r.u8()?,
            bits: r.u32()?,
        },
        4 => Event::SetOverlayActive(r.u8()? != 0),
        5 => match r.u8()? {
            0 => Event::SetTexture(None),
            1 => Event::SetTexture(Some(r.u32()?)),
            _ => return None,
        },
        6 => Event::AllocTexture {
            slot: r.u32()?,
            width: r.u32()?,
            height: r.u32()?,
        },
        7 => Event::UpdateTexture {
            slot: r.u32()?,
            width: r.u32()?,
            height: r.u32()?,
            bytes: r.bytes()?,
        },
        8 => Event::ResetTextures,
        9 => Event::FreeTexture(r.u32()?),
        10 => Event::ClearLiveState706,
        11 => Event::SetClearColor(r.u32()?),
        12 => Event::SetClearGamma(r.f32()?),
        13 => Event::ClearWindow,
        14 => Event::BeginFrame,
        15 => Event::EndFrame,
        16 => Event::BeginOverlayHud(r.u8()?),
        17 => Event::SwitchOverlayLayer(r.u8()?),
        18 => Event::CompositeOverlay(r.u8()? != 0),
        19 => {
            let nv = r.u32()? as usize;
            if nv > 2_000_000 {
                return None;
            }
            let mut vertices = Vec::with_capacity(nv);
            for _ in 0..nv {
                vertices.push(r.rvx()?);
            }
            let ni = r.u32()? as usize;
            if ni > 6_000_000 {
                return None;
            }
            let mut indices = Vec::with_capacity(ni);
            for _ in 0..ni {
                indices.push(r.u32()?);
            }
            let tint = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
            Event::DrawMesh {
                vertices,
                indices,
                tint,
            }
        }
        20 => Event::DrawLineVertices {
            a: r.rvx()?,
            b: r.rvx()?,
            width: r.f32()?,
            tint: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
        },
        21 => Event::SetHudFitArea(r.opt_rect()?),
        22 => Event::SetGamma(r.f32()?),
        23 => Event::SetPerspectiveCorrection(r.u8()? != 0),
        _ => return None,
    })
}

fn save_snapshot(
    path: &Path,
    baseline: &DriverBaseline,
    events: &[Event],
    width: u32,
    height: u32,
    frame_index: u64,
) -> anyhow::Result<()> {
    let base = encode_baseline(baseline);
    let mut w = Writer::new();
    w.b.extend_from_slice(MAGIC);
    w.u32(FORMAT_VERSION);
    w.u32(width);
    w.u32(height);
    w.u32(0);
    w.b.extend_from_slice(&frame_index.to_le_bytes());
    w.bytes(&base);
    w.u32(events.len() as u32);
    for e in events {
        encode_event(&mut w, e);
    }
    if let Ok(mut last) = LAST_SNAPSHOT.lock() {
        *last = Some(w.b.clone());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, w.b)?;
    Ok(())
}

pub struct Snapshot {
    pub width: u32,
    pub height: u32,
    pub frame_index: u64,
    pub baseline: DriverBaseline,
    pub events: Vec<Event>,
}

pub fn load_snapshot(path: &Path) -> anyhow::Result<Snapshot> {
    let bytes = std::fs::read(path)?;
    let (snapshot, used) = parse_snapshot_prefix(&bytes)
        .ok_or_else(|| anyhow::anyhow!("not a complete NFS4MEMJ memory snapshot"))?;
    if used != bytes.len() {
        anyhow::bail!("trailing bytes after memory snapshot");
    }
    Ok(snapshot)
}

fn parse_snapshot_prefix(bytes: &[u8]) -> Option<(Snapshot, usize)> {
    let mut r = Reader::new(&bytes);
    if r.take(8) != Some(MAGIC.as_slice()) {
        return None;
    }
    let version = r.u32()?;
    if version != FORMAT_VERSION {
        return None;
    }
    let width = r.u32()?;
    let height = r.u32()?;
    let _reserved = r.u32()?;
    let frame_index = u64::from_le_bytes(r.take(8)?.try_into().ok()?);
    let base_bytes = r.bytes()?;
    let baseline = decode_baseline(&base_bytes)?;
    let count = r.u32()? as usize;
    if count > 4_000_000 {
        return None;
    }
    let mut events = Vec::with_capacity(count);
    for _ in 0..count {
        events.push(decode_event(&mut r)?);
    }
    let used = r.p;
    Some((
        Snapshot {
            width,
            height,
            frame_index,
            baseline,
            events,
        },
        used,
    ))
}

/// Find an embedded `NFS4MEMJ` block in a raw full-process memory dump.
/// Returns the byte offset and the snapshot.  When a process has held more
/// than one journal over its lifetime, the last valid block in the dump is
/// used (it is the most recent allocation in our recorder).
pub fn find_snapshot_in_dump(blob: &[u8]) -> Option<(usize, Snapshot)> {
    let mut found = None;
    let mut start = 0usize;
    while let Some(rel) = blob[start..]
        .iter()
        .position(|b| *b == MAGIC[0])
        .map(|p| p + start)
    {
        let pos = rel;
        if blob[pos..].starts_with(MAGIC) {
            if let Some((snap, _used)) = parse_snapshot_prefix(&blob[pos..]) {
                found = Some((pos, snap));
            }
        }
        start = pos + 1;
        if start >= blob.len() {
            break;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_baseline() -> DriverBaseline {
        DriverBaseline {
            msaa_config: 3,
            anisotropy_config: 4,
            states: vec![(4, 0, 1), (0x15, 0, 4)],
            state: ThrashState::default(),
            clear_color: 0x00112233,
            clear_gamma: 0.98,
            alpha_func: 5,
            alpha_ref: 0.25,
            depth_bias: 0.0001,
            fog_mode: 2,
            fog_enabled: true,
            fog_type: 4,
            fog_density: 0.012,
            fog_near: 0.0,
            fog_far: 1.0,
            fog_depth_near: 0.0,
            fog_depth_far: 1.0,
            fog_color: [0.5, 0.6, 0.7],
            blend_preset_raw: 2,
            state706_live: false,
            overlay_active: false,
            current_texture: Some(0),
            textures: vec![Some(TextureShadow {
                width: 2,
                height: 2,
                rgba: Arc::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            })],
            visual: VisualBaseline {
                view_key: ViewStateKey {
                    depth: true,
                    zwrite: true,
                    cull: 0,
                    blend: 1,
                    zfunc: 3,
                },
                depth_bias: 0.0001,
                gamma: 0.98,
                alpha_func: 5,
                alpha_reference: 0.25,
                fog_mode: 2,
                fog_density: 0.012,
                fog_near: 0.0,
                fog_far: 1.0,
                fog_depth_near: 0.0,
                fog_depth_far: 1.0,
                fog_color: [0.5, 0.6, 0.7],
                flags: 6,
                use_point: false,
                use_repeat: true,
                logical: RectI {
                    x: 480,
                    y: 0,
                    w: 2880,
                    h: 2160,
                },
                hud_fit: None,
                scissor: Some(RectI {
                    x: 0,
                    y: 0,
                    w: 3840,
                    h: 2160,
                }),
                clear_color: [0.1, 0.2, 0.3, 1.0],
                freeze_auto: false,
            },
        }
    }

    #[test]
    fn baseline_roundtrips() {
        let b = tiny_baseline();
        let d = decode_baseline(&encode_baseline(&b)).expect("decode baseline");
        assert_eq!(d.msaa_config, b.msaa_config);
        assert_eq!(d.states, b.states);
        assert_eq!(d.current_texture, Some(0));
        assert_eq!(d.textures.len(), 1);
        assert_eq!(
            *d.textures[0].as_ref().unwrap().rgba,
            *b.textures[0].as_ref().unwrap().rgba
        );
        assert_eq!(d.visual.logical, b.visual.logical);
        assert_eq!(d.visual.flags, b.visual.flags);
    }

    #[test]
    fn event_roundtrips() {
        let events = vec![
            Event::BeginFrame,
            Event::SetState {
                key: 0x15,
                kind: 0,
                bits: 4,
            },
            Event::SetClearColor(0x00112233),
            Event::DrawMesh {
                vertices: vec![Rvx::new(1.0, 2.0, 3.0, 1.0, 0xffffffff, 4.0, 5.0)],
                indices: vec![0],
                tint: [1.0; 4],
            },
            Event::EndFrame,
        ];
        let mut w = Writer::new();
        for e in &events {
            encode_event(&mut w, e);
        }
        let mut r = Reader::new(&w.b);
        for expected in &events {
            let got = decode_event(&mut r).expect("decode event");
            assert_eq!(got.opcode(), expected.opcode());
        }
        assert!(decode_event(&mut r).is_none());
    }

    #[test]
    fn raw_dump_scan_finds_embedded_snapshot() {
        let path = std::env::temp_dir().join(format!(
            "nfs4-memjournal-rawdump-test-{}.mfs",
            std::process::id()
        ));
        let baseline = tiny_baseline();
        let events = vec![
            Event::BeginFrame,
            Event::SetClearColor(0x00112233),
            Event::EndFrame,
        ];
        save_snapshot(&path, &baseline, &events, 3840, 2160, 42).expect("save test snapshot");
        let block = std::fs::read(&path).expect("read test snapshot");
        let _ = std::fs::remove_file(&path);

        let mut dump = vec![0xAAu8; 123];
        dump.extend_from_slice(&block);
        dump.extend_from_slice(&[0x55u8; 77]);
        let (offset, found) = find_snapshot_in_dump(&dump).expect("embedded journal");
        assert_eq!(offset, 123);
        assert_eq!(found.frame_index, 42);
        assert_eq!(found.width, 3840);
        assert_eq!(found.events.len(), 3);
    }
}
