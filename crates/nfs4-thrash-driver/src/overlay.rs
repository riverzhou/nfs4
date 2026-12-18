//! Pure geometry/state port of the retail `vulkana.dll` race overlay/HUD
//! helpers (docs/DRIVER_AUDIT.md F39/F91).
//!
//! This module intentionally has no game/GPU dependencies: every function takes
//! plain Rust values and mirrors the retail formulas, gate conditions and
//! state-cache fields.  Function/struct comments name the retail address.
//!
//! Retail status globals referenced below:
//! - `byte_11095ACD` = WidescreenScaling (`OverlayGate::widescreen`)
//! - `byte_11095B16` = alpha blend (`OverlayGate::alpha_blend`)
//! - `dword_110967A0` = blend preset (`OverlayGate::blend_preset`)
//! - `byte_11095ACC` = alpha test (`OverlayGate::alpha_test`)
//! - `byte_11095B27` = state 706 (`OverlayGate::state706`)
//! - `byte_11095ACE` = state 21 (`OverlayGate::state21`)
//! - `byte_11095B7E` = Z enable (`OverlayGate::depth_test`)
//! - `byte_11095B34` = frontend movie canvas native scale (`OverlayGate::movie_canvas`)
//! - `byte_11095A9D` / `dword_11096784/70` = native cursor valid/position
//! - `dword_1008C110/1008BB54` = map/UI pan offsets (`OverlayGate::map_offset_x/y`)
//! - `byte_110CF76E` / `byte_110D7DAE` = split overlay active / current layer
//! - `qword_11096778` = frame counter (`OverlayState::frame`)

/// Retail caller return addresses used by the widescreen HUD helper tables.
pub const CALLER_DRAWQUAD_HUD: u32 = 0x4D15_5F; // 5051743
pub const CALLER_DRAWQUADMESH_TEXT: u32 = 0x55B8_11; // 5617681
pub const A7_MAP_TEXT_MARKER: u32 = 0x4DDF_74; // 5103476
pub const CALLER_LINE_STRIP_1: u32 = 0x4DE8_DF; // 5105887
pub const CALLER_LINE_MESH_TACH: u32 = 0x4EC6_D7; // 5162711
pub const CALLER_DRAWLINE_YELLOW_1: u32 = 0x4545_D8; // 4539864
pub const CALLER_DRAWLINE_YELLOW_2: u32 = 0x4549_AB; // 4540843
pub const CALLER_TRIFAN_TRIG: u32 = 0x457E_D7; // 4554455

/// Exact return-address set checked by retail `sub_1003A500` (0x1003A500).
pub const WIDESCREEN_SPECIAL_CALLERS: [u32; 10] = [
    0x4550_23, // 4542499
    0x4552_D7, // 4543191
    0x4555_C5, // 4543941
    0x4556_7E, // 4544126
    0x4556_BC, // 4544188
    0x4557_1A, // 4544282
    0x4557_DB, // 4544475
    0x4558_39, // 4544569
    0x455B_E6, // 4545510
    0x457E_D7, // 4554455
];

/// 32-byte THRASH RVX vertex layout (x, y, z, rhw, color, specular, u, v).
///
/// Only the geometry fields are modified by the retail overlay helpers; colour,
/// specular and z/rhw are carried through unchanged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeomVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub color: u32,
    pub specular: u32,
    pub u: f32,
    pub v: f32,
}

impl GeomVertex {
    pub const fn new(x: f32, y: f32, z: f32, rhw: f32, u: f32, v: f32) -> Self {
        Self {
            x,
            y,
            z,
            rhw,
            color: 0,
            specular: 0,
            u,
            v,
        }
    }

    pub const fn with_color(mut self, color: u32, specular: u32) -> Self {
        self.color = color;
        self.specular = specular;
        self
    }

    /// Retail `sub_10064400 > 0` is true only for NaN/Infinity (the helper
    /// returns 1 for Inf and 2 for NaN; finite/subnormal values are <= 0).
    pub(crate) fn has_invalid_xy(&self) -> bool {
        !self.x.is_finite() || !self.y.is_finite()
    }
}

fn invalid_float(v: f32) -> bool {
    !v.is_finite()
}

/// Retail `0x10028B40` widescreen information structure.
///
/// Offsets from `byte_10094590`:
/// `+24` logicalW f64, `+32` logicalH f64, `+40/+48` 8% margins,
/// `+56` scale_h = logicalH/480, `+64` hud_scale (default 1.0),
/// `+72` low flag (HUD/Hor+ valid), `+73` high flag (surface > 4:3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidescreenInfo {
    pub valid: bool,
    pub logical_w: u32,
    pub logical_h: u32,
    pub surface_w: u32,
    pub surface_h: u32,
    pub b26: bool,
    pub b24: bool,
    pub b34: bool,
    pub logical_w_f: f64,
    pub logical_h_f: f64,
    pub margin_x: f64,
    pub margin_y: f64,
    pub scale_h: f64,
    pub hud_scale: f64,
    pub flag_hud: bool,
    pub flag_surface_wide: bool,
}

/// Retail `sub_10028B40` (0x10028B40).
///
/// `logical_w/h` are `dword_1008BB3C/38`; `surface_w/h` are
/// `dword_1008BB30/34`.  With `b26 == false` (the default retail build) the
/// HUD scale remains `1.0` and both `+72/+73` flags remain false.
pub fn widescreen_info(
    logical_w: u32,
    logical_h: u32,
    surface_w: u32,
    surface_h: u32,
    b26: bool,
    b24: bool,
    b34: bool,
) -> WidescreenInfo {
    let v2 = if logical_w != 0 {
        logical_w as f64
    } else {
        640.0
    };
    let v3 = if logical_h != 0 {
        logical_h as f64
    } else {
        480.0
    };
    let mut info = WidescreenInfo {
        valid: true,
        logical_w,
        logical_h,
        surface_w,
        surface_h,
        b26,
        b24,
        b34,
        logical_w_f: v2,
        logical_h_f: v3,
        margin_x: v2 * 0.08,
        margin_y: v3 * 0.08,
        scale_h: v3 / 480.0,
        hud_scale: 1.0,
        flag_hud: false,
        flag_surface_wide: false,
    };
    if b26 && !b24 {
        let wide_logical =
            logical_w != 0 && logical_h != 0 && 3 * (logical_w as u64) > 4 * (logical_h as u64);
        let valid_surface = surface_w != 0 && surface_h != 0;
        if wide_logical || valid_surface {
            info.flag_hud = true;
            if 3 * (surface_w as u64) > 4 * (surface_h as u64) {
                info.flag_surface_wide = true;
                info.hud_scale = (surface_h as f64) * 4.0 / ((surface_w as f64) * 3.0);
            }
        }
    }
    info
}

/// Retail `byte_110D8158` / `byte_110D8190` box cache layout:
/// valid @ +0, frame qword @ +8, min/max x/y floats @ +16/+20/+24/+28.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxCache {
    pub valid: bool,
    pub frame: u64,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

/// Retail `byte_110D81B0` / `qword_110D81B8` / `xmmword_110D81C0` line-mesh
/// bounding box cache used by `sub_100385C0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineBboxCache {
    pub valid: bool,
    pub frame: u64,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

/// Retail panel-text cache: `xmmword_110D81E8` / `xmmword_110D81F8` /
/// `qword_110D8208` (0x10039D20).
///
/// Field mapping:
/// - `valid` = byte at `0x110D81E8`
/// - `marker` = byte at `0x110D81E9` (previous overlay flag)
/// - `frame` = qword at `0x110D81F0`
/// - `texture` = dword at `0x110D81F8` (`dword_1008BD0C`)
/// - `x_field` = float at `0x110D81FC`
/// - `y_field` = float at `0x110D8200`
/// - `min_x` = float at `0x110D8204`
/// - `max_x` = float at `0x110D8208`
/// - `center_y` = float at `0x110D820C`
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabelCache {
    pub valid: bool,
    pub marker: bool,
    pub frame: u64,
    pub texture: u32,
    pub x_field: f32,
    pub y_field: f32,
    pub min_x: f32,
    pub max_x: f32,
    pub center_y: f32,
}

/// Combined retail state used by the overlay geometry helpers.
#[derive(Clone, Debug, Default)]
pub struct OverlayState {
    /// `qword_11096778`
    pub frame: u64,
    /// `byte_110D8158`
    pub box_8158: BoxCache,
    /// `byte_110D8190`
    pub box_8190: BoxCache,
    /// `byte_110D8218` / `qword_110D8220` / `xmmword_110D8228`
    pub panel_box_valid: bool,
    pub panel_box_frame: u64,
    /// `[left, right, top, bottom]`
    pub panel_box: [f32; 4],
    /// `xmmword_110D81E8..qword_110D8208`
    pub label_cache: LabelCache,
    /// `unk_110D7DF0` / `dword_110D7DD8` (max 32 entries, `[cx, cy, sx, sy]`)
    pub overlay_centers: Vec<[f32; 4]>,
    /// `byte_110D81B0` / `qword_110D81B8` / `xmmword_110D81C0`
    pub line_bbox: LineBboxCache,
}

/// State-dependent gate for `0x10039380` / `0x10039D20` etc.
#[derive(Clone, Copy, Debug, Default)]
pub struct OverlayGate {
    pub widescreen: bool,   // byte_11095ACD
    pub alpha_blend: bool,  // byte_11095B16
    pub blend_preset: u32,  // dword_110967A0
    pub alpha_test: bool,   // byte_11095ACC
    pub state706: bool,     // byte_11095B27
    pub state21: bool,      // byte_11095ACE
    pub depth_test: bool,   // byte_11095B7E
    pub movie_canvas: bool, // byte_11095B34
    pub logical_w: u32,     // dword_1008BB3C (raw; 0 means unset)
    pub logical_h: u32,     // dword_1008BB38
    pub texture_w: u32,     // sub_10027330 slot width
    pub texture_h: u32,
    pub texture_handle: u32, // dword_1008BD0C
    pub split_active: bool,  // byte_110CF76E
    pub current_layer: u8,   // byte_110D7DAE
    pub cursor_valid: bool,  // byte_11095A9D
    pub cursor_x: i32,       // dword_11096784
    pub cursor_y: i32,       // dword_11096770
    pub map_offset_x: i32,   // dword_1008C110
    pub map_offset_y: i32,   // dword_1008BB54
}

impl OverlayGate {
    /// Common gate of `0x10039380` and `0x10039D20`.
    fn overlay_state_gate(&self) -> bool {
        self.widescreen
            && self.alpha_blend
            && self.blend_preset == 0
            && !self.alpha_test
            && !self.state706
            && !self.state21
            && !self.depth_test
    }

    fn has_texture_slot(&self, w: u32, h: u32) -> bool {
        self.texture_w == w && self.texture_h == h
    }
}

/// Outputs written through the pointer arguments of `0x10039380` / `0x10039D20`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayOutput {
    pub scale: f64,
    /// `0x10039380`: box centre x; `0x10039D20`: label anchor x.
    pub center_x: f64,
    /// `0x10039380`: box centre y; `0x10039D20`: label anchor y.
    pub center_y: f64,
    pub overlay: bool,
}

/// Exact return-address list of `sub_1003A500` (0x1003A500).
pub fn is_widescreen_special(addr: u32) -> bool {
    match addr {
        4544282 | 4543941 | 4542499 | 4543191 | 4544126 | 4544188 | 4545510 | 4544475 | 4544569
        | 4554455 => true,
        _ => WIDESCREEN_SPECIAL_CALLERS.contains(&addr),
    }
}

/// Retail `sub_10038680` (0x10038680): tolerance rectangle overlap test.
///
/// `(a1,a2,a3,a4)` = current `(cx, cy, w, h)`;
/// `(a5,a6,a7,a8)` = stored rectangle `(cx, cy, w, h)`.
pub fn rect_overlap_38680(
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a5: f32,
    a6: f32,
    a7: f32,
    a8: f32,
) -> bool {
    if invalid_float(a1)
        || invalid_float(a2)
        || invalid_float(a3)
        || invalid_float(a4)
        || invalid_float(a5)
        || invalid_float(a6)
        || invalid_float(a7)
        || invalid_float(a8)
        || a3 <= 0.0
        || a4 <= 0.0
        || a7 <= 0.0
        || a8 <= 0.0
    {
        return false;
    }
    let v8 = (a2 - a6).abs() - (a4 + a8) * 0.5;
    if a8.max(8.0) >= ((a1 - a5).abs() - (a3 + a7) * 0.5).max(0.0)
        && (a8 * 0.75).max(6.0) >= v8.max(0.0)
    {
        true
    } else {
        false
    }
}

fn box_contains_with_radius(
    box_cache: &BoxCache,
    frame: u64,
    cx: f32,
    cy: f32,
    radius: f32,
) -> bool {
    box_cache.valid
        && box_cache.frame == frame
        && cx >= box_cache.min_x - radius
        && box_cache.max_x + radius >= cx
        && cy >= box_cache.min_y - radius
        && box_cache.max_y + radius >= cy
}

/// Retail `sub_10039380` (0x10039380): 32x32 textured HUD/map quad gate and
/// geometry classification for drawquad return address `0x4D155F`.
///
/// Returns `None` when the retail function would return 0 (no rewrite/draw
/// suppression). On `Some`, the caller applies `scale` around
/// `(center_x, center_y)` when `overlay == false` (and leaves the quad as-is
/// when `overlay == true`, applying `clip_3b160` instead).
pub fn overlay_39380(
    vertices: &[GeomVertex; 4],
    gate: &OverlayGate,
    ws: &WidescreenInfo,
    state: &mut OverlayState,
) -> Option<OverlayOutput> {
    if !gate.overlay_state_gate() || !gate.has_texture_slot(32, 32) {
        return None;
    }
    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    let mut z_min = f32::INFINITY;
    let mut z_max = f32::NEG_INFINITY;
    let mut u_min = f32::INFINITY;
    let mut u_max = f32::NEG_INFINITY;
    let mut v_min = f32::INFINITY;
    let mut v_max = f32::NEG_INFINITY;

    for v in vertices {
        if invalid_float(v.x) || invalid_float(v.y) || invalid_float(v.rhw) {
            return None;
        }
        x_min = x_min.min(v.x);
        x_max = x_max.max(v.x);
        y_min = y_min.min(v.y);
        y_max = y_max.max(v.y);
        z_min = z_min.min(v.z);
        z_max = z_max.max(v.z);
        u_min = u_min.min(v.u);
        u_max = u_max.max(v.u);
        v_min = v_min.min(v.v);
        v_max = v_max.max(v.v);
    }

    let geo_h = y_max - y_min;
    let geo_w = x_max - x_min;
    let u_span = u_max - u_min;
    let v_span = v_max - v_min;

    let scale_h = ws.scale_h;
    if scale_h <= 0.0 {
        return None;
    }
    let ratio = ws.logical_w_f / 640.0;
    if ratio <= 0.0 {
        return None;
    }
    let max_size = ((ratio * 32.0) as f32).max(128.0);

    if z_min < 0.99000001
        || z_max > 1.01
        || geo_w <= 0.0
        || geo_h <= 0.0
        || geo_w > max_size
        || geo_h > max_size
        || u_min < -0.0099999998
        || u_max > 1.01
        || v_min < -0.0099999998
        || v_max > 1.01
    {
        return None;
    }

    let (cx, cy, size_x, size_y, partial);
    if u_min > 0.029999999 || u_max < 0.97000003 || v_min > 0.029999999 || v_max < 0.97000003 {
        // Partial atlas sub-rectangle (retail v47 = 1).
        if u_span <= 0.02 || v_span <= 0.02 {
            return None;
        }
        size_y = (0.96875 / v_span) * geo_h;
        size_x = (0.96875 / u_span) * geo_w;
        cx = x_min + ((0.5 - u_min) / u_span) * geo_w;
        cy = y_min + ((0.5 - v_min) / v_span) * geo_h;
        if invalid_float(size_x) || invalid_float(size_y) || invalid_float(cx) || invalid_float(cy)
        {
            return None;
        }
        if size_x < 8.0
            || size_y < 8.0
            || size_x > max_size
            || size_y > max_size
            || size_x > size_y * 1.5
            || size_y > size_x * 1.5
        {
            return None;
        }
        partial = true;
    } else {
        // Full 0..1 UV quad.
        cx = (x_min + x_max) * 0.5;
        cy = (y_min + y_max) * 0.5;
        size_x = geo_w;
        size_y = geo_h;
        if geo_w > max_size || geo_h > max_size {
            return None;
        }
        if (geo_w - geo_h).abs() > 2.0 {
            return None;
        }
        partial = false;
    }

    let radius = size_x.max(size_y) * 0.5 + 2.0;

    let box8190_active = state.box_8190.valid && state.box_8190.frame == state.frame;
    let line_large = line_bbox_large(
        &state.line_bbox,
        state.frame,
        gate.logical_w,
        gate.logical_h,
    );

    let v47;
    let mut v38 = false;
    if box8190_active {
        v47 = true;
        if !invalid_float(cx) && !invalid_float(cy) && !invalid_float(radius) && radius >= 0.0 {
            v38 = box_contains_with_radius(&state.box_8190, state.frame, cx, cy, radius);
        }
    } else {
        v47 = false;
    }

    let v41 = !invalid_float(cx)
        && !invalid_float(cy)
        && !invalid_float(radius)
        && radius >= 0.0
        && state.box_8158.valid
        && state.box_8158.frame == state.frame
        && cx >= state.box_8158.min_x - radius
        && state.box_8158.max_x + radius >= cx
        && cy >= state.box_8158.min_y - radius
        && state.box_8158.max_y + radius >= cy;

    if line_large {
        if !v47 {
            v38 = !v41;
        }
        if !v38 {
            return None;
        }
        // Deduplicate/append centre list (32 entries max, 1px tolerance).
        let mut found = false;
        for entry in state.overlay_centers.iter() {
            if (entry[0] - cx).abs() <= 1.0 && (entry[1] - cy).abs() <= 1.0 {
                found = true;
                break;
            }
        }
        if !found && state.overlay_centers.len() < 0x20 {
            state.overlay_centers.push([cx, cy, size_x, size_y]);
        }
        return Some(OverlayOutput {
            scale: 1.0,
            center_x: cx as f64,
            center_y: cy as f64,
            overlay: true,
        });
    }

    if !v41 {
        return None;
    }
    state.panel_box_valid = true;
    state.panel_box_frame = state.frame;
    state.panel_box = [
        cx - size_x * 0.5,
        cx + size_x * 0.5,
        cy - size_y * 0.5,
        cy + size_y * 0.5,
    ];
    let _ = partial;
    Some(OverlayOutput {
        scale: scale_h / ratio,
        center_x: cx as f64,
        center_y: cy as f64,
        overlay: false,
    })
}

/// Retail `sub_10039D20` (0x10039D20): 256x256 map-text atlas quad gate and
/// cache/overlap classification for drawquadmesh `0x55B811` + marker `0x4DDF74`.
pub fn overlay_39d20(
    vertices: &[GeomVertex; 4],
    gate: &OverlayGate,
    ws: &WidescreenInfo,
    state: &mut OverlayState,
) -> Option<OverlayOutput> {
    if !gate.overlay_state_gate() || !gate.has_texture_slot(256, 256) {
        return None;
    }
    let box8158_valid = state.box_8158.valid && state.box_8158.frame == state.frame;
    let panel_valid = state.panel_box_valid && state.panel_box_frame == state.frame;
    let v44 = line_bbox_large(
        &state.line_bbox,
        state.frame,
        gate.logical_w,
        gate.logical_h,
    );
    if v44 && gate.split_active && gate.current_layer != 1 {
        // Retail clears the panel-text cache and returns 0 from this branch.
        state.label_cache = LabelCache::default();
        return None;
    }
    if !(box8158_valid || panel_valid || v44 || state.label_cache.valid) {
        return None;
    }

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    let mut rhw_min = f32::INFINITY;
    let mut rhw_max = f32::NEG_INFINITY;
    let mut u_min = f32::INFINITY;
    let mut u_max = f32::NEG_INFINITY;
    let mut v_min = f32::INFINITY;
    let mut v_max = f32::NEG_INFINITY;

    for v in vertices {
        if invalid_float(v.x)
            || invalid_float(v.y)
            || invalid_float(v.rhw)
            || invalid_float(v.u)
            || invalid_float(v.v)
        {
            return None;
        }
        x_min = x_min.min(v.x);
        x_max = x_max.max(v.x);
        y_min = y_min.min(v.y);
        y_max = y_max.max(v.y);
        rhw_min = rhw_min.min(v.rhw);
        rhw_max = rhw_max.max(v.rhw);
        u_min = u_min.min(v.u);
        u_max = u_max.max(v.u);
        v_min = v_min.min(v.v);
        v_max = v_max.max(v.v);
    }

    let width = x_max - x_min;
    let height = y_max - y_min;
    let center_y = (y_max + y_min) * 0.5;
    let center_x = (x_max + x_min) * 0.5;

    let scale_h = ws.scale_h;
    let v31 = scale_h.max(1.0) as f32;
    let old_marker = state.label_cache.marker;

    let cache_hit = state.label_cache.valid
        && state.label_cache.marker == v44
        && state.label_cache.texture == gate.texture_handle
        && state.label_cache.frame == state.frame
        && (v31 * 6.0) >= (center_y - state.label_cache.center_y).abs()
        && x_min >= state.label_cache.min_x - v31 * 4.0
        && (v31 * 10.0) + state.label_cache.max_x >= x_min;

    if !(rhw_min >= 0.99000001
        && rhw_max <= 1.01
        && width > 0.0
        && height > 0.0
        && width <= 24.0
        && height <= 24.0
        && (u_max - u_min) <= 0.2
        && (v_max - v_min) <= 0.2)
    {
        return None;
    }

    let mut v43 = false;
    let v48;
    if !box8158_valid
        || v44
        || center_x < state.box_8158.min_x
        || state.box_8158.max_x < center_x
        || center_y < state.box_8158.min_y
        || state.box_8158.max_y < center_y
    {
        v48 = false;
        if v44 {
            for entry in state.overlay_centers.iter() {
                if rect_overlap_38680(
                    center_x, center_y, width, height, entry[0], entry[1], entry[2], entry[3],
                ) {
                    v43 = true;
                    break;
                }
            }
        }
    } else {
        v48 = true;
    }

    let mut v35 = false;
    if panel_valid && !v44 {
        let px = (state.panel_box[1] + state.panel_box[0]) * 0.5;
        let py = (state.panel_box[3] + state.panel_box[2]) * 0.5;
        let pw = state.panel_box[1] - state.panel_box[0];
        let ph = state.panel_box[3] - state.panel_box[2];
        v35 = rect_overlap_38680(center_x, center_y, width, height, px, py, pw, ph);
    }

    let v37;
    if cache_hit || v48 {
        v37 = v43;
    } else {
        if !v35 && !v43 {
            return None;
        }
        v37 = v43;
    }

    let overlay = v44 && (v37 || (cache_hit && old_marker));
    if !(scale_h > 1.001 || overlay) {
        return None;
    }

    let scale = if scale_h <= 1.001 { 1.0 } else { scale_h };
    let anchor_x;
    if cache_hit {
        anchor_x = state.label_cache.x_field;
    } else {
        state.label_cache.marker = overlay;
        anchor_x = x_min;
        state.label_cache.frame = state.frame;
        state.label_cache.valid = true;
        state.label_cache.texture = gate.texture_handle;
        state.label_cache.x_field = x_min;
        state.label_cache.y_field = center_y;
    }
    state.label_cache.min_x = x_min;
    state.label_cache.max_x = x_max;
    state.label_cache.center_y = center_y;
    let anchor_y = state.label_cache.y_field;

    Some(OverlayOutput {
        scale,
        center_x: anchor_x as f64,
        center_y: anchor_y as f64,
        overlay,
    })
}

/// Retail `sub_1003B160` (0x1003B160): clip an axis-aligned textured quad to
/// the cached frame box and remap its UVs linearly.
///
/// Returns `false` when the clipped rectangle is empty (retail returns 0, which
/// makes `0x1003B640` skip the draw). All invalid/unchanged cases return `true`
/// without modifying `vertices`.
pub fn clip_3b160(vertices: &mut [GeomVertex; 4], box_cache: &BoxCache, frame: u64) -> bool {
    if !box_cache.valid || box_cache.frame != frame {
        return true;
    }

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    for v in vertices.iter() {
        if invalid_float(v.x) || invalid_float(v.y) || invalid_float(v.u) || invalid_float(v.v) {
            return true;
        }
        x_min = x_min.min(v.x);
        x_max = x_max.max(v.x);
        y_min = y_min.min(v.y);
        y_max = y_max.max(v.y);
    }
    let old_w = x_max - x_min;
    let old_h = y_max - y_min;
    if old_w <= 0.0 || old_h <= 0.0 {
        return true;
    }

    let old_center_x = (x_max + x_min) * 0.5;
    let old_center_y = (y_max + y_min) * 0.5;
    let mut seen = [false; 4];
    let mut sum_u_min = 0.0f32;
    let mut sum_u_max = 0.0f32;
    let mut sum_v_min = 0.0f32;
    let mut sum_v_max = 0.0f32;
    let mut cnt_u_min = 0;
    let mut cnt_u_max = 0;
    let mut cnt_v_min = 0;
    let mut cnt_v_max = 0;

    for v in vertices.iter() {
        let near_min_x = (v.x - x_min).abs() <= 0.050000001;
        let near_max_x = (v.x - x_max).abs() <= 0.050000001;
        let near_min_y = (v.y - y_min).abs() <= 0.050000001;
        let near_max_y = (v.y - y_max).abs() <= 0.050000001;
        // Retail breaks if neither edge matches or both match on one axis.
        if (!near_min_x && !near_max_x)
            || near_min_x == near_max_x
            || (!near_min_y && !near_max_y)
            || near_min_y == near_max_y
        {
            return true;
        }
        let corner = (near_max_y as usize) + 2 * (near_max_x as usize);
        if seen[corner] {
            return true;
        }
        seen[corner] = true;
        if near_min_x {
            cnt_u_min += 1;
            sum_u_min += v.u;
        } else {
            cnt_u_max += 1;
            sum_u_max += v.u;
        }
        if near_min_y {
            cnt_v_min += 1;
            sum_v_min += v.v;
        } else {
            cnt_v_max += 1;
            sum_v_max += v.v;
        }
    }
    if cnt_u_min != 2 || cnt_u_max != 2 || cnt_v_min != 2 || cnt_v_max != 2 {
        return true;
    }

    let new_min_x = box_cache.min_x.max(x_min);
    let new_min_y = box_cache.min_y.max(y_min);
    let new_max_x = box_cache.max_x.min(x_max);
    let new_max_y = box_cache.max_y.min(y_max);
    if new_max_x <= new_min_x || new_max_y <= new_min_y {
        return false;
    }
    if new_min_x == x_min && new_max_x == x_max && new_min_y == y_min && new_max_y == y_max {
        return true;
    }

    let avg_u_min = sum_u_min * 0.5;
    let avg_v_min = sum_v_min * 0.5;
    let du = sum_u_max * 0.5 - avg_u_min;
    let dv = sum_v_max * 0.5 - avg_v_min;
    let inv_w = 1.0 / old_w;
    let inv_h = 1.0 / old_h;
    for v in vertices.iter_mut() {
        let new_x = if v.x > old_center_x {
            new_max_x
        } else {
            new_min_x
        };
        let new_y = if v.y > old_center_y {
            new_max_y
        } else {
            new_min_y
        };
        let new_u = ((new_x - x_min) * inv_w) * du + avg_u_min;
        let new_v = ((new_y - y_min) * inv_h) * dv + avg_v_min;
        v.x = new_x;
        v.y = new_y;
        v.u = new_u;
        v.v = new_v;
    }
    true
}

/// Result of `overlay_3a560`: rewritten/scaled 4 vertices plus the retail
/// pivot/scale outputs.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay3a560Result {
    /// Vertices after the `0x1003B640` 3A560 rewrite and scaling around
    /// `(center_x, center_y)`.
    pub vertices: [GeomVertex; 4],
    /// The 32x32 (grid) rewritten vertices before the final scale.
    pub grid_vertices: [GeomVertex; 4],
    pub center_x: f64,
    pub center_y: f64,
    pub scale: f64,
    pub grid_x0: f64,
    pub grid_y0: f64,
    pub grid_x1: f64,
    pub grid_y1: f64,
    pub size_x: f64,
    pub size_y: f64,
}

/// Retail `sub_1003A560` (0x1003A560) + the `0x1003B640` rewrite block
/// (0x1003B640 lines 324..410).  Applies to 32x32 HUD/map blocks called from
/// one of `sub_1003A500`'s special return addresses (excluding `0x4D155F`).
pub fn overlay_3a560(
    vertices: &[GeomVertex; 4],
    caller: u32,
    gate: &OverlayGate,
    ws: &WidescreenInfo,
) -> Option<Overlay3a560Result> {
    if !is_widescreen_special(caller)
        || caller == CALLER_DRAWQUAD_HUD
        || !gate.widescreen
        || gate.logical_w == 0
        || gate.logical_h == 0
        || 3 * (gate.logical_w as u64) <= 4 * (gate.logical_h as u64)
        || gate.movie_canvas
        || !gate.has_texture_slot(32, 32)
    {
        return None;
    }

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    let mut rhw_min = f32::INFINITY;
    let mut rhw_max = f32::NEG_INFINITY;
    let mut u_min = f32::INFINITY;
    let mut u_max = f32::NEG_INFINITY;
    let mut v_min = f32::INFINITY;
    let mut v_max = f32::NEG_INFINITY;
    for v in vertices {
        if invalid_float(v.x)
            || invalid_float(v.y)
            || invalid_float(v.u)
            || invalid_float(v.v)
            || invalid_float(v.rhw)
            || v.rhw <= 0.000001
        {
            return None;
        }
        x_min = x_min.min(v.x);
        x_max = x_max.max(v.x);
        y_min = y_min.min(v.y);
        y_max = y_max.max(v.y);
        rhw_min = rhw_min.min(v.rhw);
        rhw_max = rhw_max.max(v.rhw);
        u_min = u_min.min(v.u);
        u_max = u_max.max(v.u);
        v_min = v_min.min(v.v);
        v_max = v_max.max(v.v);
    }
    if rhw_min < 0.99000001 || rhw_max > 1.01 {
        return None;
    }

    let x_span = x_max - x_min;
    let y_span = y_max - y_min;
    let u_span = u_max - u_min;
    let v_span = v_max - v_min;
    if !(x_span > 0.0
        && y_span > 0.0
        && u_span >= 0.0049999999
        && v_span >= 0.0049999999
        && u_min >= -0.0099999998
        && u_max <= 1.01
        && v_min >= -0.0099999998
        && v_max <= 1.01)
    {
        return None;
    }

    let mut x0 = (x_min as f64) - (u_min as f64) * (x_span as f64) / (u_span as f64);
    let mut y0 = (y_min as f64) - (v_min as f64) * (y_span as f64) / (v_span as f64);
    let sx;
    let sy;

    if u_span < 0.995 || x_span >= 31.5 {
        sx = (x_span as f64) / (u_span as f64);
    } else if x_min > 0.5 {
        if gate.logical_w == 0 || x_max < (gate.logical_w as f32) - 0.5 {
            return None;
        }
        x0 = (x_max as f64) - 32.0;
        sx = 32.0;
    } else {
        sx = 32.0;
        x0 = x_min as f64;
    }

    if v_span >= 0.995 && y_span < 31.5 {
        if y_min > 0.5 {
            if gate.logical_h == 0 || y_max < (gate.logical_h as f32) - 0.5 {
                return None;
            }
            y0 = (y_max as f64) - 32.0;
        } else {
            y0 = y_min as f64;
        }
        sy = 32.0;
    } else {
        sy = (y_span as f64) / (v_span as f64);
    }

    if !(sx >= 24.0 && sx <= 40.0 && sy >= 24.0 && sy <= 40.0 && (sx - sy).abs() <= 2.0) {
        return None;
    }
    let scale_h = ws.scale_h;
    if !(scale_h > 1.001) {
        return None;
    }
    let max_s = sy.max(sx);
    let scale = scale_h * 32.0 / max_s;
    if max_s <= 0.0 || scale_h * 32.0 <= 0.0 {
        return None;
    }
    if (scale - 1.0).abs() <= 0.001 {
        return None;
    }

    let center_x = gate.map_offset_x as f64 + x0;
    let center_y = gate.map_offset_y as f64 + y0;
    let x1 = x0 + sx;
    let y1 = y0 + sy;

    let v27 = vertices[1].x >= vertices[0].x;
    let v28 = vertices[3].y >= vertices[0].y;
    let v30 = vertices[1].u >= vertices[0].u;
    let v31 = vertices[3].v >= vertices[0].v;
    let x_a14 = if v27 { x0 } else { x1 };
    let x_a23 = if v27 { x1 } else { x0 };
    let y_a12 = if v28 { y0 } else { y1 };
    let y_a34 = if v28 { y1 } else { y0 };
    let u_a14 = if v30 { 0.0 } else { 1.0 };
    let u_a23 = if v30 { 1.0 } else { 0.0 };
    let v_a12 = if v31 { 0.0 } else { 1.0 };
    let v_a34 = if v31 { 1.0 } else { 0.0 };

    let mut grid_vertices = *vertices;
    grid_vertices[0].x = x_a14 as f32;
    grid_vertices[0].y = y_a12 as f32;
    grid_vertices[0].u = u_a14;
    grid_vertices[0].v = v_a12;
    grid_vertices[1].x = x_a23 as f32;
    grid_vertices[1].y = y_a12 as f32;
    grid_vertices[1].u = u_a23;
    grid_vertices[1].v = v_a12;
    grid_vertices[2].x = x_a23 as f32;
    grid_vertices[2].y = y_a34 as f32;
    grid_vertices[2].u = u_a23;
    grid_vertices[2].v = v_a34;
    grid_vertices[3].x = x_a14 as f32;
    grid_vertices[3].y = y_a34 as f32;
    grid_vertices[3].u = u_a14;
    grid_vertices[3].v = v_a34;

    let mut out = grid_vertices;
    for v in out.iter_mut() {
        v.x = (((v.x as f64) - center_x) * scale + center_x) as f32;
        v.y = (((v.y as f64) - center_y) * scale + center_y) as f32;
    }

    Some(Overlay3a560Result {
        vertices: out,
        grid_vertices,
        center_x,
        center_y,
        scale,
        grid_x0: x0,
        grid_y0: y0,
        grid_x1: x1,
        grid_y1: y1,
        size_x: sx,
        size_y: sy,
    })
}

/// Result of `overlay_3abd0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay3abd0Result {
    /// Input vertices scaled around `(center_x, center_y)` (what `0x1003CAE0`
    /// / `0x1003D310` write back into their temporary vertex copies).
    pub vertices: Vec<GeomVertex>,
    pub center_x: f64,
    pub center_y: f64,
    pub scale: f64,
}

/// Retail `sub_1003ABD0` (0x1003ABD0) applied to a vertex list (3 for
/// `drawtri`, count+2 for the `0x457ED7` drawtrifan/tristrip special path).
pub fn overlay_3abd0(
    vertices: &[GeomVertex],
    caller: u32,
    gate: &OverlayGate,
    ws: &WidescreenInfo,
) -> Option<Overlay3abd0Result> {
    if vertices.is_empty()
        || !is_widescreen_special(caller)
        || caller == 0x4550_23
        || caller == 0x4556_7E
        || !gate.widescreen
        || gate.logical_w == 0
        || gate.logical_h == 0
        || 3 * (gate.logical_w as u64) <= 4 * (gate.logical_h as u64)
        || gate.movie_canvas
        || !gate.cursor_valid
        || !gate.has_texture_slot(32, 32)
    {
        return None;
    }

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    let mut rhw_min = f32::INFINITY;
    let mut rhw_max = f32::NEG_INFINITY;
    let mut u_min = f32::INFINITY;
    let mut u_max = f32::NEG_INFINITY;
    let mut v_min = f32::INFINITY;
    let mut v_max = f32::NEG_INFINITY;
    for v in vertices {
        if invalid_float(v.x)
            || invalid_float(v.y)
            || invalid_float(v.u)
            || invalid_float(v.v)
            || invalid_float(v.rhw)
            || v.rhw <= 0.000001
        {
            return None;
        }
        x_min = x_min.min(v.x);
        x_max = x_max.max(v.x);
        y_min = y_min.min(v.y);
        y_max = y_max.max(v.y);
        rhw_min = rhw_min.min(v.rhw);
        rhw_max = rhw_max.max(v.rhw);
        u_min = u_min.min(v.u);
        u_max = u_max.max(v.u);
        v_min = v_min.min(v.v);
        v_max = v_max.max(v.v);
    }
    if !(rhw_min >= 0.99000001
        && rhw_max <= 1.01
        && u_min >= -0.0099999998
        && u_max <= 1.01
        && v_min >= -0.0099999998
        && v_max <= 1.01)
    {
        return None;
    }

    // The primitive must touch a screen edge (0x1003ABD0 LABEL_33).
    if !(x_min <= 1.0
        || y_min <= 1.0
        || x_max >= (gate.logical_w as f32) - 1.0
        || y_max >= (gate.logical_h as f32) - 1.0)
    {
        return None;
    }

    let geo_w = x_max - x_min;
    let geo_h = y_max - y_min;
    let uv_w = u_max - u_min;
    let uv_h = v_max - v_min;
    if !(geo_w > 0.0 && geo_h > 0.0 && uv_w >= 0.005 && uv_h >= 0.005) {
        return None;
    }
    let sx = (geo_w as f64) / (uv_w as f64);
    if !(sx >= 24.0 && sx <= 40.0) {
        return None;
    }
    let sy = (geo_h as f64) / (uv_h as f64);
    if !(sy >= 24.0 && sy <= 40.0 && (sx - sy).abs() <= 2.0) {
        return None;
    }

    let center_x = (x_min as f64) - (u_min as f64) * sx + gate.map_offset_x as f64;
    let center_y = (y_min as f64) - (v_min as f64) * sy + gate.map_offset_y as f64;
    if (center_x - gate.cursor_x as f64).abs() > 96.0
        || (center_y - gate.cursor_y as f64).abs() > 96.0
    {
        return None;
    }
    let scale_h = ws.scale_h;
    if !(scale_h > 1.001) {
        return None;
    }
    let max_s = sy.max(sx);
    let scale = scale_h * 32.0 / max_s;
    if max_s <= 0.0 || scale_h * 32.0 <= 0.0 {
        return None;
    }
    if (scale - 1.0).abs() <= 0.001 {
        return None;
    }

    let mut out = vertices.to_vec();
    for v in out.iter_mut() {
        v.x = (((v.x as f64) - center_x) * scale + center_x) as f32;
        v.y = (((v.y as f64) - center_y) * scale + center_y) as f32;
    }
    Some(Overlay3abd0Result {
        vertices: out,
        center_x,
        center_y,
        scale,
    })
}

/// Retail `sub_10037F40` (0x10037F40): line caller width/detail special case.
///
/// The complete caller set in the retail DLL is exactly `{0x4DE8DF, 0x4EC6D7}`;
/// both are checked together with `byte_11095ACD != 0` and
/// `ws+56 > 1.001`.
pub fn is_line_special(caller: u32, widescreen: bool, scale_h: f64) -> bool {
    widescreen
        && (caller == CALLER_LINE_STRIP_1 || caller == CALLER_LINE_MESH_TACH)
        && scale_h > 1.001
}

/// Retail `sub_10037F80` (0x10037F80): returns `scale_h` when
/// `is_line_special`, otherwise `1.0`.
pub fn line_special_scale(caller: u32, widescreen: bool, scale_h: f64) -> f32 {
    if is_line_special(caller, widescreen, scale_h) {
        scale_h as f32
    } else {
        1.0
    }
}

/// Retail `0x100381E0` yellow-line caller width test.
///
/// True only for callers `0x4545D8`/`0x4549AB`, `widescreen`, both endpoint
/// colors (low 24 bits `0x00FF00`) yellow and `scale_h > 1.001`.
pub fn is_line_yellow_caller(
    caller: u32,
    color_a: u32,
    color_b: u32,
    widescreen: bool,
    scale_h: f64,
) -> bool {
    widescreen
        && (caller == CALLER_DRAWLINE_YELLOW_1 || caller == CALLER_DRAWLINE_YELLOW_2)
        && (color_a & 0x00FF_FFFF) == 0x0000_FF00
        && (color_b & 0x00FF_FFFF) == 0x0000_FF00
        && scale_h > 1.001
}

/// Retail `0x100381E0` line width: `default_width * scale_h` for the yellow
/// caller special case, else unchanged.
pub fn drawline_width_381e0(
    default_width: f32,
    caller: u32,
    color_a: u32,
    color_b: u32,
    widescreen: bool,
    scale_h: f64,
) -> f32 {
    if is_line_yellow_caller(caller, color_a, color_b, widescreen, scale_h) {
        default_width * (scale_h as f32)
    } else {
        default_width
    }
}

/// Retail `sub_10039060` (0x10039060) line-strip width.
pub fn line_strip_width(caller: u32, widescreen: bool, scale_h: f64) -> f32 {
    if widescreen
        && (caller == CALLER_LINE_STRIP_1 || caller == CALLER_LINE_MESH_TACH)
        && scale_h > 1.001
    {
        scale_h as f32
    } else {
        1.0
    }
}

/// Retail `sub_100385C0` (0x100385C0): whether the frame's line-mesh bbox spans
/// at least 18% of logical width or height.
pub fn line_bbox_large(bbox: &LineBboxCache, frame: u64, logical_w: u32, logical_h: u32) -> bool {
    if !bbox.valid || bbox.frame != frame {
        return false;
    }
    let v0 = if logical_w != 0 {
        logical_w as f32
    } else {
        640.0
    };
    if (bbox.max_x - bbox.min_x) >= v0 * 0.18000001 {
        return true;
    }
    let v1 = if logical_h != 0 {
        logical_h as f32
    } else {
        480.0
    };
    (bbox.max_y - bbox.min_y) >= v1 * 0.18000001
}

/// Retail `sub_10038370` (0x10038370): accumulate the caller-`0x4EC6D7`
/// line-mesh bounding box into the per-frame `xmmword_110D81C0` cache.
///
/// Returns `true` when the cache was updated.
pub fn line_bbox_38370(
    count: u32,
    verts: &[GeomVertex],
    indices: &[u32],
    caller: u32,
    widescreen: bool,
    scale_h: f64,
    frame: u64,
    cache: &mut LineBboxCache,
) -> bool {
    if caller != CALLER_LINE_MESH_TACH
        || !is_line_special(caller, widescreen, scale_h)
        || count == 0
        || count > 0x1000
    {
        return false;
    }
    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    for i in 0..count as usize {
        let ia = match indices.get(2 * i) {
            Some(&v) => v as usize,
            None => return false,
        };
        let ib = match indices.get(2 * i + 1) {
            Some(&v) => v as usize,
            None => return false,
        };
        let (a, b) = match (verts.get(ia), verts.get(ib)) {
            (Some(a), Some(b)) => (a, b),
            _ => return false,
        };
        if a.has_invalid_xy() || b.has_invalid_xy() {
            return false;
        }
        x_min = x_min.min(a.x).min(b.x);
        x_max = x_max.max(a.x).max(b.x);
        y_min = y_min.min(a.y).min(b.y);
        y_max = y_max.max(a.y).max(b.y);
    }
    if !(x_max > x_min && y_max > y_min) {
        return false;
    }
    if cache.valid && cache.frame == frame {
        x_min = x_min.min(cache.min_x);
        x_max = x_max.max(cache.max_x);
        y_min = y_min.min(cache.min_y);
        y_max = y_max.max(cache.max_y);
    } else {
        cache.valid = true;
        cache.frame = frame;
    }
    cache.min_x = x_min;
    cache.max_x = x_max;
    cache.min_y = y_min;
    cache.max_y = y_max;
    true
}

/// Result of `line_mesh_38820` (0x10038820).
#[derive(Clone, Debug, PartialEq)]
pub struct LineMesh38820 {
    /// Grid lines emitted through `sub_10038E50` (two endpoints each), in
    /// retail draw order: vertical grid lines first, then horizontal ones.
    pub lines: Vec<[GeomVertex; 2]>,
    /// Retail return value: `true` only when both orientation counts are
    /// non-zero and the frame box cache was written.
    pub box_written: bool,
    /// `true` when the box went to `byte_110D8190` (large background), else
    /// `byte_110D8158`.
    pub used_box_8190: bool,
}

/// Retail `sub_10038820` (0x10038820): caller-`0x4DE8DF` line mesh special
/// grid generator.
///
/// `verts` use the 32-byte `GeomVertex` layout and `indices` holds `count`
/// index pairs. Returns `None` when retail returns 0 before constructing
/// lines; otherwise `box_written` mirrors its return value.
pub fn line_mesh_38820(
    count: u32,
    verts: &[GeomVertex],
    indices: &[u32],
    caller: u32,
    widescreen: bool,
    scale_h: f64,
    logical_w: u32,
    logical_h: u32,
    frame: u64,
    state: &mut OverlayState,
) -> Option<LineMesh38820> {
    if count < 2 || caller != CALLER_LINE_STRIP_1 || !is_line_special(caller, widescreen, scale_h) {
        return None;
    }

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    let mut have_h = false;
    let mut have_v = false;
    let mut h_left: Option<GeomVertex> = None;
    let mut h_right: Option<GeomVertex> = None;
    let mut v_top: Option<GeomVertex> = None;
    let mut v_bottom: Option<GeomVertex> = None;

    for i in 0..count as usize {
        let ia = match indices.get(2 * i) {
            Some(&v) => v as usize,
            None => return None,
        };
        let ib = match indices.get(2 * i + 1) {
            Some(&v) => v as usize,
            None => return None,
        };
        let (a, b) = match (verts.get(ia), verts.get(ib)) {
            (Some(a), Some(b)) => (a, b),
            _ => return None,
        };
        if a.has_invalid_xy() || b.has_invalid_xy() {
            return None;
        }
        x_min = x_min.min(a.x).min(b.x);
        x_max = x_max.max(a.x).max(b.x);
        y_min = y_min.min(a.y).min(b.y);
        y_max = y_max.max(a.y).max(b.y);

        let dx = (a.x - b.x).abs();
        let dy = (a.y - b.y).abs();
        if dx >= 0.0099999998 {
            if dy >= 0.0099999998 {
                return None;
            }
            if !have_h {
                have_h = true;
                let (left, right) = if b.x >= a.x { (a, b) } else { (b, a) };
                h_left = Some(*left);
                h_right = Some(*right);
            }
        } else if !have_v {
            have_v = true;
            let (top, bottom) = if b.y >= a.y { (a, b) } else { (b, a) };
            v_top = Some(*top);
            v_bottom = Some(*bottom);
        }
    }
    if !(have_h && have_v && (x_max - x_min) > 8.0 && (y_max - y_min) > 8.0) {
        return None;
    }

    let width = x_max - x_min;
    let height = y_max - y_min;
    // Retail calls sub_10063E20 (cvttss2si/trunc) on width*0.125 and height*0.1.
    let step_x = (width * 0.125) as i32;
    let step_y = (height * 0.1) as i32;
    if step_x == 0 || step_y == 0 {
        return None;
    }

    let lw = if logical_w != 0 {
        logical_w as f32
    } else {
        640.0
    };
    let lh = if logical_h != 0 {
        logical_h as f32
    } else {
        480.0
    };
    let background = width >= lw * 0.30000001 || height >= lh * 0.30000001;

    let mut lines: Vec<[GeomVertex; 2]> = Vec::new();
    let mut vcount = 0u32;
    let mut x = (step_x as f32) * 0.5 + x_min;
    while x_max > x && vcount < 0x40 {
        let mut start = v_top.unwrap();
        start.x = x;
        start.y = y_min;
        let mut end = v_bottom.unwrap();
        end.x = x;
        end.y = y_max;
        lines.push([start, end]);
        vcount += 1;
        x += step_x as f32;
    }

    let mut hcount = 0u32;
    let mut y = (step_y as f32) * 0.5 + y_min;
    while y_max > y && hcount < 0x40 {
        let mut start = h_left.unwrap();
        start.x = x_min;
        start.y = y;
        let mut end = h_right.unwrap();
        end.x = x_max;
        end.y = y;
        lines.push([start, end]);
        hcount += 1;
        y += step_y as f32;
    }

    let mut box_written = false;
    let mut used_box_8190 = false;
    if vcount != 0 && hcount != 0 {
        let box_cache = BoxCache {
            valid: true,
            frame,
            min_x: x_min,
            max_x: x_max,
            min_y: y_min,
            max_y: y_max,
        };
        if background {
            state.box_8190 = box_cache;
            used_box_8190 = true;
        } else {
            state.box_8158 = box_cache;
        }
        box_written = true;
    }
    Some(LineMesh38820 {
        lines,
        box_written,
        used_box_8190,
    })
}

/// Retail `0x100299E0` + `0x10029A90` (called from `0x1002A930`): compute the
/// race HUD "vertex-fit" area inside the physical surface.  For a >4:3 logical
/// mode the HUD is fitted into a centred 4:3 area; the layer-2 viewport is then
/// set to this rect (`0x10029DA0` from `0x10029E80`), squeezing the full-width
/// HUD coordinate space back to the 4:3 proportions instead of stretching it
/// horizontally across the widescreen surface.
///
/// `phys_w/phys_h` = surface/window size (retail qword_1008BB30);
/// `logical_w/logical_h` = logical THRASH mode (retail dword_1008BB3C/38).
pub fn race_hud_fit_area(
    phys_w: u32,
    phys_h: u32,
    logical_w: u32,
    logical_h: u32,
) -> Option<(u32, u32, u32, u32)> {
    if phys_w == 0 || phys_h == 0 || logical_w == 0 || logical_h == 0 {
        return None;
    }
    if 3u64 * logical_w as u64 <= 4u64 * logical_h as u64 {
        return None;
    }
    // sub_100298D0: fit the physical surface rect into the logical aspect.
    let mut w = phys_w as u64;
    let mut h = phys_h as u64;
    let mut x = 0u64;
    let mut y = 0u64;
    let phys_w64 = phys_w as u64;
    let phys_h64 = phys_h as u64;
    let log_w64 = logical_w as u64;
    let log_h64 = logical_h as u64;
    let phys_aspect_wider = phys_w64 * log_h64 > phys_h64 * log_w64;
    if phys_aspect_wider {
        // rect wider than target: keep height, shrink width, centre horizontally
        let nw = (h * log_w64) / log_h64;
        x += (w - nw) / 2;
        w = nw;
    } else if phys_w64 * log_h64 < phys_h64 * log_w64 {
        // rect narrower: keep width, shrink height, centre vertically
        let nh = (w * log_h64) / log_w64;
        y += (h - nh) / 2;
        h = nh;
    }
    if w == 0 || h == 0 {
        return None;
    }
    // sub_10029A90: clamp the fitted rect's aspect to 4:3, centred.
    if 3 * w > 4 * h {
        let nw = (4 * h) / 3;
        x += (w - nw) / 2;
        w = nw;
    } else if 3 * w < 4 * h {
        let nh = (3 * w) / 4;
        y += (h - nh) / 2;
        h = nh;
    }
    if w == 0 || h == 0 {
        return None;
    }
    Some((x as u32, y as u32, w as u32, h as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate() -> OverlayGate {
        OverlayGate {
            widescreen: true,
            alpha_blend: true,
            blend_preset: 0,
            alpha_test: false,
            state706: false,
            state21: false,
            depth_test: false,
            movie_canvas: false,
            logical_w: 1280,
            logical_h: 720,
            texture_w: 32,
            texture_h: 32,
            texture_handle: 0x1234,
            split_active: true,
            current_layer: 2,
            cursor_valid: true,
            cursor_x: 10,
            cursor_y: 10,
            map_offset_x: 7,
            map_offset_y: 1,
        }
    }

    fn ws_720() -> WidescreenInfo {
        widescreen_info(1280, 720, 1280, 720, false, false, false)
    }

    fn quad(x0: f32, y0: f32, x1: f32, y1: f32) -> [GeomVertex; 4] {
        [
            GeomVertex::new(x0, y0, 1.0, 1.0, 0.0, 0.0),
            GeomVertex::new(x1, y0, 1.0, 1.0, 1.0, 0.0),
            GeomVertex::new(x1, y1, 1.0, 1.0, 1.0, 1.0),
            GeomVertex::new(x0, y1, 1.0, 1.0, 0.0, 1.0),
        ]
    }

    fn assert_close(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} != {b}");
    }

    #[test]
    fn widescreen_info_matches_sub_10028b40() {
        let info = widescreen_info(1280, 720, 1920, 1080, false, false, false);
        assert_eq!(info.logical_w_f, 1280.0);
        assert_eq!(info.logical_h_f, 720.0);
        assert_eq!(info.scale_h, 1.5);
        assert_eq!(info.margin_x, 1280.0 * 0.08);
        assert_eq!(info.margin_y, 720.0 * 0.08);
        assert_eq!(info.hud_scale, 1.0);
        assert!(!info.flag_hud);
        assert!(!info.flag_surface_wide);

        let legacy = widescreen_info(1280, 720, 1600, 900, true, false, false);
        assert!(legacy.flag_hud);
        assert!(legacy.flag_surface_wide);
        assert!((legacy.hud_scale - 900.0 * 4.0 / (1600.0 * 3.0)).abs() < 1e-12);

        let legacy_hud = widescreen_info(1280, 720, 1600, 900, true, true, false);
        assert!(!legacy_hud.flag_hud);
        assert_eq!(legacy_hud.hud_scale, 1.0);

        // B26 && !B24 with only a valid wide surface (4:3 logical) still sets
        // the +72 flag, but only a >4:3 surface sets +73 / scales +64.
        let surf_only = widescreen_info(640, 480, 1600, 900, true, false, false);
        assert!(surf_only.flag_hud);
        assert!(surf_only.flag_surface_wide);
        assert!((surf_only.hud_scale - 0.75).abs() < 1e-12);

        let fallback = widescreen_info(0, 0, 0, 0, false, false, false);
        assert_eq!(fallback.logical_w_f, 640.0);
        assert_eq!(fallback.logical_h_f, 480.0);
        assert_eq!(fallback.scale_h, 1.0);
    }

    #[test]
    fn special_return_address_set_is_complete() {
        for &a in WIDESCREEN_SPECIAL_CALLERS.iter() {
            assert!(is_widescreen_special(a), "{a:#x}");
        }
        assert_eq!(
            WIDESCREEN_SPECIAL_CALLERS.len(),
            10,
            "0x1003A500 checks exactly ten return addresses"
        );
        for a in [
            CALLER_DRAWQUAD_HUD,
            CALLER_DRAWQUADMESH_TEXT,
            A7_MAP_TEXT_MARKER,
            CALLER_LINE_STRIP_1,
            CALLER_LINE_MESH_TACH,
            CALLER_DRAWLINE_YELLOW_1,
            CALLER_DRAWLINE_YELLOW_2,
        ] {
            assert!(!is_widescreen_special(a), "{a:#x}");
        }
    }

    #[test]
    fn rect_overlap_matches_sub_10038680() {
        assert!(rect_overlap_38680(
            50.0, 50.0, 20.0, 20.0, 50.0, 50.0, 20.0, 20.0
        ));
        // Stored height defines the overlap tolerance.
        assert!(rect_overlap_38680(
            50.0, 50.0, 20.0, 20.0, 50.0, 68.0, 20.0, 12.0
        ));
        assert!(!rect_overlap_38680(
            50.0, 50.0, 20.0, 20.0, 50.0, 80.0, 20.0, 12.0
        ));
        assert!(!rect_overlap_38680(
            0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 10.0, 10.0
        ));
        assert!(!rect_overlap_38680(
            f32::NAN,
            0.0,
            10.0,
            10.0,
            0.0,
            0.0,
            10.0,
            10.0
        ));
    }

    #[test]
    fn overlay_39380_panel_and_overlay_paths() {
        let g = gate();
        let ws = ws_720();
        let mut st = OverlayState {
            frame: 10,
            box_8158: BoxCache {
                valid: true,
                frame: 10,
                min_x: 0.0,
                max_x: 100.0,
                min_y: 0.0,
                max_y: 100.0,
            },
            ..Default::default()
        };
        let v = quad(10.0, 10.0, 42.0, 42.0);
        let out = overlay_39380(&v, &g, &ws, &mut st).expect("panel path");
        assert!(!out.overlay);
        // (H/480) / (W/640) = 1.5 / 2.0 = 0.75
        assert!((out.scale - 0.75).abs() < 1e-9);
        assert_eq!(out.center_x, 26.0);
        assert_eq!(out.center_y, 26.0);
        assert!(st.panel_box_valid);
        assert_eq!(st.panel_box, [10.0, 42.0, 10.0, 42.0]);

        // Outside box8158 -> no rewrite/panel.
        let v_out = quad(200.0, 200.0, 232.0, 232.0);
        assert!(overlay_39380(&v_out, &g, &ws, &mut st).is_none());

        // Full UV but non-square quad is rejected.
        let nonsquare = quad(10.0, 10.0, 50.0, 42.0);
        assert!(overlay_39380(&nonsquare, &g, &ws, &mut st).is_none());

        // Texture slot is not 32x32.
        let mut g2 = g;
        g2.texture_w = 256;
        assert!(overlay_39380(&v, &g2, &ws, &mut st).is_none());
        // State gate.
        let mut g3 = g;
        g3.depth_test = true;
        assert!(overlay_39380(&v, &g3, &ws, &mut st).is_none());
        let mut g4 = g;
        g4.blend_preset = 1;
        assert!(overlay_39380(&v, &g4, &ws, &mut st).is_none());

        // Partial UV sub-rect path.
        let mut pv = quad(100.0, 200.0, 120.0, 220.0);
        for (i, u) in [0.25f32, 0.75, 0.75, 0.25].iter().enumerate() {
            pv[i].u = *u;
        }
        for (i, vv) in [0.25f32, 0.25, 0.75, 0.75].iter().enumerate() {
            pv[i].v = *vv;
        }
        st.box_8158 = BoxCache {
            valid: true,
            frame: 10,
            min_x: 0.0,
            max_x: 300.0,
            min_y: 0.0,
            max_y: 300.0,
        };
        let p = overlay_39380(&pv, &g, &ws, &mut st).expect("partial quad");
        assert!(!p.overlay);
        assert_eq!(p.center_x, 110.0);
        assert_eq!(p.center_y, 210.0);
        let expected_size = (0.96875 / 0.5) * 20.0;
        assert_close(st.panel_box[1] - st.panel_box[0], expected_size, 1e-3);

        // Big line bbox + box8190 path: overlay=true, scale=1, centre list.
        st.line_bbox = LineBboxCache {
            valid: true,
            frame: 10,
            min_x: 0.0,
            max_x: 300.0,
            min_y: 0.0,
            max_y: 100.0,
        };
        st.box_8190 = BoxCache {
            valid: true,
            frame: 10,
            min_x: 0.0,
            max_x: 100.0,
            min_y: 0.0,
            max_y: 100.0,
        };
        let o = overlay_39380(&v, &g, &ws, &mut st).expect("overlay path");
        assert!(o.overlay);
        assert_eq!(o.scale, 1.0);
        assert_eq!(st.overlay_centers, vec![[26.0, 26.0, 32.0, 32.0]]);
        // Dedupe within 1px.
        let _ = overlay_39380(&v, &g, &ws, &mut st).unwrap();
        assert_eq!(st.overlay_centers.len(), 1);
        // A far-away centre appends a second entry.
        let v2 = quad(60.0, 60.0, 92.0, 92.0);
        let _ = overlay_39380(&v2, &g, &ws, &mut st).unwrap();
        assert_eq!(st.overlay_centers.len(), 2);
        // Centre list cap 32.
        for i in 0..40 {
            let x = 2.0 + (i as f32) * 2.0;
            let q = quad(x, 2.0, x + 20.0, 22.0);
            let _ = overlay_39380(&q, &g, &ws, &mut st);
        }
        assert_eq!(st.overlay_centers.len(), 32);
        // Overlay path rejects when box8190 active but centre outside it.
        let far = quad(150.0, 10.0, 182.0, 42.0);
        assert!(overlay_39380(&far, &g, &ws, &mut st).is_none());
    }

    #[test]
    fn overlay_39d20_cache_panel_and_overlay() {
        let mut g = gate();
        g.texture_w = 256;
        g.texture_h = 256;
        let ws = ws_720();
        let mut st = OverlayState {
            frame: 20,
            box_8158: BoxCache {
                valid: true,
                frame: 20,
                min_x: 0.0,
                max_x: 200.0,
                min_y: 0.0,
                max_y: 200.0,
            },
            ..Default::default()
        };
        // 20x10 label, UV span 0.15 (retail requires <= 0.2), rhw 1.
        let mk = |x0: f32| {
            [
                GeomVertex::new(x0, 45.0, 0.5, 1.0, 0.1, 0.1),
                GeomVertex::new(x0 + 20.0, 45.0, 0.5, 1.0, 0.25, 0.1),
                GeomVertex::new(x0 + 20.0, 55.0, 0.5, 1.0, 0.25, 0.25),
                GeomVertex::new(x0, 55.0, 0.5, 1.0, 0.1, 0.25),
            ]
        };
        let v = mk(40.0);
        let out = overlay_39d20(&v, &g, &ws, &mut st).expect("box8158 label");
        assert!(!out.overlay);
        assert!((out.scale - 1.5).abs() < 1e-9);
        assert_eq!(out.center_x, 40.0);
        assert_eq!(out.center_y, 50.0);
        assert!(st.label_cache.valid);
        assert!(!st.label_cache.marker);
        assert_eq!(st.label_cache.texture, g.texture_handle);
        assert_eq!(st.label_cache.frame, 20);
        assert_eq!(st.label_cache.x_field, 40.0);
        assert_eq!(st.label_cache.y_field, 50.0);
        assert_eq!(st.label_cache.min_x, 40.0);
        assert_eq!(st.label_cache.max_x, 60.0);

        // Cache hit within tolerance returns the cached anchors.
        let v2 = mk(42.0);
        let out2 = overlay_39d20(&v2, &g, &ws, &mut st).expect("cache hit");
        assert_eq!(out2.center_x, 40.0);
        assert_eq!(out2.center_y, 50.0);
        assert_eq!(st.label_cache.min_x, 42.0);
        assert_eq!(st.label_cache.max_x, 62.0);

        // Size > 24 rejected.
        let big = [
            GeomVertex::new(40.0, 40.0, 0.5, 1.0, 0.1, 0.1),
            GeomVertex::new(66.0, 40.0, 0.5, 1.0, 0.5, 0.1),
            GeomVertex::new(66.0, 50.0, 0.5, 1.0, 0.5, 0.5),
            GeomVertex::new(40.0, 50.0, 0.5, 1.0, 0.1, 0.5),
        ];
        assert!(overlay_39d20(&big, &g, &ws, &mut st).is_none());

        // rhw outside [0.99, 1.01].
        let mut bad_rhw = v;
        bad_rhw[0].rhw = 0.9;
        assert!(overlay_39d20(&bad_rhw, &g, &ws, &mut st).is_none());
        // UV span > 0.2.
        let mut bad_uv = v;
        bad_uv[1].u = 0.5;
        assert!(overlay_39d20(&bad_uv, &g, &ws, &mut st).is_none());
        // Texture slot is not 256x256.
        let mut g256 = g;
        g256.texture_w = 32;
        assert!(overlay_39d20(&v, &g256, &ws, &mut st).is_none());

        // Panel-box only path (no box8158).
        let mut stp = OverlayState {
            frame: 20,
            panel_box_valid: true,
            panel_box_frame: 20,
            panel_box: [30.0, 70.0, 40.0, 60.0],
            ..Default::default()
        };
        let outp = overlay_39d20(&mk(40.0), &g, &ws, &mut stp).expect("panel overlap");
        assert!(!outp.overlay);
        assert_eq!(outp.center_x, 40.0);

        // No box8158/panel/line-bbox/cache -> early return.
        let mut sty = OverlayState {
            frame: 20,
            ..Default::default()
        };
        assert!(overlay_39d20(&mk(40.0), &g, &ws, &mut sty).is_none());

        // Big line bbox + split active + layer 2 clears the cache and returns 0.
        st.label_cache.valid = true;
        st.label_cache.marker = true;
        st.line_bbox = LineBboxCache {
            valid: true,
            frame: 20,
            min_x: 0.0,
            max_x: 300.0,
            min_y: 0.0,
            max_y: 100.0,
        };
        assert!(overlay_39d20(&v, &g, &ws, &mut st).is_none());
        assert!(!st.label_cache.valid);

        // Big line bbox + layer 1 + overlapping stored centre -> overlay=true.
        g.current_layer = 1;
        st.box_8158 = BoxCache {
            valid: true,
            frame: 20,
            min_x: 0.0,
            max_x: 200.0,
            min_y: 0.0,
            max_y: 200.0,
        };
        st.overlay_centers = vec![[50.0, 50.0, 30.0, 30.0]];
        let oo = overlay_39d20(&v, &g, &ws, &mut st).expect("overlay label");
        assert!(oo.overlay);
        assert!((oo.scale - 1.5).abs() < 1e-9);
        assert_eq!(oo.center_x, 40.0);
        assert_eq!(oo.center_y, 50.0);
        assert!(st.label_cache.marker);

        // Scale path can be forced off when scale_h <= 1.001 and overlay false.
        let mut g_low = g;
        g_low.split_active = false;
        let mut st_low = st.clone();
        let mut ws_low = ws_720();
        ws_low.scale_h = 1.0;
        st_low.line_bbox = LineBboxCache::default();
        assert!(overlay_39d20(&v, &g_low, &ws_low, &mut st_low).is_none());
    }

    #[test]
    fn clip_3b160_clips_and_remaps_uv() {
        let mut v = quad(0.0, 0.0, 100.0, 100.0);
        let box_cache = BoxCache {
            valid: true,
            frame: 1,
            min_x: 25.0,
            max_x: 75.0,
            min_y: 10.0,
            max_y: 90.0,
        };
        assert!(clip_3b160(&mut v, &box_cache, 1));
        assert_eq!(v[0].x, 25.0);
        assert_eq!(v[0].y, 10.0);
        assert_eq!(v[1].x, 75.0);
        assert_eq!(v[1].y, 10.0);
        assert_eq!(v[2].x, 75.0);
        assert_eq!(v[2].y, 90.0);
        assert_eq!(v[3].x, 25.0);
        assert_eq!(v[3].y, 90.0);
        assert_close(v[0].u, 0.25, 1e-6);
        assert_close(v[0].v, 0.1, 1e-6);
        assert_close(v[2].u, 0.75, 1e-6);
        assert_close(v[2].v, 0.9, 1e-6);

        // Empty intersection -> false (core skips draw).
        let mut v2 = quad(0.0, 0.0, 100.0, 100.0);
        let empty = BoxCache {
            valid: true,
            frame: 1,
            min_x: 200.0,
            max_x: 300.0,
            min_y: 0.0,
            max_y: 100.0,
        };
        assert!(!clip_3b160(&mut v2, &empty, 1));

        // Inactive/stale cache -> true unchanged.
        let mut v3 = quad(0.0, 0.0, 100.0, 100.0);
        assert!(clip_3b160(&mut v3, &box_cache, 2));
        assert_eq!(v3, quad(0.0, 0.0, 100.0, 100.0));

        // Rotated/non-axis-aligned quad is rejected without modification.
        let mut rotated = [
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(100.0, 10.0, 0.5, 1.0, 1.0, 0.0),
            GeomVertex::new(90.0, 100.0, 0.5, 1.0, 1.0, 1.0),
            GeomVertex::new(10.0, 90.0, 0.5, 1.0, 0.0, 1.0),
        ];
        let before = rotated;
        assert!(clip_3b160(&mut rotated, &box_cache, 1));
        assert_eq!(rotated, before);
    }

    #[test]
    fn overlay_3a560_grid_rewrite_and_scale() {
        let g = gate();
        let ws = ws_720();
        let v = quad(0.0, 0.0, 32.0, 32.0);
        // Caller 0x455023 is in the 0x3A500 table; texture slot 32x32.
        let res = overlay_3a560(&v, 0x4550_23, &g, &ws).expect("3a560");
        assert_eq!(res.grid_x0, 0.0);
        assert_eq!(res.grid_y0, 0.0);
        assert_eq!(res.grid_x1, 32.0);
        assert_eq!(res.grid_y1, 32.0);
        assert_eq!(res.size_x, 32.0);
        assert_eq!(res.size_y, 32.0);
        assert_eq!(res.center_x, 7.0);
        assert_eq!(res.center_y, 1.0);
        assert!((res.scale - 1.5).abs() < 1e-9);
        // Grid vertices are the [0,32]^2 corners with u/v 0/1.
        assert_eq!(res.grid_vertices, v);
        assert_close(res.vertices[0].x, -3.5, 1e-5);
        assert_close(res.vertices[0].y, -0.5, 1e-5);
        assert_close(res.vertices[1].x, 44.5, 1e-5);
        assert_close(res.vertices[2].y, 47.5, 1e-5);

        // 0x4D155F is explicitly excluded by 0x3A560.
        assert!(overlay_3a560(&v, CALLER_DRAWQUAD_HUD, &g, &ws).is_none());
        // Non-special caller.
        assert!(overlay_3a560(&v, 0x4000_00, &g, &ws).is_none());
        // Texture slot not 32x32.
        let mut g256 = g;
        g256.texture_w = 256;
        g256.texture_h = 256;
        assert!(overlay_3a560(&v, 0x4550_23, &g256, &ws).is_none());
        // 4:3 logical mode fails sub_100299A0.
        let mut g43 = g;
        g43.logical_w = 640;
        g43.logical_h = 480;
        assert!(overlay_3a560(&v, 0x4550_23, &g43, &ws).is_none());
        // Movie-canvas flag blocks the branch.
        let mut g_movie = g;
        g_movie.movie_canvas = true;
        assert!(overlay_3a560(&v, 0x4550_23, &g_movie, &ws).is_none());
        // rhw <= 1e-6 / non-finite rejected.
        let mut bad = v;
        bad[0].rhw = 0.0;
        assert!(overlay_3a560(&bad, 0x4550_23, &g, &ws).is_none());
        let mut nan = v;
        nan[1].u = f32::NAN;
        assert!(overlay_3a560(&nan, 0x4550_23, &g, &ws).is_none());

        // Partial UV sub-rect: geo 20x20, UV 0.25..0.75 -> sx=40, sy=40.
        let mut pv = quad(100.0, 200.0, 120.0, 220.0);
        for (i, u) in [0.25f32, 0.75, 0.75, 0.25].iter().enumerate() {
            pv[i].u = *u;
        }
        for (i, vv) in [0.25f32, 0.25, 0.75, 0.75].iter().enumerate() {
            pv[i].v = *vv;
        }
        let pr = overlay_3a560(&pv, 0x4550_23, &g, &ws).expect("partial 3a560");
        assert_eq!(pr.grid_x0, 90.0);
        assert_eq!(pr.grid_y0, 190.0);
        assert_eq!(pr.grid_x1, 130.0);
        assert_eq!(pr.grid_y1, 230.0);
        assert_eq!(pr.center_x, 97.0);
        assert_eq!(pr.center_y, 191.0);
        assert!((pr.scale - 1.2).abs() < 1e-9);

        // Reversed vertex ordering swaps corners per 0x1003B640.
        let mut rev = v;
        rev.swap(0, 1);
        let rr = overlay_3a560(&rev, 0x4550_23, &g, &ws).expect("reversed order");
        // a2.x < a1.x => a1 gets x1 (32), a2 gets x0 (0)
        assert_eq!(rr.grid_vertices[0].x, 32.0);
        assert_eq!(rr.grid_vertices[1].x, 0.0);
        assert_eq!(rr.grid_vertices[0].u, 1.0);
        assert_eq!(rr.grid_vertices[1].u, 0.0);

        // Scale <= 1.001 -> returns false (None).
        let mut ws_low = ws_720();
        ws_low.scale_h = 1.0;
        assert!(overlay_3a560(&v, 0x4550_23, &g, &ws_low).is_none());
    }

    #[test]
    fn overlay_3abd0_edge_cursor_and_scale() {
        let g = gate();
        let ws = ws_720();
        let tri = [
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(30.0, 0.0, 0.5, 1.0, 0.75, 0.0),
            GeomVertex::new(0.0, 30.0, 0.5, 1.0, 0.0, 0.75),
        ];
        // geo 30x30 / UV .75 -> sx=sy=40; scale=1.5*32/40=1.2; centre=(7,1).
        let res = overlay_3abd0(&tri, CALLER_TRIFAN_TRIG, &g, &ws).expect("3abd0");
        assert_eq!(res.center_x, 7.0);
        assert_eq!(res.center_y, 1.0);
        assert!((res.scale - 1.2).abs() < 1e-9);
        assert_close(res.vertices[0].x, -1.4, 1e-5);
        assert_close(res.vertices[0].y, -0.2, 1e-5);
        assert_close(res.vertices[1].x, (30.0 - 7.0) * 1.2 + 7.0, 1e-4);

        // Not touching an edge -> rejected.
        let inside = [
            GeomVertex::new(100.0, 100.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(130.0, 100.0, 0.5, 1.0, 0.75, 0.0),
            GeomVertex::new(100.0, 130.0, 0.5, 1.0, 0.0, 0.75),
        ];
        assert!(overlay_3abd0(&inside, CALLER_TRIFAN_TRIG, &g, &ws).is_none());

        // Excluded callers 0x455023/0x45567E and non-special caller.
        assert!(overlay_3abd0(&tri, 0x4550_23, &g, &ws).is_none());
        assert!(overlay_3abd0(&tri, 0x4556_7E, &g, &ws).is_none());
        assert!(overlay_3abd0(&tri, 0x4000_00, &g, &ws).is_none());
        // Cursor too far.
        let mut g_far = g;
        g_far.cursor_x = 500;
        assert!(overlay_3abd0(&tri, CALLER_TRIFAN_TRIG, &g_far, &ws).is_none());
        // Native cursor gate.
        let mut g_nocursor = g;
        g_nocursor.cursor_valid = false;
        assert!(overlay_3abd0(&tri, CALLER_TRIFAN_TRIG, &g_nocursor, &ws).is_none());
        // UV span < 0.005 / rhw outside range / size outside 24..40.
        let mut tiny_uv = tri;
        tiny_uv[1].u = 0.001;
        tiny_uv[2].v = 0.001;
        assert!(overlay_3abd0(&tiny_uv, CALLER_TRIFAN_TRIG, &g, &ws).is_none());
        let mut bad_rhw = tri;
        bad_rhw[0].rhw = 0.9;
        assert!(overlay_3abd0(&bad_rhw, CALLER_TRIFAN_TRIG, &g, &ws).is_none());
        let small = [
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(15.0, 0.0, 0.5, 1.0, 0.75, 0.0),
            GeomVertex::new(0.0, 15.0, 0.5, 1.0, 0.0, 0.75),
        ];
        assert!(overlay_3abd0(&small, CALLER_TRIFAN_TRIG, &g, &ws).is_none());
        // 4:3 logical mode fails sub_100299A0.
        let mut g43 = g;
        g43.logical_w = 640;
        g43.logical_h = 480;
        assert!(overlay_3abd0(&tri, CALLER_TRIFAN_TRIG, &g43, &ws).is_none());
        // |scale - 1| <= 0.001 returns false.
        let mut ws_one = ws_720();
        ws_one.scale_h = 1.25; // 1.25*32/40 = 1.0
        assert!(overlay_3abd0(&tri, CALLER_TRIFAN_TRIG, &g, &ws_one).is_none());
    }

    #[test]
    fn line_width_and_bbox_helpers() {
        assert!(is_line_special(CALLER_LINE_STRIP_1, true, 1.5));
        assert!(is_line_special(CALLER_LINE_MESH_TACH, true, 1.5));
        assert!(!is_line_special(CALLER_LINE_STRIP_1, false, 1.5));
        assert!(!is_line_special(CALLER_LINE_STRIP_1, true, 1.0));
        assert!(!is_line_special(CALLER_LINE_STRIP_1, true, 1.001));
        assert!(!is_line_special(CALLER_DRAWQUAD_HUD, true, 1.5));
        assert_eq!(line_special_scale(CALLER_LINE_STRIP_1, true, 1.5), 1.5);
        assert_eq!(line_special_scale(CALLER_LINE_STRIP_1, true, 1.0005), 1.0);

        let yellow = 0xFF00_FF00;
        assert!(is_line_yellow_caller(
            CALLER_DRAWLINE_YELLOW_1,
            yellow,
            yellow,
            true,
            1.5
        ));
        assert!(is_line_yellow_caller(
            CALLER_DRAWLINE_YELLOW_2,
            yellow | 0xFF00_0000,
            yellow | 0xFF00_0000,
            true,
            1.5
        ));
        assert!(!is_line_yellow_caller(
            CALLER_DRAWLINE_YELLOW_1,
            yellow,
            0xFFFF0000,
            true,
            1.5
        ));
        assert!(!is_line_yellow_caller(0x4550_23, yellow, yellow, true, 1.5));
        assert_eq!(
            drawline_width_381e0(1.0, CALLER_DRAWLINE_YELLOW_1, yellow, yellow, true, 1.5),
            1.5
        );
        assert_eq!(
            drawline_width_381e0(1.0, CALLER_DRAWLINE_YELLOW_1, yellow, yellow, true, 1.0),
            1.0
        );
        assert_eq!(line_strip_width(CALLER_LINE_STRIP_1, true, 1.5), 1.5);
        assert_eq!(line_strip_width(CALLER_LINE_MESH_TACH, true, 1.5), 1.5);
        assert_eq!(line_strip_width(CALLER_LINE_MESH_TACH, true, 1.0005), 1.0);
        assert_eq!(line_strip_width(CALLER_DRAWQUAD_HUD, true, 1.5), 1.0);

        let bbox = LineBboxCache {
            valid: true,
            frame: 7,
            min_x: 0.0,
            max_x: 231.0,
            min_y: 0.0,
            max_y: 1.0,
        };
        assert!(line_bbox_large(&bbox, 7, 1280, 720));
        let mut small = bbox;
        small.max_x = 230.0;
        assert!(!line_bbox_large(&small, 7, 1280, 720));
        let narrow = LineBboxCache {
            valid: true,
            frame: 7,
            min_x: 0.0,
            max_x: 50.0,
            min_y: 0.0,
            max_y: 50.0,
        };
        assert!(!line_bbox_large(&narrow, 7, 0, 0));
        assert!(!line_bbox_large(&bbox, 8, 1280, 720));
    }

    #[test]
    fn line_bbox_38370_merges_same_frame_segments() {
        let verts = vec![
            GeomVertex::new(10.0, 20.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(50.0, 60.0, 0.5, 1.0, 1.0, 1.0),
            GeomVertex::new(30.0, 5.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(70.0, 40.0, 0.5, 1.0, 1.0, 1.0),
        ];
        let indices = [0u32, 1, 2, 3];
        let mut cache = LineBboxCache::default();
        assert!(line_bbox_38370(
            2,
            &verts,
            &indices,
            CALLER_LINE_MESH_TACH,
            true,
            1.5,
            5,
            &mut cache
        ));
        assert!(cache.valid);
        assert_eq!(cache.frame, 5);
        assert_eq!((cache.min_x, cache.max_x), (10.0, 70.0));
        assert_eq!((cache.min_y, cache.max_y), (5.0, 60.0));

        // Same frame expands the existing box instead of replacing it.
        let verts2 = vec![
            GeomVertex::new(0.0, 80.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(5.0, 90.0, 0.5, 1.0, 1.0, 1.0),
        ];
        let idx2 = [0u32, 1];
        assert!(line_bbox_38370(
            1,
            &verts2,
            &idx2,
            CALLER_LINE_MESH_TACH,
            true,
            1.5,
            5,
            &mut cache
        ));
        assert_eq!((cache.min_x, cache.max_x), (0.0, 70.0));
        assert_eq!((cache.min_y, cache.max_y), (5.0, 90.0));

        // Wrong caller / non-finite vertex are ignored.
        let mut unchanged = cache;
        assert!(!line_bbox_38370(
            2,
            &verts,
            &indices,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            5,
            &mut unchanged
        ));
        let mut bad = verts.clone();
        bad[1].x = f32::INFINITY;
        assert!(!line_bbox_38370(
            2,
            &bad,
            &indices,
            CALLER_LINE_MESH_TACH,
            true,
            1.5,
            5,
            &mut unchanged
        ));
        assert_eq!(unchanged, cache);
    }

    #[test]
    fn line_mesh_38820_builds_grid_and_cache() {
        let verts = vec![
            GeomVertex::new(10.0, 20.0, 0.25, 1.0, 0.0, 0.0).with_color(0x11, 0x22),
            GeomVertex::new(110.0, 20.0, 0.75, 1.0, 1.0, 0.0).with_color(0x33, 0x44),
            GeomVertex::new(10.0, 20.0, 0.2, 1.0, 0.0, 0.5).with_color(0x55, 0x66),
            GeomVertex::new(10.0, 70.0, 0.8, 1.0, 0.0, 1.0).with_color(0x77, 0x88),
        ];
        let indices = [0u32, 1, 2, 3];
        let mut state = OverlayState::default();
        let grid = line_mesh_38820(
            2,
            &verts,
            &indices,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            1280,
            720,
            9,
            &mut state,
        )
        .expect("grid");
        // width=100 -> stepX=12, vertical positions start 16: 16..100 (8 lines)
        // height=50 -> stepY=5, horizontal positions start 22.5: 22.5..67.5 (10)
        assert_eq!(grid.lines.len(), 8 + 10);
        assert!(grid.box_written);
        assert!(!grid.used_box_8190);
        assert!(state.box_8158.valid);
        assert_eq!(state.box_8158.frame, 9);
        assert_eq!(
            (
                state.box_8158.min_x,
                state.box_8158.max_x,
                state.box_8158.min_y,
                state.box_8158.max_y
            ),
            (10.0, 110.0, 20.0, 70.0)
        );
        // Vertical line template: top vertex attributes, x=16, y=minY=20.
        let first = grid.lines[0];
        assert_eq!(first[0].x, 16.0);
        assert_eq!(first[0].y, 20.0);
        assert_eq!(first[0].z, 0.2);
        assert_eq!(first[0].color, 0x55);
        assert_eq!(first[0].v, 0.5);
        assert_eq!(first[1].x, 16.0);
        assert_eq!(first[1].y, 70.0);
        assert_eq!(first[1].z, 0.8);
        assert_eq!(first[1].color, 0x77);
        // Horizontal line template: left vertex attributes, x=minX, y=22.5.
        let h0 = grid.lines[8];
        assert_eq!(h0[0].x, 10.0);
        assert_eq!(h0[0].y, 22.5);
        assert_eq!(h0[0].z, 0.25);
        assert_eq!(h0[0].color, 0x11);
        assert_eq!(h0[1].x, 110.0);
        assert_eq!(h0[1].y, 22.5);
        assert_eq!(h0[1].z, 0.75);
        assert_eq!(h0[1].color, 0x33);

        // Canvas-relative background threshold selects box8190.
        let mut state2 = OverlayState::default();
        let grid2 = line_mesh_38820(
            2,
            &verts,
            &indices,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            320,
            240,
            9,
            &mut state2,
        )
        .unwrap();
        assert!(grid2.box_written);
        assert!(grid2.used_box_8190);
        assert!(state2.box_8190.valid);
        assert!(!state2.box_8158.valid);

        // Diagonal segment returns None.
        let diag_verts = vec![
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(30.0, 30.0, 0.5, 1.0, 1.0, 1.0),
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(0.0, 30.0, 0.5, 1.0, 0.0, 1.0),
        ];
        let idx_diag = [0u32, 1, 2, 3];
        let mut st3 = OverlayState::default();
        assert!(line_mesh_38820(
            2,
            &diag_verts,
            &idx_diag,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            1280,
            720,
            1,
            &mut st3
        )
        .is_none());

        // Missing vertical orientation -> None.
        let mut st4 = OverlayState::default();
        assert!(line_mesh_38820(
            1,
            &verts,
            &[0u32, 1],
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            1280,
            720,
            1,
            &mut st4
        )
        .is_none());

        // Wrong caller / count < 2.
        let mut st5 = OverlayState::default();
        assert!(
            line_mesh_38820(2, &verts, &indices, 0x4550_23, true, 1.5, 1280, 720, 1, &mut st5)
                .is_none()
        );
        assert!(line_mesh_38820(
            1,
            &verts,
            &indices,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            1280,
            720,
            1,
            &mut st5
        )
        .is_none());

        // bbox 9x9 -> stepX=1, stepY=0 (truncated) -> retail returns 0.
        let tiny_verts = vec![
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(9.0, 0.0, 0.5, 1.0, 1.0, 0.0),
            GeomVertex::new(0.0, 0.0, 0.5, 1.0, 0.0, 0.0),
            GeomVertex::new(0.0, 9.0, 0.5, 1.0, 0.0, 0.0),
        ];
        let mut st6 = OverlayState::default();
        assert!(line_mesh_38820(
            2,
            &tiny_verts,
            &indices,
            CALLER_LINE_STRIP_1,
            true,
            1.5,
            1280,
            720,
            1,
            &mut st6
        )
        .is_none());
    }
    #[test]
    fn race_hud_fit_area_matches_retail_4x3_centering() {
        // 3840x2160 logical -> centred 4:3 area 2880 wide at x=480.
        assert_eq!(
            race_hud_fit_area(3840, 2160, 3840, 2160),
            Some((480, 0, 2880, 2160))
        );
        // 16:10 logical 1920x1200 -> still centred 4:3 area 1600 wide at x=160.
        assert_eq!(
            race_hud_fit_area(1920, 1200, 1920, 1200),
            Some((160, 0, 1600, 1200))
        );
        // 4:3 and narrower modes do not qualify.
        assert_eq!(race_hud_fit_area(640, 480, 640, 480), None);
        assert_eq!(race_hud_fit_area(1280, 1024, 1280, 1024), None);
        // surface aspect differs from logical: physical rect is fitted first.
        assert_eq!(
            race_hud_fit_area(1920, 1080, 1280, 720),
            Some((240, 0, 1440, 1080))
        );
        assert_eq!(
            race_hud_fit_area(2560, 1080, 1280, 720),
            Some((560, 0, 1440, 1080))
        );
        // zero inputs are rejected.
        assert_eq!(race_hud_fit_area(0, 2160, 3840, 2160), None);
    }
}
