//! F56/F89/F93/F77/F78 runtime glue around the pure `crate::pose` state
//! machine.
//!
//! Retail globals are mirrored in a process-wide `Runtime` and the game
//! object heaps are read through guarded helpers.  Every retail address is
//! documented next to the function that mirrors it (see
//! docs/DRIVER_AUDIT.md sections 2.24/2.25/2.30/2.32/2.33).
//!
//! Deliberate boundaries (documented in docs/DRIVER_AUDIT.md):
//! * 0x1000CB50 (generic pose-ring insert), 0x1000DA90 (instance ring /
//!   transition / global history), 0x1000C620 (4x2144 snapshot table),
//!   0x10011FC0 (instance selection) and 0x10012D10 (projection lens ratio)
//!   are implemented below, together with 0x1000B910/0x1000C000 (unk_1008F920
//!   snapshot build/restore), 0x1000B150/0x1000B540/0x1000B690 (coherent
//!   timestamp smoothing), 0x1000C5D0 (type-19 cache clear), 0x10013560
//!   (early pose refresh) and 0x1000CF10's unk_110A5180 3448-byte module
//!   snapshot reset/dedup logic.
//! * the default UncappedFPS=0 path keeps the retail hooks installed but all
//!   pose flags are off, so the pose state machine is a strict no-op.
//! * 0x10013080 (module rebuild after a 0x10013560 snapshot reset) is
//!   implemented below.  Residual sub-chains are
//!   0x10003CF0/0x100026B0/0x10002500 telemetry, 0x10018760/0x10018990
//!   native refresh paths (disabled in the final configuration), and the
//!   0x661A88 module table's 0x1000DA90 clone is approximated in
//!   `update_module_table`.  The 3448-byte module snapshots are filled via
//!   `module_snapshot_for_object` (0x10015C50) and the 0x10016BF0/0x10016670
//!   tables live in `pose_vehicle`.

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::pose::{
    self, CanonicalTickState, CentralPoseEntry, CentralPoseSource, CentralPoseTable,
    PauseCameraCache, PausePoseSample, Pose12, PoseHistory, PostContextInput, SimTimestampState,
    Timeline,
};

// nfs4.exe image base / global virtual addresses used by the retail driver.
const IMAGE_BASE: usize = 0x0040_0000;
const GAME_SIM_TICK: usize = 0x853B5C;
const GAME_GLOBAL_8290A0: usize = 0x8290A0;
const GAME_GLOBAL_7C4BEC: usize = 0x7C4BEC;
const GAME_GLOBAL_828FEC: usize = 0x828FEC;
const GAME_CONTEXT: usize = 0x828FE8;
const GAME_PROJECTION_H: usize = 0x5B0950;
const GAME_PROJECTION_V: usize = 0x5B0954;
const GAME_SLOT_CACHE: usize = 0x66183C;

const MODULE_SLOT_COUNT: usize = 16;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(out: *mut i64) -> i32;
    fn QueryPerformanceFrequency(out: *mut i64) -> i32;
}

fn query_counter() -> Option<i64> {
    #[cfg(windows)]
    unsafe {
        let mut v = 0i64;
        if QueryPerformanceCounter(&mut v) != 0 && v > 0 {
            return Some(v);
        }
    }
    None
}

fn query_frequency() -> Option<i64> {
    #[cfg(windows)]
    unsafe {
        let mut v = 0i64;
        if QueryPerformanceFrequency(&mut v) != 0 && v > 0 {
            return Some(v);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Guarded game memory access.
// ---------------------------------------------------------------------------

fn game_loaded() -> bool {
    #[cfg(all(windows, target_arch = "x86"))]
    {
        crate::patches::game_loaded()
    }
    #[cfg(not(all(windows, target_arch = "x86")))]
    {
        false
    }
}

fn game_module_base() -> usize {
    #[cfg(all(windows, target_arch = "x86"))]
    {
        crate::patches::game_module_base()
    }
    #[cfg(not(all(windows, target_arch = "x86")))]
    {
        0
    }
}

fn game_va(va: usize) -> Option<usize> {
    let base = game_module_base();
    if base == 0 {
        return None;
    }
    Some(base + va - IMAGE_BASE)
}

fn read_u32_at(addr: usize) -> Option<u32> {
    if !game_loaded() || addr < 0x10000 {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const u32) })
}

fn read_f32_at(addr: usize) -> Option<f32> {
    if !game_loaded() || addr < 0x10000 {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const f32) })
}

fn read_bytes_at(addr: usize, len: usize) -> Option<Vec<u8>> {
    if !game_loaded() || addr < 0x10000 || len == 0 {
        return None;
    }
    let mut out = vec![0u8; len];
    unsafe {
        std::ptr::copy_nonoverlapping(addr as *const u8, out.as_mut_ptr(), len);
    }
    Some(out)
}

fn write_bytes_at(addr: usize, data: &[u8]) -> bool {
    if !game_loaded() || addr < 0x10000 {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(data.as_ptr(), addr as *mut u8, data.len());
    }
    true
}

fn game_u32(va: usize) -> Option<u32> {
    read_u32_at(game_va(va)?)
}

fn game_f32(va: usize) -> Option<f32> {
    read_f32_at(game_va(va)?)
}

// ---------------------------------------------------------------------------
// Retail object selection (`0x1000C9E0`) and `sub_10001540`.
// ---------------------------------------------------------------------------

fn active_camera() -> Option<(u32, u32)> {
    let mode = game_u32(GAME_GLOBAL_7C4BEC)?;
    let mut slot = game_u32(GAME_GLOBAL_828FEC)? & 1;
    if mode != 1 {
        slot = 0;
    }
    let mut object = game_u32(0x661950 + 4 * slot as usize)?;
    let secondary = game_u32(0x661958 + 4 * slot as usize)?;
    if secondary != 0 {
        object = secondary;
    }
    if object == 0 {
        return None;
    }
    let mut pose_type = read_u32_at(object as usize)?;
    if pose_type > 0x1F {
        return None;
    }
    if secondary == 0 && pose_type == 19 {
        let link = game_u32(0x660E88 + 4 * slot as usize)?;
        if link == 0 {
            return None;
        }
        let link_type = read_u32_at(link as usize + 368)?;
        if link_type > 0x1F {
            return None;
        }
        object = game_u32(0x660DF0 + 8 * link_type as usize + 4 * slot as usize)?;
        if object == 0 {
            return None;
        }
        pose_type = read_u32_at(object as usize)?;
        if pose_type > 0x1F {
            return None;
        }
    }
    Some((object, pose_type))
}

/// `0x1000B7B0(nullptr)`: current primary camera object type == 19.
fn current_is_type19() -> bool {
    let Some(mode) = game_u32(GAME_GLOBAL_7C4BEC) else {
        return false;
    };
    let Some(mut slot) = game_u32(GAME_GLOBAL_828FEC) else {
        return false;
    };
    slot &= 1;
    if mode != 1 {
        slot = 0;
    }
    let Some(object) = game_u32(0x661950 + 4 * slot as usize) else {
        return false;
    };
    if object == 0 {
        return false;
    }
    read_u32_at(object as usize) == Some(19)
}

/// `sub_10001540`: the two state bytes compared by `0x1000A880` are
/// `(MEMORY[0x8290A0] == 2)` and `(MEMORY[0x7C4BEC] > 1)`.
fn game_state_bytes() -> (u8, u8) {
    let first = (game_u32(GAME_GLOBAL_8290A0) == Some(2)) as u8;
    let second = (game_u32(GAME_GLOBAL_7C4BEC).unwrap_or(0) > 1) as u8;
    (first, second)
}

fn gameplay_mode_2() -> bool {
    game_u32(GAME_GLOBAL_8290A0) == Some(2)
}

// ---------------------------------------------------------------------------
// Runtime state.
// ---------------------------------------------------------------------------

/// `unk_10090200` instance snapshot: PoseHistory (2112) + type u32 at
/// +2112 (0x840) + timestamp u64 at +2120 (0x848); 2128 bytes per entry.
#[repr(C)]
#[derive(Clone, Default)]
struct InstanceSnapshot {
    history: PoseHistory,
    pose_type: u32,
    timestamp: u64,
}

/// `unk_1008CF70` snapshot slot (2144 bytes): PoseHistory plus metadata
/// used by `0x1000C620`.
#[repr(C)]
#[derive(Clone)]
struct SnapshotEntry {
    history: PoseHistory,
    /// `+0x840` (v14[528]): base/link object pointer used by `0x10013560`.
    base_object: u32,
    /// `+0x844` (v14[529]): secondary object pointer (`v55`).
    secondary_object: u32,
    /// `+0x848` (v14[530]): snapshot pose type (v59); template `-1`.
    pose_type: u32,
    /// `+0x84C`: upper dword of `v6[265]`.
    pad_84c: u32,
    /// `+0x850`: `*((_QWORD*)v3 + 266)`, written from `qword_110CF778`.
    timestamp: u64,
    /// `+0x858`: `*((_DWORD*)v3 + 534)`, written from the primary object.
    object: u32,
    /// `+0x85C`: trailing padding to reach the 2144-byte retail stride.
    pad: [u8; 4],
}

impl Default for SnapshotEntry {
    fn default() -> Self {
        Self {
            history: PoseHistory::new(),
            base_object: 0,
            secondary_object: 0,
            pose_type: 0,
            pad_84c: 0,
            timestamp: 0,
            object: 0,
            pad: [0; 4],
        }
    }
}

/// Template used by `0x1000C620` when clearing a snapshot entry: identical to
/// the retail 2144-byte stack template, whose only non-zero field is the
/// `0x848` sentinel `-1`.
fn snapshot_template() -> SnapshotEntry {
    SnapshotEntry {
        pose_type: 0xFFFF_FFFF,
        ..SnapshotEntry::default()
    }
}

/// `unk_1008F920` snapshot (2144 bytes): 2112-byte PoseHistory plus the
/// metadata block written by `0x1000B910` and consumed by `0x1000C000`.
#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
struct Snapshot920 {
    history: PoseHistory,
    /// `+0x840` (dword_10090160): module object stored in the snapshot.
    object: u32,
    /// `+0x844`: padding (zeroed by the template).
    pad_844: u32,
    /// `+0x848` / `+0x84C` (dword_10090168/6C): module last timestamp.
    timestamp_lo: u32,
    timestamp_hi: u32,
    /// `+0x850` (dword_10090170): history type; template `-1`.
    type_tag: u32,
    /// `+0x854` (dword_10090174): extracted auxiliary field value.
    aux_value: u32,
    /// `+0x858` (dword_10090178): offset of the extracted auxiliary field.
    aux_offset: u32,
    /// `+0x85C` (byte_1009017C): snapshot valid flag.
    valid: u8,
    /// `+0x85D` (byte_1009017D): auxiliary value valid.
    aux_valid: u8,
    /// `+0x85E` (byte_1009017E): object key came from `source_ptr`.
    source_from_field8: u8,
    pad_85f: u8,
}

impl Default for Snapshot920 {
    fn default() -> Self {
        Self {
            history: PoseHistory::new(),
            object: 0,
            pad_844: 0,
            timestamp_lo: 0,
            timestamp_hi: 0,
            type_tag: 0xFFFF_FFFF,
            aux_value: 0,
            aux_offset: 0,
            valid: 0,
            aux_valid: 0,
            source_from_field8: 0,
            pad_85f: 0,
        }
    }
}

/// 24-byte state block smoothed by `0x1000B150` (`qword_11098288/90/98` or
/// the pause-camera cache `filter_state` at `0x110CF740`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct B150State {
    qpc: i64,
    timestamp: i64,
    offset: f64,
}

/// 16-byte state returned by `0x10001540`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct State1540 {
    byte0: u8,
    dword1: i32,
    dword2: i32,
    byte12: u8,
    byte13: u8,
}

impl State1540 {
    fn to_bytes(&self) -> [u8; 16] {
        let mut bytes = [0u8; 16];
        bytes[0] = self.byte0;
        bytes[4..8].copy_from_slice(&self.dword1.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.dword2.to_le_bytes());
        bytes[12] = self.byte12;
        bytes[13] = self.byte13;
        bytes
    }
}

#[derive(Clone)]
struct Runtime {
    central: CentralPoseTable,
    global_history: PoseHistory,
    instances: Vec<InstanceSnapshot>,
    instance_count: u32,
    snapshots: Vec<SnapshotEntry>,
    last_aux_valid: bool,
    last_aux_value: u32,
    camera_tracking_385e: bool,
    qword_986c8: i64,
    module_slots: Vec<PoseHistory>,
    module_active: [bool; MODULE_SLOT_COUNT],
    module_object: [u32; MODULE_SLOT_COUNT],
    module_pending: [u8; MODULE_SLOT_COUNT],
    module_direct: [u8; MODULE_SLOT_COUNT],
    /// Module slot `+205` "seen in this 0x1000DA90 module table pass".
    module_seen: [u8; MODULE_SLOT_COUNT],
    /// Module slot `+284` (0x11C) auxiliary-valid flag.
    module_aux_valid: [u8; MODULE_SLOT_COUNT],
    /// Module slot `+260` / `+268` (previous aux pair).
    module_aux_prev0: [u32; MODULE_SLOT_COUNT],
    module_aux_prev1: [u32; MODULE_SLOT_COUNT],
    /// Module slot `+264` / `+272` (current aux pair, passed to 0x1000CB50).
    module_aux_cur0: [u32; MODULE_SLOT_COUNT],
    module_aux_cur1: [u32; MODULE_SLOT_COUNT],
    /// Module slot `+288` / `+292` (object code last seen by `0x1000CF10`).
    module_code: [u32; MODULE_SLOT_COUNT],
    module_code_valid: [u8; MODULE_SLOT_COUNT],
    /// `unk_110A5180`: 16 × 3448-byte module snapshots (updated by
    /// `0x1000CF10`, read by `0x10015C50`/`0x10016290`).
    module_snapshots: Vec<[u8; 3448]>,
    /// `unk_1008F920` snapshot (built by `0x1000B910`, restored by
    /// `0x1000C000`).
    snapshot_920: Snapshot920,
    /// `0x1000B540` smoothing state (`qword_11098288/90/98`) and its last
    /// input state (`xmmword_1008F108`, `byte_110A5179`).
    b540_state: B150State,
    b540_last_state: [u8; 16],
    b540_seen: bool,
    pause_cache: PauseCameraCache,
    timeline: Timeline,
    canonical: CanonicalTickState,
    sim_state: SimTimestampState,
    state_snapshot_valid: bool,
    state_snapshot: (u8, u8),
    frequency: i64,
    last_boundary_qpc: i64,
    tracking_installed: bool,
    camera_tracking_armed: bool,
    simulation_timing_enabled: bool,
    central_sampling_enabled: bool,
    camera_interpolation_enabled: bool,
    coherent_render_interpolation: bool,
    vehicle_render_local_interpolation: bool,
    /// `byte_110990FF` (tire-spray timing hook installed).
    tire_spray_enabled: bool,
    canonical_visual_timeline: bool,
    /// `byte_110B385F` (PresentationCoherentCamera) final override.
    presentation_coherent_camera: bool,
    /// `dword_100944F0`: type of the cached global history (`-1` initially).
    history_type: u32,
    context_ready: bool,
    context_pose: [f32; 12],
    context_cache_valid: bool,
    context_cache_interpolated: bool,
    context_cache_timestamp: i64,
    context_cache_type: u32,
    /// `byte_110CEB7E`: pose written back on the previous context.
    context_applied: bool,
    /// `byte_110B3884`: visual timeline base valid.
    visual_base_valid: bool,
    /// 104-byte camera cache (`byte_10094488`) fields not covered by the
    /// legacy `context_cache_*` mirrors above.
    cache_valid: bool,
    cache_obj: u32,
    cache_type: u32,
    cache_effective_type: u32,
    cache_timestamp: i64,
    cache_prev_slot: u32,
    cache_prev_value: u32,
    cache_prev_count: u32,
    cache_transition: bool,
    cache_interpolated: bool,
    cache_aux_flag: bool,
    cache_alpha: f64,
    cache_extra: i64,
    cache_pose: [f32; 12],
    visual_ts: i64,
    projection_saved: bool,
    saved_projection_h: f32,
    saved_projection_v: f32,
    /// `byte_110A516C` (THRASH_FRAME_HASH_LOG environment flag; not cleared
    /// by `0x10009BD0`).
    frame_probe_enabled: bool,
    /// `qword_11098468`.
    frame_probe_count: u64,
    /// `xmmword_11098470` (pre-context central branch / LABEL_67 counters).
    w70: [u64; 2],
    /// `xmmword_11098480` (alpha-range and fallback/interp counters).
    w80: [u64; 2],
    /// `xmmword_11098490` (0x10013560/0x10014210 mode-0 vs mode-1 write
    /// counters).
    w90: [u64; 2],
    /// `xmmword_110984A0` (pose-hash changes / 0x100177E0 count).
    wa0: [u64; 2],
    /// First 92 bytes (23 dwords) of the last 0x10012030-expanded pose
    /// (`xmmword_110B3918` cache).
    pose_hash: [u32; 23],
    /// `byte_11098330`.
    pose_hash_valid: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            central: CentralPoseTable::new(),
            global_history: PoseHistory::new(),
            instances: vec![InstanceSnapshot::default(); 8],
            instance_count: 0,
            snapshots: vec![SnapshotEntry::default(); 4],
            last_aux_valid: false,
            last_aux_value: 0,
            camera_tracking_385e: false,
            qword_986c8: 0,
            module_slots: vec![PoseHistory::new(); MODULE_SLOT_COUNT],
            module_active: [false; MODULE_SLOT_COUNT],
            module_object: [0; MODULE_SLOT_COUNT],
            module_pending: [0; MODULE_SLOT_COUNT],
            module_direct: [0; MODULE_SLOT_COUNT],
            module_seen: [0; MODULE_SLOT_COUNT],
            module_aux_valid: [0; MODULE_SLOT_COUNT],
            module_aux_prev0: [0; MODULE_SLOT_COUNT],
            module_aux_prev1: [0; MODULE_SLOT_COUNT],
            module_aux_cur0: [0; MODULE_SLOT_COUNT],
            module_aux_cur1: [0; MODULE_SLOT_COUNT],
            module_code: [0; MODULE_SLOT_COUNT],
            module_code_valid: [0; MODULE_SLOT_COUNT],
            module_snapshots: vec![[0u8; 3448]; MODULE_SLOT_COUNT],
            snapshot_920: Snapshot920::default(),
            b540_state: B150State::default(),
            b540_last_state: [0; 16],
            b540_seen: false,
            pause_cache: PauseCameraCache::default(),
            timeline: Timeline::default(),
            canonical: CanonicalTickState::default(),
            sim_state: SimTimestampState::default(),
            state_snapshot_valid: false,
            state_snapshot: (0, 0),
            frequency: 0,
            last_boundary_qpc: 0,
            tracking_installed: false,
            camera_tracking_armed: false,
            simulation_timing_enabled: false,
            central_sampling_enabled: false,
            camera_interpolation_enabled: false,
            coherent_render_interpolation: false,
            vehicle_render_local_interpolation: false,
            tire_spray_enabled: false,
            canonical_visual_timeline: false,
            presentation_coherent_camera: false,
            history_type: 0xFFFF_FFFF,
            context_ready: false,
            context_pose: [0.0; 12],
            context_cache_valid: false,
            context_cache_interpolated: false,
            context_cache_timestamp: 0,
            context_cache_type: 0,
            context_applied: false,
            visual_base_valid: false,
            cache_valid: false,
            cache_obj: 0,
            // 0x10009BD0 initializes the 104-byte cache template with
            // dword_10094490 = dword_10094494 = -1.
            cache_type: 0xFFFF_FFFF,
            cache_effective_type: 0xFFFF_FFFF,
            cache_timestamp: 0,
            cache_prev_slot: 0,
            cache_prev_value: 0,
            cache_prev_count: 0,
            cache_transition: false,
            cache_interpolated: false,
            cache_aux_flag: false,
            cache_alpha: 0.0,
            cache_extra: 0,
            cache_pose: [0.0; 12],
            visual_ts: 0,
            projection_saved: false,
            saved_projection_h: 0.0,
            saved_projection_v: 0.0,
            frame_probe_enabled: false,
            frame_probe_count: 0,
            w70: [0; 2],
            w80: [0; 2],
            w90: [0; 2],
            wa0: [0; 2],
            pose_hash: [0; 23],
            pose_hash_valid: false,
        }
    }
}

/// Frame-probe globals (`byte_110A516C`, `qword_11098468`, the four
/// 16-byte counters and `xmmword_110B3918`/`byte_11098330`).  Retail
/// `0x10009BD0` does not clear any of them, so state resets preserve them.
#[derive(Clone, Copy, Default)]
struct FrameProbeState {
    enabled: bool,
    count: u64,
    w70: [u64; 2],
    w80: [u64; 2],
    w90: [u64; 2],
    wa0: [u64; 2],
    hash: [u32; 23],
    hash_valid: bool,
}

impl FrameProbeState {
    fn take(rt: &Runtime) -> Self {
        Self {
            enabled: rt.frame_probe_enabled,
            count: rt.frame_probe_count,
            w70: rt.w70,
            w80: rt.w80,
            w90: rt.w90,
            wa0: rt.wa0,
            hash: rt.pose_hash,
            hash_valid: rt.pose_hash_valid,
        }
    }

    fn restore(self, rt: &mut Runtime) {
        rt.frame_probe_enabled = self.enabled;
        rt.frame_probe_count = self.count;
        rt.w70 = self.w70;
        rt.w80 = self.w80;
        rt.w90 = self.w90;
        rt.wa0 = self.wa0;
        rt.pose_hash = self.hash;
        rt.pose_hash_valid = self.hash_valid;
    }
}

static RUNTIME: OnceLock<Mutex<Runtime>> = OnceLock::new();

fn lock() -> MutexGuard<'static, Runtime> {
    RUNTIME
        .get_or_init(|| Mutex::new(Runtime::default()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn ensure_frequency(rt: &mut Runtime) -> Option<i64> {
    if rt.frequency <= 0 {
        rt.frequency = query_frequency()?;
    }
    if rt.frequency > 0 {
        Some(rt.frequency)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Public lifecycle / flag setters.
// ---------------------------------------------------------------------------

/// `0x1001B4A0` final config + `0x10009BD0` full reset.  Hook-install state
/// (byte_110990FD / byte_110B3885) is preserved until the installer updates it.
pub fn init() {
    let uncapped = crate::uncapped_fps();
    let mut rt = lock();
    let frequency = rt.frequency;
    let tracking_installed = rt.tracking_installed;
    let camera_tracking_armed = rt.camera_tracking_armed;
    let probe = FrameProbeState::take(&rt);
    *rt = Runtime::default();
    rt.frequency = frequency;
    rt.tracking_installed = tracking_installed;
    rt.camera_tracking_armed = camera_tracking_armed;
    probe.restore(&mut rt);
    end_statements(&mut rt, uncapped);
    crate::pose_vehicle::reset();
}

fn end_statements(rt: &mut Runtime, uncapped: bool) {
    // Final override block of `0x1001B4A0` (lines 520-541).
    rt.camera_interpolation_enabled = uncapped; // byte_110984B4
    rt.central_sampling_enabled = uncapped; // byte_110A5178
    rt.coherent_render_interpolation = uncapped; // byte_110B3887
    rt.vehicle_render_local_interpolation = uncapped; // byte_110A5147
    rt.simulation_timing_enabled = uncapped; // byte_110990E6
    rt.canonical_visual_timeline = uncapped; // byte_11098284
    rt.presentation_coherent_camera = uncapped; // byte_110B385F
    rt.timeline.coherent_render_interpolation = uncapped;
    rt.timeline.simulation_timing = uncapped;
    rt.timeline.vehicle_render_local_interpolation = uncapped;
    rt.timeline.frequency = rt.frequency;
}

pub fn set_tracking_installed(value: bool) {
    lock().tracking_installed = value;
}

pub fn set_camera_tracking_armed(value: bool) {
    lock().camera_tracking_armed = value;
}

pub fn set_simulation_timing_enabled(value: bool) {
    let mut rt = lock();
    rt.simulation_timing_enabled = value;
    rt.timeline.simulation_timing = value;
}

pub fn set_central_sampling_enabled(value: bool) {
    lock().central_sampling_enabled = value;
}

pub fn set_coherent_render_interpolation(value: bool) {
    let mut rt = lock();
    rt.coherent_render_interpolation = value;
    rt.timeline.coherent_render_interpolation = value;
}

pub fn set_vehicle_render_local_interpolation(value: bool) {
    let mut rt = lock();
    rt.vehicle_render_local_interpolation = value;
    rt.timeline.vehicle_render_local_interpolation = value;
}

/// `byte_110990FF` (0x1001B4A0 tire-spray timing hook installed).
pub fn set_tire_spray_enabled(value: bool) {
    lock().tire_spray_enabled = value;
}

pub fn tire_spray_enabled() -> bool {
    lock().tire_spray_enabled
}

pub fn set_canonical_visual_timeline(value: bool) {
    lock().canonical_visual_timeline = value;
}

// ---------------------------------------------------------------------------
// THRASH_FRAME_HASH_LOG diagnostics (byte_110A516C / 0x10012280).
// ---------------------------------------------------------------------------

/// Snapshot of the retail frame-probe globals for `NFS4_GetFrameProbeStats`
/// (`0x10012280`): `qword_11098468` and the four 16-byte blocks
/// `xmmword_11098470/80/90/A0`, each split into two little-endian u64 words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameProbeSnapshot {
    /// `byte_110A516C` (`THRASH_FRAME_HASH_LOG`).
    pub enabled: bool,
    /// `qword_11098468`.
    pub count: u64,
    /// `xmmword_11098470` (low u64 = active-camera central branch counter,
    /// high u64 = LABEL_67 pose-production counter).
    pub w70: [u64; 2],
    /// `xmmword_11098480` (low u64 = alpha in (0.0001,0.9999), high u64 =
    /// fallback/interp counter).
    pub w80: [u64; 2],
    /// `xmmword_11098490` (low u64 = mode-0 writes, high u64 = mode-1
    /// writes).
    pub w90: [u64; 2],
    /// `xmmword_110984A0` (low u64 = 92-byte pose-hash changes, high u64 =
    /// 0x100177E0 calls).
    pub wa0: [u64; 2],
}

/// Mirror `byte_110A516C` (`THRASH_FRAME_HASH_LOG != 0`).
pub fn set_frame_probe_enabled(value: bool) {
    lock().frame_probe_enabled = value;
}

/// Query `byte_110A516C`.
pub fn frame_probe_enabled() -> bool {
    lock().frame_probe_enabled
}

/// Snapshot all frame-probe counters for `NFS4_GetFrameProbeStats`.
pub fn frame_probe_snapshot() -> FrameProbeSnapshot {
    let rt = lock();
    FrameProbeSnapshot {
        enabled: rt.frame_probe_enabled,
        count: rt.frame_probe_count,
        w70: rt.w70,
        w80: rt.w80,
        w90: rt.w90,
        wa0: rt.wa0,
    }
}

/// `0x100177E0` success path: `++*((QWORD*)&xmmword_110984A0 + 1)`.
pub(crate) fn frame_probe_note_177e0() {
    let mut rt = lock();
    if rt.frame_probe_enabled {
        rt.wa0[1] = rt.wa0[1].wrapping_add(1);
    }
}

/// `0x1000DA90`: `++qword_11098468` after the active camera/central pose was
/// resolved.
fn frame_probe_note_pose_history(rt: &mut Runtime) {
    if rt.frame_probe_enabled {
        rt.frame_probe_count = rt.frame_probe_count.wrapping_add(1);
    }
}

/// `0x10018DA0` LABEL_67: count a produced pose and, when enabled, the
/// alpha-in-range counter `w80[0]` for `(0.0001, 0.9999)`.
fn frame_probe_note_activated(rt: &mut Runtime, alpha: f64) {
    if !rt.frame_probe_enabled {
        return;
    }
    rt.w70[1] = rt.w70[1].wrapping_add(1);
    if alpha > 0.0001 && alpha < 0.9999 {
        rt.w80[0] = rt.w80[0].wrapping_add(1);
    }
}

/// `0x10018DA0` LABEL_95: fallback/interpolation counter `w80[1]`.
fn frame_probe_note_fallback(rt: &mut Runtime) {
    if rt.frame_probe_enabled {
        rt.w80[1] = rt.w80[1].wrapping_add(1);
    }
}

/// First 92 bytes (23 dwords) of the 96-byte `0x10012030` expansion.
fn expanded_pose_hash(expanded: &[f32; 24]) -> [u32; 23] {
    let mut hash = [0u32; 23];
    for (i, slot) in hash.iter_mut().enumerate() {
        *slot = expanded[i].to_bits();
    }
    hash
}

/// `0x10013560` / `0x10014210` probe block after a successful 0x10012030
/// writeback: mode != 0 increments `w90[1]`; mode == 0 increments `w90[0]`,
/// compares the first 92 bytes of the expanded pose against
/// `xmmword_110B3918` when valid (incrementing `wa0[0]` on a difference), and
/// stores the new 92 bytes + valid flag (`byte_11098330 = 1`).
fn frame_probe_observe_written_pose(rt: &mut Runtime, mode: u32, expanded: &[f32; 24]) {
    if !rt.frame_probe_enabled {
        return;
    }
    if mode != 0 {
        rt.w90[1] = rt.w90[1].wrapping_add(1);
        return;
    }
    rt.w90[0] = rt.w90[0].wrapping_add(1);
    let hash = expanded_pose_hash(expanded);
    if rt.pose_hash_valid && hash != rt.pose_hash {
        rt.wa0[0] = rt.wa0[0].wrapping_add(1);
    }
    rt.pose_hash = hash;
    rt.pose_hash_valid = true;
}

// ---------------------------------------------------------------------------
// Vehicle-local interpolation hook support (Round 3, 0x10015BE0/0x10015C50).
// ---------------------------------------------------------------------------

fn vehicle_gate_locked(rt: &Runtime) -> bool {
    rt.vehicle_render_local_interpolation
        && rt.simulation_timing_enabled
        && rt.central_sampling_enabled
        && rt.visual_ts > 0
        && rt.cache_valid
        // byte_100944AC is `cache_transition` (the 0x10011CB0 sample flag;
        // byte_100944AD / `cache_interpolated` is not required by 0x10015BE0).
        && rt.cache_transition
        && rt.cache_type != 23
        && rt.cache_timestamp == rt.visual_ts
}

/// `0x10015BE0` global gate for the vehicle render-pose hooks.
pub(crate) fn vehicle_hooks_gate() -> bool {
    let rt = lock();
    vehicle_gate_locked(&rt)
}

pub(crate) fn vehicle_hooks_vehicle_enabled() -> bool {
    lock().vehicle_render_local_interpolation
}

pub(crate) fn vehicle_hooks_simulation_enabled() -> bool {
    lock().simulation_timing_enabled
}

pub(crate) fn vehicle_hooks_visual_timestamp() -> i64 {
    lock().visual_ts
}

pub(crate) fn vehicle_hooks_tick_interval() -> i64 {
    let rt = lock();
    pose::tick_interval(
        rt.frequency,
        rt.vehicle_render_local_interpolation,
        gameplay_mode_2(),
    )
}

fn module_slot_locked(rt: &Runtime, object: u32) -> Option<usize> {
    if object == 0 {
        return None;
    }
    for i in 0..MODULE_SLOT_COUNT {
        let slot = &rt.module_slots[i];
        if slot.initialized != 0 && slot.object == object {
            return Some(i);
        }
    }
    None
}

/// `0x1000B780(object)`: return the module slot index for an HMODULE object.
pub(crate) fn module_slot_for_object(object: u32) -> Option<usize> {
    module_slot_locked(&lock(), object)
}

fn snap_rd_u32(snapshot: &[u8; 3448], off: usize) -> Option<u32> {
    let bytes: [u8; 4] = snapshot.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn snap_rd_i64(snapshot: &[u8; 3448], off: usize) -> Option<i64> {
    let bytes: [u8; 8] = snapshot.get(off..off.checked_add(8)?)?.try_into().ok()?;
    Some(i64::from_le_bytes(bytes))
}

fn snap_wr_u32(snapshot: &mut [u8; 3448], off: usize, value: u32) {
    if let Some(dst) = snapshot.get_mut(off..off + 4) {
        dst.copy_from_slice(&value.to_le_bytes());
    }
}

fn snap_wr_i64(snapshot: &mut [u8; 3448], off: usize, value: i64) {
    if let Some(dst) = snapshot.get_mut(off..off + 8) {
        dst.copy_from_slice(&value.to_le_bytes());
    }
}

fn snap_wr_pose(snapshot: &mut [u8; 3448], off: usize, pose: &Pose12) {
    if let Some(dst) = snapshot.get_mut(off..off + 48) {
        for (i, value) in pose.0.iter().enumerate() {
            dst[4 * i..4 * i + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
}

/// Retail `0x10015C50`: return the 3448-byte module snapshot slot for
/// `object`, rebuilding it from the module pose ring and the game object's
/// source pose when absent or stale for the current visual timestamp.
pub(crate) fn module_snapshot_for_object(object: u32) -> Option<usize> {
    use crate::pose_vehicle::snapshot_offsets as so;
    let mut rt = lock();
    if !vehicle_gate_locked(&rt) {
        return None;
    }
    let slot = module_slot_locked(&rt, object)?;
    let module_count = rt.module_slots[slot].pose_count;
    if !(2..=8).contains(&module_count) {
        return None;
    }
    let visual_ts = rt.visual_ts;
    let cached = &rt.module_snapshots[slot];
    if cached[so::VALID] != 0
        && snap_rd_u32(cached, so::OBJECT) == Some(object)
        && snap_rd_i64(cached, so::TIMESTAMP) == Some(visual_ts)
    {
        return Some(slot);
    }
    let tick = pose::tick_interval(
        rt.frequency,
        rt.vehicle_render_local_interpolation,
        gameplay_mode_2(),
    );
    if tick <= 0 {
        return None;
    }
    let query = rt.module_slots[slot].query_pose_window(visual_ts, tick)?;
    let source_bytes = read_bytes_at(object as usize, Pose12::SOURCE_OBJECT_BYTES)?;
    let source_pose = Pose12::from_source_object(&source_bytes)?;
    let transform = crate::pose_vehicle::transform_153a0(&source_pose, &query.pose)?;
    let mut snapshot = [0u8; 3448];
    snap_wr_u32(&mut snapshot, so::OBJECT, object);
    snap_wr_i64(&mut snapshot, so::TIMESTAMP, visual_ts);
    snap_wr_pose(&mut snapshot, so::SOURCE_POSE, &source_pose);
    snap_wr_pose(&mut snapshot, so::MODULE_POSE, &query.pose);
    snap_wr_pose(&mut snapshot, so::TRANSFORM_POSE, &transform);
    let lo = query.interval.lo as usize;
    let hi = query.interval.hi as usize;
    let alpha = query.interval.alpha;
    // 0x10015C50 gates the poses-C interpolation on the C-valid bytes
    // (`+1584` / 0x630), not the B-valid array.
    if rt.module_slots[slot].c_valid.get(lo).copied().unwrap_or(0) != 0
        && rt.module_slots[slot].c_valid.get(hi).copied().unwrap_or(0) != 0
    {
        snapshot[so::ADJUSTED_VALID] = 1;
        let mut adjusted = [0.0f32; 12];
        for i in 0..12 {
            let c_lo = rt.module_slots[slot].poses_c[lo][i] as f64;
            let c_hi = rt.module_slots[slot].poses_c[hi][i] as f64;
            let value = ((c_hi - c_lo) * alpha + c_lo) as f32;
            if !value.is_finite() {
                snapshot[so::ADJUSTED_VALID] = 0;
            }
            adjusted[i] = value;
        }
        for i in 0..3 {
            let a_lo = rt.module_slots[slot].poses_a[lo][i] as f64;
            let a_hi = rt.module_slots[slot].poses_a[hi][i] as f64;
            let a_lerp = (a_hi - a_lo) * alpha + a_lo;
            let value = (query.pose.0[i] as f64 - a_lerp + adjusted[i] as f64) as f32;
            if !value.is_finite() {
                snapshot[so::ADJUSTED_VALID] = 0;
            }
            adjusted[i] = value;
        }
        snap_wr_pose(&mut snapshot, so::ADJUSTED_POSE, &Pose12(adjusted));
        if snapshot[so::ADJUSTED_VALID] != 0 {
            let mut pose = Pose12(adjusted);
            pose.orthonormalize();
            snap_wr_pose(&mut snapshot, so::ADJUSTED_POSE, &pose);
        }
    }
    snapshot[so::VALID] = 1;
    rt.module_snapshots[slot] = snapshot;
    Some(slot)
}

pub(crate) fn module_snapshot_read(slot: usize) -> Option<[u8; 3448]> {
    lock().module_snapshots.get(slot).copied()
}

pub(crate) fn module_snapshot_write(slot: usize, data: &[u8; 3448]) -> bool {
    match lock().module_snapshots.get_mut(slot) {
        Some(dst) => {
            *dst = *data;
            true
        }
        None => false,
    }
}

/// Raw pointer to `module_snapshots[slot] + offset` for the retail wrappers
/// that return a pointer into the 3448-byte snapshot (0x10016290/0x100172C0).
/// The `Vec` is fixed-size and never reallocated; callers must only use the
/// pointer during the same hook invocation.
pub(crate) fn module_snapshot_pointer(slot: usize, offset: usize) -> Option<usize> {
    let rt = lock();
    let snapshot = rt.module_snapshots.get(slot)?;
    if offset > snapshot.len() {
        return None;
    }
    Some(snapshot.as_ptr() as usize + offset)
}

/// `0x10009BD0` full reset (keeps hook-install flags and config mirrors).
pub fn reset_all() {
    let mut rt = lock();
    let frequency = rt.frequency;
    let tracking_installed = rt.tracking_installed;
    let camera_tracking_armed = rt.camera_tracking_armed;
    let simulation_timing_enabled = rt.simulation_timing_enabled;
    let central_sampling_enabled = rt.central_sampling_enabled;
    let camera_interpolation_enabled = rt.camera_interpolation_enabled;
    let coherent_render_interpolation = rt.coherent_render_interpolation;
    let vehicle_render_local_interpolation = rt.vehicle_render_local_interpolation;
    let tire_spray_enabled = rt.tire_spray_enabled;
    let canonical_visual_timeline = rt.canonical_visual_timeline;
    let presentation_coherent_camera = rt.presentation_coherent_camera;
    let probe = FrameProbeState::take(&rt);
    *rt = Runtime::default();
    rt.frequency = frequency;
    rt.tracking_installed = tracking_installed;
    rt.camera_tracking_armed = camera_tracking_armed;
    rt.simulation_timing_enabled = simulation_timing_enabled;
    rt.central_sampling_enabled = central_sampling_enabled;
    rt.camera_interpolation_enabled = camera_interpolation_enabled;
    rt.coherent_render_interpolation = coherent_render_interpolation;
    rt.vehicle_render_local_interpolation = vehicle_render_local_interpolation;
    rt.tire_spray_enabled = tire_spray_enabled;
    rt.canonical_visual_timeline = canonical_visual_timeline;
    rt.presentation_coherent_camera = presentation_coherent_camera;
    probe.restore(&mut rt);
    rt.timeline.coherent_render_interpolation = coherent_render_interpolation;
    rt.timeline.simulation_timing = simulation_timing_enabled;
    rt.timeline.vehicle_render_local_interpolation = vehicle_render_local_interpolation;
    rt.timeline.frequency = frequency;
    crate::pose_vehicle::reset();
}

// ---------------------------------------------------------------------------
// Central pose table (0x10008F30 / 0x10008FB0 / 0x10009060).
// ---------------------------------------------------------------------------

/// `0x51BD38` hook target: `0x10008F30`.
pub fn on_camera_source_window() {
    let mut rt = lock();
    let tracking = rt.tracking_installed;
    let sim = rt.simulation_timing_enabled;
    let central = rt.central_sampling_enabled;
    rt.central.tracking_ready = tracking;
    rt.central.camera_tracking_armed = rt.camera_tracking_armed;
    let gate = rt.central.reset_frame(tracking, sim, central);
    rt.central.gate = gate;
}

/// `0x441086` hook target: `0x10008FB0`.
pub fn on_camera_path_done(object: usize) {
    if object == 0 {
        return;
    }
    let Some(slot) = read_u32_at(object + 12) else {
        return;
    };
    let mut rt = lock();
    rt.central.tracking_ready = rt.tracking_installed;
    rt.central.camera_tracking_armed = rt.camera_tracking_armed;
    let _ = rt.central.note_completed_camera_object(object as u32, slot);
}

struct GameSource;

impl CentralPoseSource for GameSource {
    fn camera_pose(&mut self, object: u32) -> Option<Pose12> {
        let bytes = read_bytes_at(object as usize, Pose12::CAMERA_OBJECT_BYTES)?;
        Pose12::from_camera_object(&bytes)
    }

    fn source_pose(&mut self, source_object: u32) -> Option<Pose12> {
        let bytes = read_bytes_at(source_object as usize, Pose12::SOURCE_OBJECT_BYTES)?;
        Pose12::from_source_object(&bytes)
    }

    fn field4(&mut self, object: u32) -> u32 {
        read_u32_at(object as usize + 4).unwrap_or(0)
    }

    fn field80(&mut self, object: u32) -> f32 {
        read_f32_at(object as usize + 80).unwrap_or(f32::NAN)
    }

    fn field84(&mut self, object: u32) -> f32 {
        read_f32_at(object as usize + 84).unwrap_or(f32::NAN)
    }

    fn type9_index(&mut self, slot: u32) -> u32 {
        game_u32(0x660F88 + 4 * slot as usize).unwrap_or(0)
    }

    fn type9_limit(&mut self) -> u32 {
        game_u32(0x65A9D0).unwrap_or(0)
    }

    fn aux_661968(&mut self, slot: u32) -> u32 {
        game_u32(0x661968 + 4 * slot as usize).unwrap_or(0)
    }
}

/// `0x44166A` hook target: `0x10009060`.
pub fn on_object_update_done(object: usize, pose_type: u32, slot: u32) {
    if object == 0 {
        return;
    }
    let mut rt = lock();
    rt.central.tracking_ready = rt.tracking_installed;
    rt.central.camera_tracking_armed = rt.camera_tracking_armed;
    let mut source = GameSource;
    let _ = rt
        .central
        .sample(object as u32, pose_type, slot, &mut source);
}

// ---------------------------------------------------------------------------
// Pause camera sampling (0x1000F650 / 0x1000EB60).
// ---------------------------------------------------------------------------

/// `0x51CB5A` hook target: `0x1000F650`.
pub fn on_pause_camera_sample() {
    let mut rt = lock();
    if !(rt.central_sampling_enabled && rt.camera_interpolation_enabled) {
        return;
    }
    let Some((object, pose_type)) = active_camera() else {
        rt.pause_cache.reset();
        return;
    };
    if pose_type != 23 {
        rt.pause_cache.reset();
        return;
    }
    let Some(marker) = read_u32_at(object as usize + 0x120) else {
        return;
    };
    if rt.pause_cache.object == object
        && rt.pause_cache.virtual_ts > 0
        && rt.pause_cache.last_marker == marker
    {
        return;
    }
    let Some(pose_bytes) = read_bytes_at(object as usize, Pose12::CAMERA_OBJECT_BYTES) else {
        return;
    };
    let Some(pose) = Pose12::from_camera_object(&pose_bytes) else {
        return;
    };
    let Some(qpc) = query_counter() else {
        return;
    };
    let Some(frequency) = ensure_frequency(&mut rt) else {
        return;
    };
    if frequency < 128 {
        return;
    }
    let field8 = read_u32_at(object as usize + 8).unwrap_or(0);
    let field228_nonzero = read_u32_at(object as usize + 228).unwrap_or(0) != 0;
    let source_ptr = CentralPoseTable::lookup_field8(object, 23, field8, field228_nonzero);
    let extra_scalar =
        read_f32_at(object as usize + 80).filter(|v| v.is_finite() && v.abs() < 100000.0);
    let source_object = read_u32_at(object as usize + 4).unwrap_or(0);
    let effective_pos = read_bytes_at(source_object as usize, Pose12::SOURCE_OBJECT_BYTES)
        .and_then(|b| Pose12::from_source_object(&b))
        .map(|p| p.position())
        .filter(|p| p.iter().all(|v| v.is_finite()));

    // Retail 0x1000EB60 incremental path requires: same cached object, a
    // positive cached virtual timestamp, marker delta <= 16 and a QPC delta in
    // (0, frequency/4].  Anything else takes the full-reset branch.
    let same = rt.pause_cache.object == object && rt.pause_cache.virtual_ts > 0;
    let marker_delta = marker.wrapping_sub(rt.pause_cache.last_marker);
    let qpc_delta = qpc.wrapping_sub(rt.pause_cache.last_qpc);
    let incremental = same && marker_delta <= 16 && qpc_delta > 0 && qpc_delta <= frequency / 4;
    if !incremental {
        // 0x1000EB60 full-reset branch calls 0x1000B910 before resetting the
        // global history.
        let _ = refresh_snapshot_920(&mut rt);
    }
    let sample = PausePoseSample {
        object,
        marker,
        pose: &pose,
        qpc,
        source_ptr,
        extra_scalar,
        effective_pos,
    };
    let Runtime {
        global_history,
        pause_cache,
        ..
    } = &mut *rt;
    let inserted = global_history.insert_pause_pose(pause_cache, sample, frequency);
    if inserted && !incremental {
        // `0x1000EB60` full-reset branch: dword_110B2A18 = 0,
        // byte_110B385E = 1, byte_10094488 = 0, byte_110CEB7C = 1 and
        // dword_100944F0 = 23.
        rt.instance_count = 0;
        rt.camera_tracking_385e = true;
        rt.cache_valid = false;
        rt.history_type = 23;
        rt.context_cache_valid = false;
        rt.context_cache_interpolated = false;
    }
}

// ---------------------------------------------------------------------------
// Simulation timing boundary (0x1001A860 / 0x1000ADB0).
// ---------------------------------------------------------------------------

/// `0x1000A320` rebase completion for the state we track.
fn apply_rebase(rt: &mut Runtime, timestamp: i64, frequency: i64) {
    let v1 = frequency / 64;
    let v3 = frequency / 32;
    let global_anchor = timestamp.wrapping_sub(v1);
    let global_old_last = last_main_timestamp(&rt.global_history);
    let global_delta = if global_old_last > 0 {
        global_anchor.wrapping_sub(global_old_last)
    } else {
        0
    };
    // 0x1000A280(a1 - v1) on the global history (T and T1 rings).
    shift_history_at_anchor(&mut rt.global_history, global_anchor);
    // 0x1000A320 snapshots loop: shift each of the 4x2144 history entries
    // with the same anchor and advance their metadata timestamps.
    for snap in rt.snapshots.iter_mut() {
        let old_last = last_main_timestamp(&snap.history);
        shift_history_at_anchor(&mut snap.history, global_anchor);
        if snap.timestamp != 0 && old_last > 0 {
            snap.timestamp =
                (snap.timestamp as i64).wrapping_add(global_anchor.wrapping_sub(old_last)) as u64;
        }
    }
    // Instance ring shift by the global delta (v6), including T, T1 and the
    // instance metadata timestamp.
    if global_old_last > 0 {
        let count = rt.instance_count.min(8) as usize;
        for inst in rt.instances.iter_mut().take(count) {
            shift_history_raw(&mut inst.history, global_delta);
            inst.timestamp = (inst.timestamp as i64).wrapping_add(global_delta) as u64;
        }
        rt.timeline.render_t0 = rt.timeline.render_t0.wrapping_add(global_delta);
        rt.timeline.render_t1 = rt.timeline.render_t1.wrapping_add(global_delta);
        rt.qword_986c8 = rt.qword_986c8.wrapping_add(global_delta);
    }
    // Module slots use the v3 (frequency/32) anchor in 0x1000A320; the V2
    // ring receives the same delta as the slot main ring.
    let module_anchor = timestamp.wrapping_sub(v3);
    let mut first_module_last: Option<i64> = None;
    for i in 0..MODULE_SLOT_COUNT {
        if !rt.module_active[i] {
            continue;
        }
        let old_last = last_main_timestamp(&rt.module_slots[i]);
        if first_module_last.is_none() && (1..=8).contains(&rt.module_slots[i].pose_count) {
            // Retail captures the first active module's pre-shift last
            // timestamp even when it is zero; the table shift is skipped if
            // it is not positive.
            first_module_last = Some(old_last);
        }
        shift_history_at_anchor(&mut rt.module_slots[i], module_anchor);
        let v2_count = rt.module_slots[i].v2_count;
        if old_last > 0 && (1..=8).contains(&v2_count) {
            let delta = module_anchor.wrapping_sub(old_last);
            for t in rt.module_slots[i].t2.iter_mut().take(v2_count as usize) {
                *t = (*t as i64).wrapping_add(delta) as u64;
            }
        }
    }
    // 0x1000A320 vehicle history table rebase: 64x32 mirror stamps,
    // 1024x48 cache stamps and 600x184 start/timestamps use the first active
    // module's pre-shift last timestamp.
    let _ = crate::pose_vehicle::on_rebase(timestamp, frequency, first_module_last);
}

fn last_main_timestamp(history: &PoseHistory) -> i64 {
    let count = history.pose_count.min(8);
    if count == 0 {
        return 0;
    }
    history.timestamps[(count - 1) as usize] as i64
}

/// Raw 0x1000A280-style delta shift of T[0..count] and T1[0..v1_count].
fn shift_history_raw(history: &mut PoseHistory, delta: i64) {
    if delta == 0 {
        return;
    }
    let count = history.pose_count.min(8) as usize;
    for t in history.timestamps.iter_mut().take(count) {
        *t = (*t as i64).wrapping_add(delta) as u64;
    }
    let v1_count = history.v1_count.min(8) as usize;
    for t in history.t1.iter_mut().take(v1_count) {
        *t = (*t as i64).wrapping_add(delta) as u64;
    }
}

fn shift_history_at_anchor(history: &mut PoseHistory, anchor: i64) {
    let last = last_main_timestamp(history);
    if anchor > 0 && last > 0 {
        shift_history_raw(history, anchor.wrapping_sub(last));
    }
}

fn pause_filter_state(cache: &PauseCameraCache) -> B150State {
    let qpc = i64::from_le_bytes(cache.filter_state[0..8].try_into().unwrap_or([0; 8]));
    let timestamp = i64::from_le_bytes(cache.filter_state[8..16].try_into().unwrap_or([0; 8]));
    let offset = f64::from_le_bytes(cache.filter_state[16..24].try_into().unwrap_or([0; 8]));
    B150State {
        qpc,
        timestamp,
        offset,
    }
}

fn set_pause_filter_state(cache: &mut PauseCameraCache, state: B150State) {
    cache.filter_state[0..8].copy_from_slice(&state.qpc.to_le_bytes());
    cache.filter_state[8..16].copy_from_slice(&state.timestamp.to_le_bytes());
    cache.filter_state[16..24].copy_from_slice(&state.offset.to_le_bytes());
}

/// `0x100648D0` is the CRT exponential helper (range reduction scaled by
/// `64 * log2(e)` = 92.33248261689366); Rust `exp` matches its result.
fn crt_exp_648d0(x: f64) -> f64 {
    x.exp()
}

/// `0x1000B150`: 24-byte state smoothing used by `0x1000B540` and
/// `0x1000B690`.
///
/// `rate` is the integer rate argument (`a2`: 4 from `0x1000B690`, the
/// `0x10001540` lane mask from `0x1000B540`); `now_qpc` is `a3`, `sim_time`
/// is `a4`, `boundary_qpc` is `a5`, and `transition` is `a6`.  Returns the
/// updated timestamp (low 64 bits of the retail return value).
fn b150_update(
    state: &mut B150State,
    rate: i32,
    now_qpc: i64,
    sim_time: i64,
    boundary_qpc: i64,
    transition: bool,
    frequency: i64,
) -> i64 {
    let valid = now_qpc > 0
        && sim_time > 0
        && boundary_qpc > 0
        && frequency > 0
        && (transition
            || (sim_time.wrapping_sub(boundary_qpc) >= -(frequency / 4)
                && sim_time.wrapping_sub(boundary_qpc) <= frequency / 4));
    if !valid {
        *state = B150State::default();
        return now_qpc;
    }
    let diff = now_qpc.wrapping_sub(boundary_qpc);
    let v7 = diff.wrapping_mul(rate as i64) / frequency;
    let v27 = sim_time.wrapping_add(v7 / 4);
    let v8 = now_qpc.wrapping_sub(state.qpc);
    if state.qpc <= 0 || v8 < 0 || v8 > frequency / 4 {
        state.qpc = now_qpc;
        state.timestamp = v27;
        state.offset = 0.0;
        return v27;
    }
    if v8 == 0 {
        return state.timestamp;
    }
    let v20 = state.timestamp;
    let v10 = v8.wrapping_mul(rate as i64);
    let v11 = v10 / 4;
    let v21 = v11.wrapping_add(v20);
    let v25 = v11 / 8;
    let freq_d = frequency as f64;
    let v23 = v8 as f64 / freq_d;
    let v22 = crt_exp_648d0(-8.0 * v23);
    let v14 = rate as f64 * freq_d * 0.03125;
    let v31 = v14;
    let v30 = v14;
    let old_off = state.offset;
    let v13 = if v14 <= old_off { v30 } else { old_off };
    let v32 = -v14;
    let v16 = v13.max(-v14);
    let v29 = v16;
    let v28 = (v27.wrapping_sub(v21)) as f64;
    let raw = (1.0 - (v23 * 8.0 + 1.0) * v22) * v28 + v29 * v23 * v22;
    let mut v9 = raw as i64;
    if v9 >= v25 {
        v9 = v25;
    } else if v9 < -v25 {
        v9 = -v25;
    }
    let mut new29 = ((v28 * 64.0 - v29 * 8.0) * v23 + v29) * v22;
    let chosen2 = if v31 <= new29 { v30 } else { new29 };
    new29 = chosen2;
    let v18 = new29.max(v32);
    state.qpc = now_qpc;
    state.timestamp = v21.wrapping_add(v9);
    state.offset = v18;
    state.timestamp
}

/// `0x10001540`: the 16-byte game state used by `0x1000B540` and
/// `0x1000A880`.
fn game_state_1540() -> State1540 {
    let mode2 = game_u32(GAME_GLOBAL_8290A0) == Some(2);
    let mode_gt1 = game_u32(GAME_GLOBAL_7C4BEC).unwrap_or(0) > 1;
    if mode2 {
        let v1 = game_u32(0x8290B0).unwrap_or(0);
        let paused = game_u32(0x853B24).map(|v| v != 0).unwrap_or(false);
        let d2 = if v1 >= 4 { 0i32 } else { 1i32 << v1 };
        State1540 {
            byte0: 1,
            dword1: v1 as i32,
            dword2: if paused { 0 } else { d2 },
            byte12: paused as u8,
            byte13: 0,
        }
    } else {
        State1540 {
            byte0: 0,
            dword1: -1,
            dword2: 4,
            byte12: 0,
            byte13: mode_gt1 as u8,
        }
    }
}

/// `0x1000B540`: coherent timestamp fallback/state smoothing.
fn b540_apply(rt: &mut Runtime, now_qpc: i64, state: State1540) -> i64 {
    if !rt.simulation_timing_enabled || !rt.canonical_visual_timeline {
        rt.b540_state = B150State::default();
        rt.b540_last_state = [0; 16];
        rt.b540_seen = false;
        return now_qpc;
    }
    let last = State1540::from_bytes(&rt.b540_last_state);
    let mut skip_state_update = false;
    if rt.b540_seen {
        if state.byte0 == last.byte0 {
            if state.byte13 == last.byte13
                && state.dword1 == last.dword1
                && state.byte12 == last.byte12
            {
                skip_state_update = true;
            }
        }
        if !skip_state_update {
            let v2 = last.byte0;
            if state.byte0 == 0
                || v2 == 0
                || state.byte13 != last.byte13
                || state.byte12 != 0
                || last.byte12 != 0
                || state.dword2 <= 0
                || last.dword2 <= 0
            {
                rt.b540_state = B150State::default();
            }
        }
    } else {
        rt.b540_state = B150State::default();
    }
    if !skip_state_update {
        rt.b540_last_state = state.to_bytes();
        rt.b540_seen = true;
    }
    let transition = state.byte0 != 0 || state.byte13 != 0;
    let mut st = rt.b540_state;
    let out = b150_update(
        &mut st,
        state.dword2,
        now_qpc,
        rt.timeline.sim_time,
        rt.last_boundary_qpc,
        transition,
        rt.frequency,
    );
    rt.b540_state = st;
    out
}

impl State1540 {
    fn from_bytes(bytes: &[u8; 16]) -> Self {
        Self {
            byte0: bytes[0],
            dword1: i32::from_le_bytes(bytes[4..8].try_into().unwrap_or([0; 4])),
            dword2: i32::from_le_bytes(bytes[8..12].try_into().unwrap_or([0; 4])),
            byte12: bytes[12],
            byte13: bytes[13],
        }
    }
}

fn b540(rt: &mut Runtime, now_qpc: i64) -> i64 {
    let state = game_state_1540();
    b540_apply(rt, now_qpc, state)
}

/// `0x1000B690`: coherent timestamp with pause-camera cache smoothing.
fn b690(rt: &mut Runtime, object: u32, pose_type: u32, now_qpc: i64) -> i64 {
    if pose_type == 23 && rt.pause_cache.object == object && rt.pause_cache.virtual_ts > 0 {
        let mut st = pause_filter_state(&rt.pause_cache);
        let out = b150_update(
            &mut st,
            4,
            now_qpc,
            rt.pause_cache.virtual_ts,
            rt.pause_cache.last_qpc,
            false,
            rt.frequency,
        );
        set_pause_filter_state(&mut rt.pause_cache, st);
        return out;
    }
    rt.pause_cache.reset();
    b540(rt, now_qpc)
}

/// Shift all eight-slot rings of a [`PoseHistory`] left by one entry.
/// Mirrors the `sub_10046B30` calls in `0x1000EB60`, `0x1000DA90` and
/// `0x1000CB50` (poses_a/b/c, validity bytes, scalar rings, timestamps,
/// aux_d/e and c_valid; 336/7/28/56-byte moves in retail).
fn shift_pose_rings_left(history: &mut PoseHistory) {
    for i in 0..7 {
        history.poses_a[i] = history.poses_a[i + 1];
        history.poses_b[i] = history.poses_b[i + 1];
        history.b_valid[i] = history.b_valid[i + 1];
        history.scalar1[i] = history.scalar1[i + 1];
        history.scalar1_valid[i] = history.scalar1_valid[i + 1];
        history.scalar2[i] = history.scalar2[i + 1];
        history.scalar2_valid[i] = history.scalar2_valid[i + 1];
        history.timestamps[i] = history.timestamps[i + 1];
        history.aux_d[i] = history.aux_d[i + 1];
        history.aux_e[i] = history.aux_e[i + 1];
        history.poses_c[i] = history.poses_c[i + 1];
        history.c_valid[i] = history.c_valid[i + 1];
    }
}

/// Retail `0x1000CB50`: generic 8-slot pose ring insert used by the module
/// table (`0x1000DA90`) and `0x10013560`.
///
/// ``a1`` is the history, ``a2`` the 48-byte pose, ``a3`` the timestamp,
/// ``a4`` selects whether `aux_d`/`aux_e` are written from `a5`/`a6`
/// (otherwise both are zeroed on append), ``a7`` is the optional ring-C pose,
/// ``a8`` the optional ring-B pose, and ``a9``/``a10`` the optional scalar
/// values.  Retail's `xmmword_110CEBD8[3 * count]` alias in the equal-timestamp
/// branch equals writing `poses_a[count - 1]`, so the pure implementation
/// writes that slot directly.
///
/// Behaviour: older timestamp or count > 8 clears the entries and appends at
/// slot 0; equal timestamp overwrites the last slot in place (including the
/// optional B/C/scalar fields, `aux_d`/`aux_e` unconditionally and clearing
/// `c_valid`) without touching the timestamp or count; newer timestamp
/// appends (shifting all rings left when count == 8).
#[allow(clippy::too_many_arguments)]
fn insert_ring_pose(
    history: &mut PoseHistory,
    pose: &Pose12,
    timestamp: i64,
    aux_write: bool,
    aux_d: u32,
    aux_e: u32,
    pose_c: Option<&Pose12>,
    pose_b: Option<&Pose12>,
    scalar1: Option<u32>,
    scalar2: Option<u32>,
) -> bool {
    if timestamp <= 0 {
        return false;
    }
    let count = history.pose_count;
    let append_index;
    if count > 8 {
        history.clear_entries();
        append_index = 0usize;
    } else if count == 0 {
        append_index = 0usize;
    } else {
        let last_ts = history.timestamps[(count - 1) as usize] as i64;
        if timestamp > last_ts {
            if count == 8 {
                shift_pose_rings_left(history);
                append_index = 7;
            } else {
                append_index = count as usize;
            }
        } else if timestamp < last_ts {
            history.clear_entries();
            append_index = 0usize;
        } else {
            // Equal timestamp: retail overwrites the last slot through the
            // `xmmword_110CEBD8[3 * count]` alias (poses_a[count - 1]).
            let i = (count - 1) as usize;
            history.poses_a[i] = pose.0;
            history.b_valid[i] = pose_b.is_some() as u8;
            if let Some(p) = pose_b {
                history.poses_b[i] = p.0;
            }
            history.scalar1_valid[i] = scalar1.is_some() as u8;
            if let Some(v) = scalar1 {
                history.scalar1[i] = v;
            }
            history.scalar2_valid[i] = scalar2.is_some() as u8;
            if let Some(v) = scalar2 {
                history.scalar2[i] = v;
            }
            history.aux_d[i] = aux_d;
            history.aux_e[i] = aux_e;
            history.c_valid[i] = pose_c.is_some() as u8;
            if let Some(p) = pose_c {
                history.poses_c[i] = p.0;
            }
            return true;
        }
    }

    let i = append_index;
    history.poses_a[i] = pose.0;
    history.b_valid[i] = pose_b.is_some() as u8;
    if let Some(p) = pose_b {
        history.poses_b[i] = p.0;
    }
    history.scalar1_valid[i] = scalar1.is_some() as u8;
    if let Some(v) = scalar1 {
        history.scalar1[i] = v;
    }
    history.scalar2_valid[i] = scalar2.is_some() as u8;
    if let Some(v) = scalar2 {
        history.scalar2[i] = v;
    }
    history.timestamps[i] = timestamp as u64;
    if aux_write {
        history.aux_d[i] = aux_d;
        history.aux_e[i] = aux_e;
    } else {
        history.aux_d[i] = 0;
        history.aux_e[i] = 0;
    }
    history.c_valid[i] = pose_c.is_some() as u8;
    if let Some(p) = pose_c {
        history.poses_c[i] = p.0;
    }
    history.pose_count = (i + 1) as u32;
    true
}

/// Pure core of one module slot update in `0x1000CF10`.
///
/// `code` is `*(u32*)(object + 1136)`.  The slot is only refreshed when the
/// first valid code appears or the code increases past `slot+288`
/// (`module_code`); the refresh clears the ring, stores pose_x/pose_y, the
/// pair at `+260/+264/+268/+272` and `+284`, inserts the pose with the aux
/// pair, appends V2, zeroes the 3448-byte `unk_110A5180` slot snapshot, and
/// resets the global history when `field4/field8` matches the module object.
fn cf10_apply_slot(
    rt: &mut Runtime,
    i: usize,
    code: u32,
    pose: Option<&Pose12>,
    pair: Option<(f32, f32)>,
    timestamp: i64,
) {
    if i >= MODULE_SLOT_COUNT || !rt.module_active[i] || timestamp <= 0 || code > 0x20 {
        return;
    }
    let object = if rt.module_slots[i].object != 0 {
        rt.module_slots[i].object
    } else {
        rt.module_object[i]
    };
    if object == 0 {
        return;
    }
    if rt.module_code_valid[i] == 0 || code <= rt.module_code[i] {
        rt.module_code[i] = code;
        rt.module_code_valid[i] = 1;
        return;
    }
    rt.snapshot_920 = Snapshot920::default();
    let Some(pose) = pose else {
        return;
    };
    if !pose.is_finite() {
        return;
    }
    rt.module_slots[i].clear_entries();
    rt.module_slots[i].pose_x = pose.0;
    rt.module_slots[i].pose_y = pose.0;
    let a = pair.map(|(x, _)| x.to_bits()).unwrap_or(0);
    let b = pair.map(|(_, y)| y.to_bits()).unwrap_or(0);
    rt.module_aux_valid[i] = pair.is_some() as u8;
    rt.module_aux_prev0[i] = a;
    rt.module_aux_prev1[i] = b;
    rt.module_aux_cur0[i] = a;
    rt.module_aux_cur1[i] = b;
    let _ = insert_ring_pose(
        &mut rt.module_slots[i],
        pose,
        timestamp,
        true,
        a,
        b,
        None,
        None,
        None,
        None,
    );
    let _ = rt.module_slots[i].append_v2(pose.position(), timestamp);
    // 0x1000CF10 tail: zero the 3448-byte module snapshot (unk_110A5180).
    rt.module_snapshots[i] = [0u8; 3448];
    if rt.global_history.field4 == object || rt.global_history.field8 == object {
        rt.global_history = PoseHistory::new();
        rt.instance_count = 0;
        rt.timeline.transition_stage = 0;
        rt.qword_986c8 = 0;
        rt.timeline.render_t1 = 0;
        rt.timeline.render_t0 = 0;
        reset_cache_104_template(rt);
        rt.visual_base_valid = false;
        for entry in rt.snapshots.iter_mut() {
            *entry = SnapshotEntry::default();
        }
    }
    rt.module_code[i] = code;
    rt.module_code_valid[i] = 1;
}

fn update_module_slots(rt: &mut Runtime, timestamp: i64) {
    if !(rt.vehicle_render_local_interpolation && rt.central_sampling_enabled && timestamp > 0) {
        return;
    }
    for i in 0..MODULE_SLOT_COUNT {
        if !rt.module_active[i] {
            continue;
        }
        let object = if rt.module_slots[i].object != 0 {
            rt.module_slots[i].object
        } else {
            rt.module_object[i]
        };
        if object == 0 {
            continue;
        }
        let Some(code) = read_u32_at(object as usize + 1136) else {
            continue;
        };
        if code > 0x20 {
            continue;
        }
        if rt.module_code_valid[i] == 0 || code <= rt.module_code[i] {
            rt.module_code[i] = code;
            rt.module_code_valid[i] = 1;
            continue;
        }
        // Retail resets unk_1008F920 before attempting the source pose read.
        rt.snapshot_920 = Snapshot920::default();
        let pose = read_bytes_at(object as usize, Pose12::SOURCE_OBJECT_BYTES)
            .and_then(|bytes| Pose12::from_source_object(&bytes))
            .filter(|p| p.is_finite());
        let pair = match (
            read_f32_at(object as usize + 2460),
            read_f32_at(object as usize + 2464),
        ) {
            (Some(a), Some(b)) if a.is_finite() && b.is_finite() => Some((a, b)),
            _ => None,
        };
        cf10_apply_slot(rt, i, code, pose.as_ref(), pair, timestamp);
    }
}

// ---------------------------------------------------------------------------
// 0x1000DA90 core: instance ring, transition and global history update.
// ---------------------------------------------------------------------------

/// `0x1000ACA0`: type-9 index discontinuity test between the global history
/// (`a1`, base `dword_110CEAB0`) and a central pose entry (`a2`).
fn type9_discontinuity(global: &PoseHistory, entry: &CentralPoseEntry) -> bool {
    if global.type9_valid == 0 || entry.type9_valid == 0 {
        return false;
    }
    if global.type9_b != entry.type9_limit {
        return true;
    }
    let entry_idx = entry.type9_index;
    let global_idx = global.type9_a;
    if entry_idx == global_idx {
        return false;
    }
    let next = if global_idx.wrapping_add(1) != entry.type9_limit {
        global_idx.wrapping_add(1)
    } else {
        0
    };
    if entry_idx == next {
        return false;
    }
    let limit = if global_idx != 0 {
        global_idx
    } else {
        entry.type9_limit
    };
    entry_idx != limit.wrapping_sub(1)
}

fn object_field4(object: u32, pose_type: u32) -> u32 {
    CentralPoseTable::lookup_field4(
        object,
        pose_type,
        read_u32_at(object as usize + 4).unwrap_or(0),
    )
}

fn object_field8(object: u32, pose_type: u32) -> u32 {
    let field8 = read_u32_at(object as usize + 8).unwrap_or(0);
    let field228_nonzero = read_u32_at(object as usize + 228).unwrap_or(0) != 0;
    CentralPoseTable::lookup_field8(object, pose_type, field8, field228_nonzero)
}

/// Inputs of `0x1000DA90` for one simulation tick, already resolved from the
/// active camera and central pose table (`0x1000C9E0`/`0x100094D0`/`0x10008E80`).
struct Da90Camera {
    object: u32,
    pose_type: u32,
    entry: Option<CentralPoseEntry>,
    raw_pose: Pose12,
    field4: u32,
    field8: u32,
}

fn build_da90_camera(rt: &Runtime) -> Option<Da90Camera> {
    let (object, pose_type) = active_camera()?;
    let mode_is_one = game_u32(GAME_GLOBAL_7C4BEC) == Some(1);
    let slot =
        CentralPoseTable::lookup_slot(mode_is_one, game_u32(GAME_GLOBAL_828FEC).unwrap_or(0));
    let entry = rt
        .central
        .lookup_with_tracking(object, pose_type, slot, rt.tracking_installed)
        .copied();
    let raw_pose = if let Some(e) = &entry {
        Pose12(e.raw_pose)
    } else if rt.tracking_installed {
        // With camera tracking installed, retail never falls back to reading
        // the object pose directly (`byte_110990FD != 0` goes to LABEL_153).
        return None;
    } else {
        let bytes = read_bytes_at(object as usize, Pose12::CAMERA_OBJECT_BYTES)?;
        Pose12::from_camera_object(&bytes)?
    };
    let field4 = object_field4(object, pose_type);
    let field8 = object_field8(object, pose_type);
    // Residual: retail calls 0x1000C000 here to restore a matching
    // unk_1008F920 snapshot into the global history before the identity /
    // transition tests.  That snapshot-restore sub-chain is not ported yet.
    Some(Da90Camera {
        object,
        pose_type,
        entry,
        raw_pose,
        field4,
        field8,
    })
}

/// `0x1000DA90`: pose update for one simulation tick.
///
/// `ts` is the canonical visual timestamp (`a1`), `sim_tick` is the value
/// passed in ECX (`dword_853B5C`, also the parity gate for the timeline /
/// module tail), `frequency` is `qword_110CF770` and `tick` is
/// `0x10010740()` (used by the instance timestamp rule).  `cam == None`
/// represents the early-skip to LABEL_153 (no active camera, or tracking
/// installed without a central entry).
fn da90_core(
    rt: &mut Runtime,
    ts: i64,
    sim_tick: u32,
    frequency: i64,
    tick: i64,
    cam: Option<Da90Camera>,
) {
    // Retail clears the 64-byte pause-camera cache at the start of 0x1000DA90.
    rt.pause_cache.reset();
    let odd = (sim_tick & 1) != 0;
    if let Some(cam) = cam {
        let Da90Camera {
            object,
            pose_type,
            entry,
            raw_pose,
            field4,
            field8,
        } = cam;
        // 0x1000DA90: active camera/central pose resolved (have_pose).
        frame_probe_note_pose_history(rt);
        // 0x1000C000: snapshot restore from unk_1008F920 runs before the
        // identity/transition tests.
        let _ = try_restore_snapshot_920(rt, object, pose_type, field4, field8, entry.as_ref(), ts);
        let initialized = rt.global_history.initialized != 0;
        let v84 = !initialized;
        let v83 = initialized
            && (rt.global_history.object != object
                || rt.history_type != pose_type
                || rt.global_history.field4 != field4
                || rt.global_history.field8 != field8);
        let v82 = initialized
            && !v83
            && entry
                .as_ref()
                .is_some_and(|e| type9_discontinuity(&rt.global_history, e));
        let v81 = initialized
            && entry.as_ref().is_some_and(|e| {
                e.aux_valid != 0
                    && rt.global_history.aux_valid != 0
                    && e.aux != rt.global_history.aux_value
            });
        let v80 = rt.camera_tracking_385e && pose_type != 23;
        let need_update = v84 || v83 || v82 || v81 || v80;

        if need_update {
            let mut special_handled = false;
            // v82 + count == 1 + existing instances: update the last
            // instance timestamp when it matches the global history's first
            // timestamp, then jump to the global-history reset.
            if v82 && rt.global_history.pose_count == 1 && rt.instance_count != 0 {
                let idx = (rt.instance_count.min(8) - 1) as usize;
                if rt.instances[idx].timestamp == rt.global_history.timestamps[0] {
                    rt.instances[idx].timestamp = ts as u64;
                    special_handled = true;
                }
            }
            if !special_handled {
                let append_instance = !((!v83 && !v82 && !v81)
                    || v80
                    || !rt.tracking_installed
                    || !rt.central_sampling_enabled
                    || rt.global_history.ready == 0
                    || rt.global_history.pose_count == 0
                    || rt.history_type == 23
                    || pose_type == 23);
                if append_instance {
                    let mut index = rt.instance_count.min(8) as usize;
                    if rt.instance_count >= 8 {
                        for i in 0..7 {
                            rt.instances[i] = rt.instances[i + 1].clone();
                        }
                        index = 7;
                    }
                    let mut snapshot = InstanceSnapshot {
                        history: rt.global_history.clone(),
                        pose_type: rt.history_type,
                        timestamp: 0,
                    };
                    let dt = if (v83 || v81) && pose_type != 9 && pose_type != 19 {
                        tick.max(0)
                    } else {
                        0
                    };
                    snapshot.timestamp = if ts <= dt {
                        ts as u64
                    } else {
                        (ts - dt) as u64
                    };
                    rt.instances[index] = snapshot;
                    rt.instance_count = (index + 1) as u32;
                } else {
                    rt.instance_count = 0;
                }
            }
            // LABEL_76: reset / initialise the global history.
            if v80 {
                rt.camera_tracking_385e = false;
            }
            rt.cache_valid = false;
            rt.context_cache_valid = false;
            rt.global_history.clear_entries();
            rt.global_history.out_flags = 0;
            rt.context_ready = false;
            rt.global_history.object = object;
            rt.global_history.context = sim_tick;
            rt.global_history.pose_x = raw_pose.0;
            rt.global_history.pose_y = raw_pose.0;
            rt.global_history.pose_current = raw_pose.0;
            rt.global_history.initialized = 1;
            rt.history_type = pose_type;
            rt.timeline.render_t0 = ts;
            rt.timeline.render_t1 = ts;
            rt.timeline.transition_stage = 1;
        } else {
            // Non-transition path: advance the transition stage and keep the
            // two stored poses for the camera bridge.
            if rt.timeline.transition_stage >= 2 {
                rt.global_history.pose_x = rt.global_history.pose_y;
                rt.global_history.pose_y = rt.global_history.pose_current;
                rt.timeline.render_t0 = rt.timeline.render_t1;
                rt.timeline.render_t1 = rt.qword_986c8;
                rt.timeline.transition_stage = 3;
            } else {
                rt.timeline.transition_stage = 2;
            }
            rt.global_history.pose_current = raw_pose.0;
            rt.global_history.context = sim_tick;
        }
        // Residual: retail also calls 0x10003CF0/0x100026B0 telemetry here
        // (and 0x10002500 on odd ticks); no gameplay state is written.
        rt.qword_986c8 = ts;

        // Non-tracking insertion at ts - frequency/64 (0x1000DA90 LABEL_83).
        let step = frequency / 64;
        if !need_update
            && !rt.tracking_installed
            && rt.central_sampling_enabled
            && step > 0
            && ts > step
        {
            let _ = insert_ring_pose(
                &mut rt.global_history,
                &raw_pose,
                ts - step,
                false,
                0,
                0,
                None,
                None,
                None,
                None,
            );
        }

        // LABEL_104: sampled aux values from the central entry.
        let scalar1 = entry
            .as_ref()
            .filter(|e| e.lens_valid != 0)
            .map(|e| e.lens.to_bits());
        let scalar2 = entry
            .as_ref()
            .filter(|e| e.scalar80_valid != 0)
            .map(|e| e.scalar80.to_bits());
        let pose_b = entry
            .as_ref()
            .filter(|e| e.source_object != 0 && e.source_object == field4)
            .map(|e| Pose12(e.source_pose));
        if ts > 0 {
            let _ = insert_ring_pose(
                &mut rt.global_history,
                &raw_pose,
                ts,
                false,
                0,
                0,
                None,
                pose_b.as_ref(),
                scalar1,
                scalar2,
            );
        }

        // LABEL_131: metadata update.
        rt.global_history.field4 = field4;
        rt.global_history.field8 = field8;
        rt.global_history.source_ptr = entry.as_ref().map(|e| e.field4).unwrap_or(0);
        rt.global_history.ready = entry.is_some() as u8;
        match entry.as_ref() {
            Some(e) if e.aux_valid != 0 => {
                rt.global_history.aux_value = e.aux;
                rt.global_history.aux_valid = 1;
                rt.last_aux_valid = true;
                rt.last_aux_value = e.aux;
            }
            _ => {
                rt.global_history.aux_valid = 0;
                rt.last_aux_valid = false;
            }
        }
        match entry.as_ref() {
            Some(e) if e.type9_valid != 0 => {
                rt.global_history.type9_a = e.type9_index;
                rt.global_history.type9_b = e.type9_limit;
                rt.global_history.type9_valid = 1;
            }
            _ => {
                rt.global_history.type9_valid = 0;
            }
        }
    }

    // LABEL_153: only odd simulation ticks update the pose window and the
    // 0x661A88 module table.
    if !odd {
        return;
    }
    rt.timeline.frequency = frequency;
    let _ = rt.timeline.update_pose_window(ts);
    update_module_table(rt, ts, sim_tick);
}

/// `0x1000DA90` module table pass (`MEMORY[0x661A60]` entries at
/// `0x661A88`): sample source poses, maintain `unk_110CF780` slots and feed
/// `0x1000CB50`.  Slots not touched in this pass and without a pending
/// writeback are cleared.
fn find_or_alloc_module_slot(rt: &Runtime, object: u32) -> Option<usize> {
    let mut empty = None;
    for i in 0..MODULE_SLOT_COUNT {
        if rt.module_active[i] {
            if rt.module_object[i] == object {
                return Some(i);
            }
        } else if empty.is_none() {
            empty = Some(i);
        }
    }
    empty
}

fn clear_module_slot(rt: &mut Runtime, i: usize) {
    rt.module_slots[i] = PoseHistory::new();
    rt.module_active[i] = false;
    rt.module_object[i] = 0;
    rt.module_seen[i] = 0;
    rt.module_pending[i] = 0;
    rt.module_direct[i] = 0;
    rt.module_aux_valid[i] = 0;
    rt.module_aux_prev0[i] = 0;
    rt.module_aux_prev1[i] = 0;
    rt.module_aux_cur0[i] = 0;
    rt.module_aux_cur1[i] = 0;
    rt.module_code[i] = 0;
    rt.module_code_valid[i] = 0;
}

fn update_module_table(rt: &mut Runtime, ts: i64, sim_tick: u32) {
    rt.module_seen = [0; MODULE_SLOT_COUNT];
    let Some(count) = game_u32(0x661A60) else {
        return;
    };
    if count > MODULE_SLOT_COUNT as u32 {
        for i in 0..MODULE_SLOT_COUNT {
            clear_module_slot(rt, i);
        }
        return;
    }
    for j in 0..count as usize {
        let Some(object) = game_u32(0x661A88 + 4 * j) else {
            break;
        };
        if object == 0 {
            continue;
        }
        let Some(bytes) = read_bytes_at(object as usize, Pose12::SOURCE_OBJECT_BYTES) else {
            continue;
        };
        let Some(pose) = Pose12::from_source_object(&bytes) else {
            continue;
        };
        if !pose.is_finite() {
            continue;
        }
        let pair = match (
            read_f32_at(object as usize + 2460),
            read_f32_at(object as usize + 2464),
        ) {
            (Some(a), Some(b)) if a.is_finite() && b.is_finite() => {
                Some((a.to_bits(), b.to_bits()))
            }
            _ => None,
        };
        let Some(i) = find_or_alloc_module_slot(rt, object) else {
            continue;
        };
        if rt.module_active[i] {
            // Shift the two stored poses and record the new source pose.
            rt.module_slots[i].pose_x = rt.module_slots[i].pose_y;
            rt.module_slots[i].pose_y = pose.0;
            if let Some((a, b)) = pair {
                if rt.module_aux_valid[i] != 0 {
                    rt.module_aux_prev0[i] = rt.module_aux_cur0[i];
                    rt.module_aux_prev1[i] = rt.module_aux_cur1[i];
                } else {
                    rt.module_aux_prev0[i] = a;
                    rt.module_aux_prev1[i] = b;
                }
                rt.module_aux_cur0[i] = a;
                rt.module_aux_cur1[i] = b;
                rt.module_aux_valid[i] = 1;
            }
            rt.module_slots[i].context = sim_tick;
        } else {
            // New slot: 0x1000CAF0 clear entries, then install object,
            // context and the pose copies (slot +0x3C/+0x6C).
            rt.module_slots[i].clear_entries();
            rt.module_slots[i].object = object;
            rt.module_slots[i].context = sim_tick;
            rt.module_slots[i].pose_x = pose.0;
            rt.module_slots[i].pose_y = pose.0;
            rt.module_slots[i].initialized = 1;
            if let Some((a, b)) = pair {
                rt.module_aux_prev0[i] = a;
                rt.module_aux_prev1[i] = b;
                rt.module_aux_cur0[i] = a;
                rt.module_aux_cur1[i] = b;
                rt.module_aux_valid[i] = 1;
            }
            rt.module_active[i] = true;
            rt.module_object[i] = object;
        }
        rt.module_seen[i] = 1;

        // 0x100098D0 optional 12-float auxiliary pose for ring C.
        let pose_c = if rt.vehicle_render_local_interpolation {
            read_pose48_fields(object as usize + 2364)
        } else {
            None
        };
        let aux_write = rt.module_aux_valid[i] != 0;
        let _ = insert_ring_pose(
            &mut rt.module_slots[i],
            &pose,
            ts,
            aux_write,
            rt.module_aux_cur0[i],
            rt.module_aux_cur1[i],
            pose_c.as_ref(),
            None,
            None,
            None,
        );
    }
    for i in 0..MODULE_SLOT_COUNT {
        if rt.module_active[i] && rt.module_seen[i] == 0 && rt.module_pending[i] == 0 {
            clear_module_slot(rt, i);
        }
    }
}

/// Read 12 float fields at `addr` and run the `0x100098D0` validation.
fn read_pose48_fields(addr: usize) -> Option<Pose12> {
    if !game_loaded() || addr < 0x10000 {
        return None;
    }
    let mut fields = [0.0f32; 12];
    for (i, slot) in fields.iter_mut().enumerate() {
        *slot = read_f32_at(addr + 4 * i)?;
    }
    CentralPoseTable::validate_pose48(&fields)
}

// ---------------------------------------------------------------------------
// 0x1000B910 / 0x1000C000: unk_1008F920 snapshot build and restore.
// ---------------------------------------------------------------------------

/// Object key selection of `0x1000B910`: `field8` unless `field4 != 0`, then
/// fall back to `source_ptr` when the result is zero and `source_ptr != 0`.
/// The bool is `byte_1009017E` (key came from `source_ptr`).
fn snapshot_920_key(rt: &Runtime) -> (u32, bool) {
    let mut key = rt.global_history.field8;
    if rt.global_history.field4 != 0 {
        key = rt.global_history.field4;
    }
    if key != 0 || rt.global_history.source_ptr == 0 {
        (key, false)
    } else {
        (rt.global_history.source_ptr, true)
    }
}

/// Find the active module slot for `object` and return
/// `(slot object, slot pose_count, slot last timestamp)`.
fn snapshot_slot_info(rt: &Runtime, object: u32) -> Option<(u32, u32, u64)> {
    for i in 0..MODULE_SLOT_COUNT {
        if rt.module_active[i] {
            let slot_object = if rt.module_slots[i].object != 0 {
                rt.module_slots[i].object
            } else {
                rt.module_object[i]
            };
            if slot_object == object {
                let count = rt.module_slots[i].pose_count;
                let ts = if (1..=8).contains(&count) {
                    rt.module_slots[i].timestamps[(count - 1) as usize]
                } else {
                    0
                };
                return Some((slot_object, count, ts));
            }
        }
    }
    None
}

/// Pure core of `0x1000B910`.
///
/// `mode` is `MEMORY[0x7C4BEC]` (`sub_1000B880` requires `<= 1`), `slot` is
/// the active module slot matching the snapshot key, and `read_aux` reads
/// `*(u32*)(global.object + offset)` for the type-dependent auxiliary field.
fn build_snapshot_920<F: FnMut(u32) -> Option<u32>>(
    rt: &mut Runtime,
    mode: u32,
    slot: Option<(u32, u32, u64)>,
    mut read_aux: F,
) -> bool {
    if mode > 1 {
        rt.snapshot_920 = Snapshot920::default();
        return false;
    }
    if rt.camera_tracking_385e {
        return true;
    }
    rt.snapshot_920 = Snapshot920::default();
    if !(rt.tracking_installed
        && rt.global_history.initialized != 0
        && rt.global_history.ready != 0)
    {
        return false;
    }
    let count = rt.global_history.pose_count;
    let ty = rt.history_type;
    if !((2..=8).contains(&count)
        && ty != 23
        && ty != 19
        && (!rt.cache_valid || rt.cache_type != 19))
    {
        return false;
    }
    let (key, from_source) = snapshot_920_key(rt);
    let Some((slot_object, slot_count, slot_ts)) = slot else {
        return false;
    };
    if slot_object != key || !(2..=8).contains(&slot_count) {
        return false;
    }
    let mut snap = Snapshot920::default();
    snap.history = rt.global_history.clone();
    snap.object = slot_object;
    snap.type_tag = ty;
    snap.source_from_field8 = from_source as u8;
    snap.timestamp_lo = slot_ts as u32;
    snap.timestamp_hi = (slot_ts >> 32) as u32;
    // Types 8/14/18 extract object+200; 16/17 extract object+336; other
    // types keep v6 = dword_10090178 which the template just zeroed.
    let offset = match ty {
        8 | 14 | 18 => 200u32,
        16 | 17 => 336u32,
        _ => 0u32,
    };
    snap.aux_offset = offset;
    if offset != 0 {
        if let Some(v) = read_aux(offset) {
            snap.aux_value = v;
            snap.aux_valid = 1;
        }
    }
    let hi = snap.timestamp_hi as i32;
    snap.valid = (hi >= 0 && (hi > 0 || snap.timestamp_lo != 0)) as u8;
    let ok = snap.valid != 0;
    rt.snapshot_920 = snap;
    ok
}

/// Game-facing `0x1000B910`: refresh `unk_1008F920`.
fn refresh_snapshot_920(rt: &mut Runtime) -> bool {
    let Some(mode) = game_u32(GAME_GLOBAL_7C4BEC) else {
        rt.snapshot_920 = Snapshot920::default();
        return false;
    };
    if mode > 1 || rt.camera_tracking_385e {
        return build_snapshot_920(rt, mode, None, |_| None);
    }
    let (key, _) = snapshot_920_key(rt);
    let slot = snapshot_slot_info(rt, key);
    let object = rt.global_history.object;
    build_snapshot_920(rt, mode, slot, |offset| {
        read_u32_at(object as usize + offset as usize)
    })
}

/// Pure core of `0x1000C000`: restore `unk_1008F920` into the global history.
///
/// `mode_ok` is `sub_1000B880()` (`MEMORY[0x7C4BEC] <= 1`), `slot` is the
/// active module slot matching `snapshot.object` (with count and last
/// timestamp), and `current_aux` is `*(u32*)(object + aux_offset)` when the
/// snapshot has `aux_valid`.
#[allow(clippy::too_many_arguments)]
fn restore_snapshot_920(
    rt: &mut Runtime,
    object: u32,
    pose_type: u32,
    field4: u32,
    field8: u32,
    entry: Option<&CentralPoseEntry>,
    timestamp: i64,
    mode_ok: bool,
    slot: Option<(u32, u32, u64)>,
    current_aux: Option<u32>,
) -> bool {
    if !mode_ok {
        rt.snapshot_920 = Snapshot920::default();
        return false;
    }
    if !rt.camera_tracking_385e {
        return false;
    }
    let Some(e) = entry else {
        return false;
    };
    let snap = rt.snapshot_920.clone();
    // byte_1009017C is consumed before the validity test.
    rt.snapshot_920.valid = 0;
    if snap.valid == 0 {
        return false;
    }
    if e.object != object || e.pose_type != pose_type {
        return false;
    }
    if snap.type_tag != pose_type {
        return false;
    }
    if snap.history.object != object {
        return false;
    }
    if snap.source_from_field8 != 0 && e.field4 != snap.object {
        return false;
    }
    if snap.history.field4 != field4 || snap.history.field8 != field8 {
        return false;
    }
    if snap.history.aux_valid != 0 && (e.aux_valid == 0 || snap.history.aux_value != e.aux) {
        return false;
    }
    if type9_discontinuity(&snap.history, e) {
        return false;
    }
    if snap.aux_valid != 0 {
        match current_aux {
            Some(v) if v == snap.aux_value => {}
            _ => return false,
        }
    }
    let Some((slot_object, slot_count, slot_last_ts)) = slot else {
        return false;
    };
    if slot_object != snap.object || !(2..=8).contains(&slot_count) {
        return false;
    }
    let snap_count = snap.history.pose_count;
    if !(2..=8).contains(&snap_count) {
        return false;
    }
    let snap_last_ts = snap.history.timestamps[(snap_count - 1) as usize] as i64;
    let v10 = snap_last_ts.wrapping_add(slot_last_ts as i64);
    let saved_ts = (((snap.timestamp_hi as u64) << 32) | snap.timestamp_lo as u64) as i64;
    let delta = v10.wrapping_sub(saved_ts);
    if delta <= 0 || delta >= timestamp {
        return false;
    }
    if timestamp.wrapping_sub(delta) > rt.frequency / 16 {
        return false;
    }
    rt.global_history = snap.history.clone();
    shift_history_raw(&mut rt.global_history, delta);
    rt.global_history.out_flags = 0;
    rt.context_ready = false;
    rt.global_history.byte_100 = 0;
    rt.context_applied = false;
    rt.history_type = pose_type;
    let count = rt.global_history.pose_count;
    if count < 2 {
        return false;
    }
    rt.timeline.render_t0 = rt.global_history.timestamps[(count - 2) as usize] as i64;
    rt.timeline.render_t1 = delta;
    rt.qword_986c8 = delta;
    rt.timeline.transition_stage = 3;
    rt.instance_count = 0;
    rt.camera_tracking_385e = false;
    reset_cache_104_template(rt);
    rt.visual_base_valid = false;
    true
}

/// Game-facing `0x1000C000` call used by `0x1000DA90`.
fn try_restore_snapshot_920(
    rt: &mut Runtime,
    object: u32,
    pose_type: u32,
    field4: u32,
    field8: u32,
    entry: Option<&CentralPoseEntry>,
    timestamp: i64,
) -> bool {
    let mode_ok = game_u32(GAME_GLOBAL_7C4BEC)
        .map(|m| m <= 1)
        .unwrap_or(false);
    if !mode_ok {
        rt.snapshot_920 = Snapshot920::default();
        return false;
    }
    if !rt.camera_tracking_385e || entry.is_none() {
        return false;
    }
    let slot = snapshot_slot_info(rt, rt.snapshot_920.object);
    let current_aux = if rt.snapshot_920.aux_valid != 0 {
        let offset = rt.snapshot_920.aux_offset as usize;
        read_u32_at(object as usize + offset)
    } else {
        None
    };
    restore_snapshot_920(
        rt,
        object,
        pose_type,
        field4,
        field8,
        entry,
        timestamp,
        true,
        slot,
        current_aux,
    )
}

/// Reset the 104-byte camera cache template (used by `0x1000C000` and
/// `0x1000C5D0` reset paths).
fn reset_cache_104_template(rt: &mut Runtime) {
    rt.cache_valid = false;
    rt.context_cache_valid = false;
    rt.cache_obj = 0;
    rt.cache_type = 0xFFFF_FFFF;
    rt.cache_effective_type = 0xFFFF_FFFF;
    rt.cache_timestamp = 0;
    rt.cache_prev_slot = 0;
    rt.cache_prev_value = 0;
    rt.cache_prev_count = 0;
    rt.cache_transition = false;
    rt.cache_interpolated = false;
    rt.cache_aux_flag = false;
    rt.cache_alpha = 0.0;
    rt.cache_extra = 0;
    rt.cache_pose = [0.0; 12];
    rt.context_cache_interpolated = false;
    rt.context_cache_timestamp = 0;
    rt.context_cache_type = 0;
}

// ---------------------------------------------------------------------------
// 0x1000C620: 4x2144 snapshot table maintenance.
// ---------------------------------------------------------------------------

fn update_snapshots_with(
    rt: &mut Runtime,
    sim_time: i64,
    mode: u32,
    primaries: [Option<(u32, bool)>; 2],
) {
    let v0 = if mode == 1 { 1usize } else { 2usize };
    for slot in 0..2 {
        let obj = if slot >= v0 {
            None
        } else {
            match primaries[slot] {
                Some((_, true)) => continue, // type 19 skips the whole slot
                Some((obj, false)) => Some(obj),
                None => None,
            }
        };
        for k in 0..2 {
            let entry = &mut rt.snapshots[slot * 2 + k];
            if entry.history.initialized == 0 {
                continue;
            }
            match obj {
                None => {
                    *entry = snapshot_template();
                }
                Some(object) => {
                    if entry.object != 0 && entry.object != object {
                        *entry = snapshot_template();
                    } else if entry.timestamp == 0 {
                        entry.timestamp = sim_time as u64;
                        entry.object = object;
                    }
                }
            }
        }
    }
}

/// `0x1000C620` game-facing wrapper.
fn update_snapshots(rt: &mut Runtime, sim_time: i64) {
    let mode = game_u32(GAME_GLOBAL_7C4BEC).unwrap_or(0);
    let mut primaries = [None; 2];
    for slot in 0..2 {
        let object = game_u32(0x661950 + 4 * slot).unwrap_or(0);
        if object == 0 {
            primaries[slot] = None;
        } else {
            let is_type19 = read_u32_at(object as usize) == Some(19);
            primaries[slot] = Some((object, is_type19));
        }
    }
    update_snapshots_with(rt, sim_time, mode, primaries);
}

// ---------------------------------------------------------------------------
// 0x10011FC0 instance selection and pose queries.
// ---------------------------------------------------------------------------

/// `0x10011FC0`: select the first instance whose timestamp is strictly
/// greater than `query_ts`; otherwise fall back to the global history.
///
/// Returns `(history, effective_type, selected_instance)`.  The global
/// fallback preserves the input type (`*v2` is only written on a hit).
/// Retail gates: tracking installed, `input_type != 23`, `dword_100944F0 != 23`
/// (`rt.history_type`), and `dword_110B2A18 != 0` (`rt.instance_count`).
fn select_instance_ref<'a>(
    rt: &'a Runtime,
    query_ts: i64,
    input_type: u32,
) -> (&'a PoseHistory, u32, bool) {
    if !rt.tracking_installed || input_type == 23 || rt.history_type == 23 || rt.instance_count == 0
    {
        return (&rt.global_history, input_type, false);
    }
    let count = rt.instance_count.min(8) as usize;
    for i in 0..count {
        if query_ts < rt.instances[i].timestamp as i64 {
            return (&rt.instances[i].history, rt.instances[i].pose_type, true);
        }
    }
    (&rt.global_history, input_type, false)
}

/// Query a pose history at `timestamp` using `0x10010150` + `0x1000FD60`
/// (main ring only; V2 extrapolation belongs to `0x10010330`).
fn sample_history_pose(history: &PoseHistory, timestamp: i64) -> Option<(Pose12, f64)> {
    let count = history.pose_count;
    if count == 0 || count > 8 {
        return None;
    }
    let interval = PoseHistory::locate_interval(&history.timestamps, count as usize, timestamp)?;
    let pose = if interval.lo == interval.hi {
        Pose12(history.poses_a[interval.hi as usize])
    } else {
        Pose12::interpolate(
            &Pose12(history.poses_a[interval.hi as usize]),
            &Pose12(history.poses_a[interval.lo as usize]),
            interval.alpha,
        )
    };
    Some((pose, interval.alpha))
}

fn tick_interval_for(rt: &Runtime, frequency: i64) -> i64 {
    pose::tick_interval(
        frequency,
        rt.vehicle_render_local_interpolation,
        gameplay_mode_2(),
    )
}

/// `0x1000B780(object)` lookup used by `0x10012640` for the module history
/// keyed by `history.field8`.
fn find_module_history_by_object(rt: &Runtime, object: u32) -> Option<&PoseHistory> {
    if object == 0 {
        return None;
    }
    rt.module_slots.iter().enumerate().find_map(|(i, slot)| {
        if (rt.module_active[i] || slot.initialized != 0) && slot.object == object {
            Some(slot)
        } else {
            None
        }
    })
}

/// Retail `0x10013080`: rebuild an empty destination history (the history of
/// the snapshot passed in ECX by `0x10013560`) from the last instance
/// snapshot.
///
/// Gates: `dest.pose_count == 0`; `instance_count` in 1..=8; the last
/// instance (`instances[instance_count - 1]`) has initialized/ready history
/// and `pose_count` 1..=8; `pose_type` is neither 19 nor 23; its last
/// timestamp is strictly older than `timestamp` but no more than
/// `frequency/32` behind.  Up to the last 6 entries are replayed: for each
/// entry timestamp `T[i]`, query `0x10011CB0(instance, T[i] + dt)`, apply
/// `0x10012530(instance, pose, T[i])`, rebuild orientation with
/// `0x10012640(instance, pose_type, T[i] + dt)` (module looked up by
/// `history.field8`), then insert the pose at `T[i]` into `dest`
/// (`0x1000CB50`-style append/equal/shift/clear semantics).  Returns whether
/// the gate passed.
fn rebuild_history_from_instance_13080(
    dest: &mut PoseHistory,
    rt: &Runtime,
    timestamp: i64,
) -> bool {
    if dest.pose_count != 0 {
        return false;
    }
    if rt.instance_count == 0 || rt.instance_count > 8 {
        return false;
    }
    let idx = (rt.instance_count - 1) as usize;
    let Some(inst) = rt.instances.get(idx) else {
        return false;
    };
    if inst.history.initialized == 0 || inst.history.ready == 0 {
        return false;
    }
    let count = inst.history.pose_count;
    if count == 0 || count > 8 {
        return false;
    }
    let pose_type = inst.pose_type;
    if pose_type == 19 || pose_type == 23 {
        return false;
    }
    let last_ts = inst.history.timestamps[(count - 1) as usize] as i64;
    if !(last_ts < timestamp && timestamp.wrapping_sub(last_ts) <= rt.frequency / 32) {
        return false;
    }
    let start = if count > 6 { (count - 6) as usize } else { 0 };
    let end = count as usize;
    if start >= end {
        return false;
    }
    let module = find_module_history_by_object(rt, inst.history.field8);
    let vehicle = rt.vehicle_render_local_interpolation;
    for i in start..end {
        let t = inst.history.timestamps[i] as i64;
        // v21 < 0 || (v21 <= 0 && v9 == 0): reject non-positive timestamps.
        if t <= 0 {
            continue;
        }
        let dt = tick_interval_for(rt, rt.frequency);
        let Some((mut pose, _alpha)) = sample_11cb0(
            rt,
            &inst.history,
            inst.history.object,
            pose_type,
            t.wrapping_add(dt),
            true,
        ) else {
            continue;
        };
        let _ = apply_v1_offset(&inst.history, &mut pose, t);
        let dt2 = tick_interval_for(rt, rt.frequency);
        let _ = crate::pose_vehicle::reconstruct_orientation_12640(
            &inst.history,
            module,
            pose_type,
            t.wrapping_add(dt2),
            &mut pose,
            rt.frequency,
            vehicle,
            gameplay_mode_2(),
        );
        let _ = insert_ring_pose(dest, &pose, t, false, 0, 0, None, None, None, None);
    }
    true
}

/// `0x10011CB0` main-ring query (approximation: the type-specific
/// 0x10011130/0x10010790/0x10010E00 stages are replaced by the generic ring
/// interpolation; the count-1 and type-23 double-step rules are preserved).
fn find_module_history<'a>(rt: &'a Runtime, history: &PoseHistory) -> Option<&'a PoseHistory> {
    let key = history.field4;
    if key == 0 {
        return None;
    }
    rt.module_slots
        .iter()
        .find(|slot| slot.initialized != 0 && slot.object == key)
}

fn sample_11cb0(
    rt: &Runtime,
    history: &PoseHistory,
    target_object: u32,
    input_type: u32,
    timestamp: i64,
    selected_instance: bool,
) -> Option<(Pose12, f64)> {
    if history.initialized == 0 || history.object != target_object {
        return None;
    }
    if !selected_instance && rt.history_type != input_type {
        return None;
    }
    if timestamp <= 0 || rt.frequency < 64 || history.pose_count == 0 || history.pose_count > 8 {
        return None;
    }
    let count = history.pose_count;
    if count == 1 && history.ready == 0 {
        return None;
    }
    let tick = tick_interval_for(rt, rt.frequency);
    let vehicle = rt.vehicle_render_local_interpolation;
    let module = find_module_history(rt, history);
    let dt = if count == 1 {
        tick
    } else if input_type == 23
        && rt.pause_cache.object == target_object
        && rt.pause_cache.virtual_ts > 0
    {
        3 * (rt.frequency / 128)
    } else {
        tick
    };
    let query_ts = timestamp.wrapping_sub(dt);

    // 0x10011CB0 count == 1: 0x10011130 first; if it fails use poses_a[0]
    // and run the 0x10010E00 extrapolation.
    if count == 1 {
        let mut pose = Pose12(history.poses_a[0]);
        let mut applied = false;
        if let Some(module) = module {
            if let Some((out, _)) = crate::pose_vehicle::interpolate_11130(
                history, module, input_type, query_ts, tick, vehicle,
            ) {
                pose = out;
                applied = true;
            }
            if !applied {
                let _ = crate::pose_vehicle::extrapolate_10e00(
                    history, module, input_type, query_ts, &mut pose, vehicle,
                );
            }
        }
        return Some((pose, 1.0));
    }

    // 0x10011130 (types 1/2/7/24) and 0x10010790 (types 4/6) before the
    // generic main-ring fallback.
    if let Some(module) = module {
        if let Some(result) = crate::pose_vehicle::interpolate_11130(
            history, module, input_type, query_ts, tick, vehicle,
        ) {
            return Some(result);
        }
        if let Some(result) = crate::pose_vehicle::interpolate_10790(
            history,
            module,
            input_type,
            query_ts,
            rt.frequency,
            vehicle,
        ) {
            return Some(result);
        }
    }

    // Generic fallback: 0x10010150 interval over the main ring, 0x1000FD60
    // interpolation, at_end -> last pose with alpha 1.0, at_start ->
    // 0x10010E00 extrapolation.
    let interval = PoseHistory::locate_interval(&history.timestamps, count as usize, query_ts)?;
    if interval.at_end {
        return Some((Pose12(history.poses_a[(count - 1) as usize]), 1.0));
    }
    let mut pose = if interval.lo == interval.hi {
        Pose12(history.poses_a[interval.lo as usize])
    } else {
        let newer = Pose12(history.poses_a[interval.hi as usize]);
        let older = Pose12(history.poses_a[interval.lo as usize]);
        Pose12::interpolate(&newer, &older, interval.alpha)
    };
    if interval.at_start {
        if let Some(module) = module {
            let _ = crate::pose_vehicle::extrapolate_10e00(
                history, module, input_type, query_ts, &mut pose, vehicle,
            );
        }
    }
    Some((pose, interval.alpha))
}

/// Apply the `0x10012530` V1 position offset at `query_ts`.
fn apply_v1_offset(history: &PoseHistory, pose: &mut Pose12, query_ts: i64) -> bool {
    let count = history.v1_count.min(8) as usize;
    if count == 0 {
        return false;
    }
    let Some(interval) = PoseHistory::locate_interval(&history.t1, count, query_ts) else {
        return false;
    };
    let lo = history.v1[interval.lo as usize];
    let hi = history.v1[interval.hi as usize];
    for i in 0..3 {
        let value = (hi[i] as f64 - lo[i] as f64) * interval.alpha + lo[i] as f64;
        pose.0[i] = (pose.0[i] as f64 + value) as f32;
    }
    true
}

/// `0x10012D10`: lens/projection ratio for the selected instance.
///
/// Returns `None` unless the selected history is initialized/ready, the type
/// is neither 19 nor 23, its count is 1..=8, the last scalar-1 value is valid
/// (and equals `camera_lens` when the history object is the active camera),
/// the interval endpoints are valid, and `pose::lens_ratio_12d10` accepts the
/// interpolated lens values.
fn projection_ratio_12d10(
    history: &PoseHistory,
    pose_type: u32,
    camera_object: u32,
    camera_lens: f32,
    query_ts: i64,
) -> Option<[f32; 2]> {
    if history.initialized == 0 || history.ready == 0 {
        return None;
    }
    if pose_type == 19 || pose_type == 23 {
        return None;
    }
    let count = history.pose_count;
    if !(1..=8).contains(&count) {
        return None;
    }
    if !(camera_lens.is_finite() && camera_lens >= 0.0 && camera_lens < 100_000.0) {
        return None;
    }
    let last = (count - 1) as usize;
    if history.scalar1_valid[last] == 0 {
        return None;
    }
    if history.object == camera_object && f32::from_bits(history.scalar1[last]) != camera_lens {
        return None;
    }
    let interval = PoseHistory::locate_interval(&history.timestamps, count as usize, query_ts)?;
    if history.scalar1_valid[interval.lo as usize] == 0
        || history.scalar1_valid[interval.hi as usize] == 0
    {
        return None;
    }
    let lo = f32::from_bits(history.scalar1[interval.lo as usize]);
    let hi = f32::from_bits(history.scalar1[interval.hi as usize]);
    pose::lens_ratio_12d10(Some(lo), Some(hi), interval.alpha, camera_lens, 1.0, -1.0)
}

/// Apply the `0x10014210` projection factor to the current `0x5B0950/54`
/// values and validate finite/magnitude bounds (`|v| >= 1e-4 && < 100000`).
fn apply_projection_scale(h: f32, v: f32, ratio: f32) -> Option<(f32, f32)> {
    if !ratio.is_finite() {
        return None;
    }
    let new_h = ratio * h;
    let new_v = ratio * v;
    let valid = |x: f32| {
        x.is_finite() && x.abs() >= pose::constants::LENS_EPS && x.abs() < pose::constants::LENS_MAX
    };
    if valid(new_h) && valid(new_v) {
        Some((new_h, new_v))
    } else {
        None
    }
}

/// `0x1000C9E0`-style camera object for one of the 2 slots without the
/// type-19 secondary fallback (secondary preferred, then primary).
fn camera_slot_object(slot: u32) -> u32 {
    let secondary = game_u32(0x661958 + 4 * slot as usize).unwrap_or(0);
    if secondary != 0 {
        secondary
    } else {
        game_u32(0x661950 + 4 * slot as usize).unwrap_or(0)
    }
}

/// `0x1000B7B0(context)` in the post-context writeback: the slot comes from
/// `context+4 & 1` (when the global mode is 1), then the primary object at
/// `0x661950[slot]` is checked for type 19.
fn context_current_is_type19(context: usize) -> bool {
    let mode = game_u32(GAME_GLOBAL_7C4BEC).unwrap_or(0);
    let mut slot = read_u32_at(context + 4).unwrap_or(0) & 1;
    if mode != 1 {
        slot = 0;
    }
    let object = game_u32(0x661950 + 4 * slot as usize).unwrap_or(0);
    object != 0 && read_u32_at(object as usize) == Some(19)
}

/// Write an f32 to a game global virtual address (guarded).
fn write_f32_va(va: usize, value: f32) -> bool {
    let Some(addr) = game_va(va) else {
        return false;
    };
    write_bytes_at(addr, &value.to_le_bytes())
}

/// `0x1001A860` hook target: `0x1000ADB0`.
pub fn on_sim_tick() {
    let mut rt = lock();
    // byte_110B385C = 0: the sampling gate is only re-armed by 0x10008F30.
    rt.central.gate = false;
    let Some(frequency) = ensure_frequency(&mut rt) else {
        return;
    };
    let Some(now) = query_counter() else {
        return;
    };
    if rt.last_boundary_qpc > 0 && now >= rt.last_boundary_qpc {
        let gap = now - rt.last_boundary_qpc;
        if gap > frequency / 4 {
            let gap_ms = ((gap as i128 * 1000) / frequency as i128) as i64;
            crate::log_line(format!(
                "[PERF][NFS4_CLOCK_BOUNDARY] simulation callback gap={gap_ms} ms; visual timestamps queued for rebase."
            ));
            rt.sim_state.rebase_pending = true;
            rt.timeline.sim_time = 0;
            rt.timeline.sim_prev = 0;
            rt.timeline.sim_window = 0;
            rt.visual_ts = 0;
        }
    }
    rt.last_boundary_qpc = now;
    let sim_tick = game_u32(GAME_SIM_TICK).unwrap_or(0) as i64;

    // 0x1000A880 canonical visual timeline (byte_11098284 = UncappedFPS).
    let state = game_state_bytes();
    let state_changed = rt.state_snapshot_valid && state != rt.state_snapshot;
    rt.state_snapshot = state;
    rt.state_snapshot_valid = true;
    let canonical_visual = rt.canonical_visual_timeline;
    let canonical = pose::canonical_tick(
        &mut rt.canonical,
        canonical_visual,
        state_changed,
        sim_tick,
        now,
        frequency,
    );
    let timestamp = canonical.timestamp;
    if canonical.reset_flag {
        rt.sim_state.rebase_pending = true;
        rt.timeline.sim_time = 0;
        rt.timeline.sim_prev = 0;
        rt.timeline.sim_window = 0;
        rt.visual_ts = 0;
    }

    // 0x1000A320 rebase/grace.
    let sim_result = pose::sim_timestamp(&mut rt.sim_state, timestamp, frequency);
    if sim_result.pending_cleared {
        apply_rebase(&mut rt, timestamp, frequency);
    }

    // 0x1000ADB0 timeline update: qword_110CF710 = interval,
    // qword_110990E8 = previous qword_110CF778, qword_110CF778 = ts.
    let interval = pose::boundary_interval(rt.timeline.sim_time, timestamp, frequency);
    rt.timeline.sim_prev = rt.timeline.sim_time;
    rt.timeline.sim_window = interval;
    rt.timeline.sim_time = timestamp;
    rt.timeline.frequency = frequency;
    rt.visual_ts = timestamp;

    // Retail 0x1000ADB0 order after the timeline update:
    //   0x1000CF10 -> 0x1000DA90 -> 0x1000C620 -> 0x1000ABA0 ->
    //   0x10016BF0 -> 0x10016670.
    // 0x1000CF10 module-slot sampling (vehicle local interpolation is only
    // active when UncappedFPS=1); its V2 append also covers 0x1000ABA0.
    update_module_slots(&mut rt, timestamp);
    let tick = tick_interval_for(&rt, frequency);
    let camera = build_da90_camera(&rt);
    da90_core(&mut rt, timestamp, sim_tick as u32, frequency, tick, camera);
    update_snapshots(&mut rt, timestamp);
    // 0x10016BF0 (1024x48 + 64x52 history tables) and 0x10016670
    // (600x184 vehicle history table).
    crate::pose_vehicle::on_sim_tick(
        timestamp,
        rt.vehicle_render_local_interpolation,
        rt.tire_spray_enabled,
        frequency,
    );
}

// ---------------------------------------------------------------------------
// Pre/post context interpolation and writeback (0x10019D60 / 0x10018DA0 /
// 0x10014210).
// ---------------------------------------------------------------------------

fn read_camera_pose(object: u32) -> Option<Pose12> {
    let bytes = read_bytes_at(object as usize, Pose12::CAMERA_OBJECT_BYTES)?;
    Pose12::from_camera_object(&bytes)
}

/// `0x1000C5D0`: clear the context cache / ready flag (type-19 transition).
///
/// Retail also drops `dword_110B2A18` when the active instance snapshot has
/// its validity bytes cleared; those validity bytes live in the
/// `0x1008F9B0`/`0x1008FA7C` snapshot tables that are not modelled, so the
/// approximation clears the instance count when no instance is initialised.
fn clear_context_c05d0(rt: &mut Runtime) {
    rt.context_ready = false;
    rt.global_history.out_flags = 0;
    rt.cache_valid = false;
    rt.context_cache_valid = false;
    rt.visual_base_valid = false;
    if rt.instance_count != 0 {
        let idx = (rt.instance_count.min(8) - 1) as usize;
        if rt.instances[idx].history.initialized == 0 || rt.instances[idx].history.ready == 0 {
            rt.instance_count = 0;
        }
    }
}

fn store_cache_104(
    rt: &mut Runtime,
    object: u32,
    pose_type: u32,
    effective_type: u32,
    timestamp: i64,
    prev_slot: u32,
    prev_value: u32,
    prev_count: u32,
    transition: bool,
    interpolated: bool,
    aux_flag: bool,
    alpha: f64,
    extra: i64,
    pose: &Pose12,
) {
    rt.cache_valid = true;
    rt.cache_obj = object;
    rt.cache_type = pose_type;
    rt.cache_effective_type = effective_type;
    rt.cache_timestamp = timestamp;
    rt.cache_prev_slot = prev_slot;
    rt.cache_prev_value = prev_value;
    rt.cache_prev_count = prev_count;
    rt.cache_transition = transition;
    rt.cache_interpolated = interpolated;
    rt.cache_aux_flag = aux_flag;
    rt.cache_alpha = alpha;
    rt.cache_extra = extra;
    rt.cache_pose = pose.0;
    // Legacy mirrors kept for diagnostics.
    rt.context_cache_valid = true;
    rt.context_cache_interpolated = interpolated;
    rt.context_cache_timestamp = timestamp;
    rt.context_cache_type = pose_type;
}

fn pre_context_fail(rt: &mut Runtime) {
    if rt.central_sampling_enabled {
        rt.context_ready = false;
        rt.global_history.out_flags &= 0xFF00;
    } else {
        reset_state_locked(rt);
    }
}

/// `0x10018DA0` central branch (`byte_110A5178 != 0`): cache lookup,
/// `0x10011FC0` instance selection, `0x10011CB0` query and the 104-byte cache
/// update.  Type-specific `0x10011130`/`0x10010790`/`0x10010E00` stages are
/// approximated by the generic ring interpolation (see `sample_11cb0`).
fn pre_context_central(
    rt: &mut Runtime,
    object: u32,
    pose_type: u32,
    raw_pose: &Pose12,
    timestamp: i64,
    tick: i64,
    _frequency: i64,
) {
    // 0x10018DA0 line 170: active central branch entry counter.
    if rt.frame_probe_enabled {
        rt.w70[0] = rt.w70[0].wrapping_add(1);
    }
    let count = rt.global_history.pose_count;
    let (prev_slot, prev_value) = if (1..=8).contains(&count) {
        let ts = rt.global_history.timestamps[(count - 1) as usize];
        ((ts & 0xFFFF_FFFF) as u32, (ts >> 32) as u32)
    } else {
        (0, 0)
    };
    let cache_hit = rt.cache_valid
        && rt.cache_obj == object
        && rt.cache_type == pose_type
        && rt.cache_timestamp == timestamp
        && rt.cache_prev_slot == prev_slot
        && rt.cache_prev_value == prev_value
        && rt.cache_prev_count == count;
    let history_high = (rt.global_history.out_flags & 0xFF00) != 0;
    if cache_hit {
        let interpolated = rt.cache_interpolated;
        let cache_alpha = rt.cache_alpha;
        rt.context_pose = rt.cache_pose;
        rt.global_history.out_pose = rt.cache_pose;
        if rt.cache_transition {
            // LABEL_67: word_110CF2EC = 257, byte_110CEB7E = 0,
            // byte_110B3884 = 1.
            frame_probe_note_activated(rt, cache_alpha);
            rt.context_ready = true;
            rt.global_history.out_flags = 0x0101;
            rt.context_applied = false;
            rt.visual_base_valid = true;
            if interpolated {
                frame_probe_note_fallback(rt);
            }
            return;
        }
        // Cache hit with byte_100944AC == 0: only the fallback block can set
        // the ready flag when cached byte_100944AD is false.
        let mut v14 = interpolated;
        if !interpolated {
            let v87 =
                history_high && rt.global_history.object == object && rt.history_type == pose_type;
            let grace = rt.visual_base_valid
                && rt.sim_state.grace_until > 0
                && timestamp <= rt.sim_state.grace_until;
            if !(rt.tracking_installed || (!v87 && !grace && object == 0)) {
                v14 = true;
            } else {
                // goto LABEL_94: ready/applied untouched, no LABEL_95 count.
                return;
            }
        }
        rt.context_applied = false;
        rt.context_ready = true;
        rt.global_history.out_flags = (rt.global_history.out_flags & 0xFF00) | 1;
        if v14 {
            frame_probe_note_fallback(rt);
        }
        return;
    }

    // Cache miss: 0x10018DA0 computes v18, selects the instance and queries
    // 0x10011CB0.
    let mode_is_one = game_u32(GAME_GLOBAL_7C4BEC) == Some(1);
    let slot =
        CentralPoseTable::lookup_slot(mode_is_one, game_u32(GAME_GLOBAL_828FEC).unwrap_or(0));
    let entry_present = rt
        .central
        .lookup_with_tracking(object, pose_type, slot, rt.tracking_installed)
        .is_some();
    let field4 = object_field4(object, pose_type);
    let v18 = rt.tracking_installed
        && pose_type != 23
        && rt.history_type != 23
        && !entry_present
        && rt.global_history.initialized != 0
        && rt.global_history.ready != 0
        && (rt.global_history.object != object
            || rt.history_type != pose_type
            || rt.global_history.field4 != field4);
    let effective_type = if v18 { rt.history_type } else { pose_type };
    let query_ts = timestamp.wrapping_sub(tick);
    let (selected, _selected_type, selected_instance) =
        select_instance_ref(rt, query_ts, effective_type);
    let selected = selected.clone();
    let target_object = if selected_instance || v18 {
        selected.object
    } else {
        object
    };
    let mut out_pose = Pose12(rt.context_pose);
    let mut out_alpha = 0.0f64;
    let out_extra = 0i64;
    let mut interpolated = false;
    let mut new_sample = false;
    if !(rt.tracking_installed && rt.camera_tracking_385e && pose_type != 23) {
        if let Some((pose, alpha)) = sample_11cb0(
            rt,
            &selected,
            target_object,
            effective_type,
            timestamp,
            selected_instance,
        ) {
            out_pose = pose;
            out_alpha = alpha;
            new_sample = true;
            // LABEL_67: pose produced by 0x10011CB0.
            frame_probe_note_activated(rt, out_alpha);
            rt.context_pose = out_pose.0;
            rt.global_history.out_pose = out_pose.0;
            rt.context_ready = true;
            rt.global_history.out_flags = 0x0101;
            rt.context_applied = false;
            rt.visual_base_valid = true;
            store_cache_104(
                rt,
                object,
                pose_type,
                effective_type,
                timestamp,
                prev_slot,
                prev_value,
                count,
                new_sample,
                interpolated,
                false,
                out_alpha,
                out_extra,
                &out_pose,
            );
            return;
        }
    }
    let v87 = history_high && rt.global_history.object == object && rt.history_type == pose_type;
    let grace = rt.visual_base_valid
        && rt.sim_state.grace_until > 0
        && timestamp <= rt.sim_state.grace_until;
    if !(rt.tracking_installed || (!v87 && !grace && object == 0)) {
        out_pose = *raw_pose;
        interpolated = true;
        rt.context_pose = out_pose.0;
        rt.global_history.out_pose = out_pose.0;
        rt.context_ready = true;
        rt.global_history.out_flags = (rt.global_history.out_flags & 0xFF00) | 1;
        rt.context_applied = false;
        frame_probe_note_fallback(rt);
    }
    if new_sample || interpolated {
        store_cache_104(
            rt,
            object,
            pose_type,
            effective_type,
            timestamp,
            prev_slot,
            prev_value,
            count,
            new_sample,
            interpolated,
            false,
            out_alpha,
            out_extra,
            &out_pose,
        );
    } else {
        rt.cache_valid = false;
        rt.context_cache_valid = false;
    }
    rt.context_pose = out_pose.0;
    rt.global_history.out_pose = out_pose.0;
}

/// `0x10018DA0` legacy path (`byte_110A5178 == 0`, `byte_110984B4 != 0`).
/// Final config never enters this state (`B4 = A5178 = UncappedFPS`); a
/// simplified ring query at `timestamp - tick` is kept for completeness.
fn pre_context_legacy(rt: &mut Runtime, raw_pose: &Pose12, timestamp: i64, tick: i64) {
    let query_ts = timestamp.wrapping_sub(tick);
    let out_pose = sample_history_pose(&rt.global_history, query_ts)
        .map(|(pose, _)| pose)
        .unwrap_or(*raw_pose);
    rt.context_pose = out_pose.0;
    rt.global_history.out_pose = out_pose.0;
    rt.context_ready = true;
    rt.global_history.out_flags = (rt.global_history.out_flags & 0xFF00) | 1;
    rt.context_applied = false;
}

/// `0x10019C30` -> `0x10018DA0(context)` core.  Called from the pre-context
/// hook before `0x10019CC0`; `context` is `MEMORY[0x828FE8]`.
pub fn on_pre_context(_context: usize) {
    let mut rt = lock();
    if !rt.camera_interpolation_enabled {
        // UncappedFPS=0: 0x10018DA0 returns after the telemetry call with
        // byte_110984B4 == 0; this driver keeps it a strict no-op.
        return;
    }
    rt.context_applied = false; // byte_110CEB7E = 0
    let Some((object, pose_type)) = active_camera() else {
        pre_context_fail(&mut rt);
        return;
    };
    let Some(raw_pose) = read_camera_pose(object) else {
        pre_context_fail(&mut rt);
        return;
    };
    let Some(now) = query_counter() else {
        pre_context_fail(&mut rt);
        return;
    };
    let Some(frequency) = ensure_frequency(&mut rt) else {
        return;
    };
    if rt.central_sampling_enabled && current_is_type19() {
        if rt.visual_ts <= 0 {
            rt.visual_ts = now;
        }
        clear_context_c05d0(&mut rt);
        return;
    }
    if rt.tracking_installed && pose_type == 23 && !rt.camera_tracking_385e {
        // 0x1000B910 runs before byte_110B385E is armed.
        let _ = refresh_snapshot_920(&mut rt);
        rt.camera_tracking_385e = true;
        rt.instance_count = 0;
        rt.cache_valid = false;
        rt.context_cache_valid = false;
    }
    // 0x10018DA0 lines 144-165: presentation-coherent camera uses the
    // canonical visual timestamp; otherwise (or when it is not positive)
    // fall back to 0x1000B690 (pause-cache smoothing / 0x1000B540).
    let timestamp = if !rt.presentation_coherent_camera {
        b690(&mut rt, object, pose_type, now)
    } else if rt.visual_ts > 0 {
        rt.visual_ts
    } else {
        let ts = b690(&mut rt, object, pose_type, now);
        rt.visual_ts = ts;
        ts
    };
    let tick = tick_interval_for(&rt, frequency);
    if rt.central_sampling_enabled {
        pre_context_central(
            &mut rt, object, pose_type, &raw_pose, timestamp, tick, frequency,
        );
    } else {
        pre_context_legacy(&mut rt, &raw_pose, timestamp, tick);
    }
}

/// `0x10014210` post-context writeback.  `context` points at `dword_828FE8`
/// (retail saves `&dword_828FE8` in EAX before calling the original).
pub fn on_post_context(context: usize) {
    let _ = on_post_context_inner(context);
}

/// `0x10013560`: early pose refresh from the 4x2144 snapshot table.
///
/// Handles the type-19 link-object path (snapshot reset/refresh with
/// `sub_1000CB50` plus `0x10010330`/`0x10012030`) and the non-type-19 path
/// that reuses a snapshot built by an earlier call or `0x1000C620`.  On a
/// snapshot reset the retail `0x10013080` rebuild populates the fresh
/// history from the last instance snapshot.
fn early_refresh_13560(rt: &mut Runtime, context: usize) -> bool {
    if context == 0
        || !rt.camera_interpolation_enabled
        || !rt.simulation_timing_enabled
        || rt.timeline.sim_time <= 0
        || rt.visual_ts <= 0
        || rt.frequency <= 0
    {
        return false;
    }
    let Some(mode) = read_u32_at(context) else {
        return false;
    };
    if mode > 1 {
        return false;
    }
    let global_mode = game_u32(GAME_GLOBAL_7C4BEC).unwrap_or(0);
    let slot_flag = if global_mode == 1 {
        read_u32_at(context + 4).unwrap_or(0) & 1
    } else {
        0
    };
    let primary = game_u32(0x661950 + 4 * slot_flag as usize).unwrap_or(0);
    let secondary = game_u32(0x661958 + 4 * slot_flag as usize).unwrap_or(0);
    if primary == 0 {
        return false;
    }
    if secondary != 0 && read_u32_at(secondary as usize) == Some(23) {
        return false;
    }
    let idx = (2 * slot_flag + mode) as usize;
    if idx >= rt.snapshots.len() {
        return false;
    }
    let primary_type = read_u32_at(primary as usize).unwrap_or(0);
    let tick = pose::tick_interval(
        rt.frequency,
        rt.vehicle_render_local_interpolation,
        gameplay_mode_2(),
    );
    let query_ts = rt.visual_ts.wrapping_sub(tick);
    let (v56, v59) = if primary_type == 19 {
        let link = game_u32(0x660E88 + 4 * slot_flag as usize).unwrap_or(0);
        if link == 0 {
            return false;
        }
        let ty = read_u32_at(link as usize + 368).unwrap_or(0);
        (link, ty)
    } else {
        let snap = &rt.snapshots[idx];
        if snap.history.initialized == 0 {
            return false;
        }
        if snap.timestamp == 0
            || snap.object != primary
            || snap.secondary_object != secondary
            || query_ts >= snap.timestamp as i64
        {
            rt.snapshots[idx] = snapshot_template();
            return false;
        }
        (snap.base_object, snap.pose_type)
    };
    if v56 == 0 {
        return false;
    }
    if !(1..=31).contains(&v59) {
        return false;
    }
    let Some(bytes) = read_bytes_at(context + 8, 48) else {
        return false;
    };
    let mut pose = [0.0f32; 12];
    for (i, slot) in pose.iter_mut().enumerate() {
        let b = &bytes[4 * i..4 * i + 4];
        *slot = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if !slot.is_finite() {
            return false;
        }
    }
    if mode == 1 {
        for index in [3usize, 4, 5, 9, 10, 11] {
            pose[index] = -pose[index];
        }
    }
    let sim_time = rt.timeline.sim_time;
    let v57 = (sim_time & 0xFFFF_FFFF) as u32;
    let v60 = (sim_time >> 32) as u32;
    let mut final_ts = sim_time;
    if primary_type == 19 {
        let mut reset = false;
        {
            let snap = &rt.snapshots[idx];
            if snap.history.initialized == 0
                || snap.history.object != primary
                || snap.timestamp != 0
                || snap.pose_type != v59
                || snap.base_object != v56
                || snap.secondary_object != secondary
            {
                reset = true;
            } else {
                let snap_ts = snap.timestamp as i64;
                let hi = (snap_ts >> 32) as i32;
                if hi >= 0 && (hi > 0 || (snap_ts as u32) != 0) {
                    if sim_time >= snap_ts {
                        let diff = sim_time.wrapping_sub(snap_ts);
                        if diff <= rt.frequency / 4 {
                            final_ts = sim_time;
                        } else {
                            reset = true;
                        }
                    } else {
                        reset = true;
                    }
                }
            }
        }
        if reset {
            let mut snap = snapshot_template();
            snap.history.initialized = 1;
            snap.history.object = primary;
            snap.base_object = v56;
            snap.pose_type = v59;
            snap.secondary_object = secondary;
            // 0x13080: ECX = the snapshot history (empty after the template),
            // stack argument = the 64-bit timestamp (sim_time).
            let _ = rebuild_history_from_instance_13080(&mut snap.history, &rt, sim_time);
            rt.snapshots[idx] = snap;
            final_ts = sim_time;
        }
    }
    {
        let snap_slot = &mut rt.snapshots[idx];
        let count = snap_slot.history.pose_count;
        let last_matches =
            count != 0 && snap_slot.history.timestamps[(count - 1) as usize] == final_ts as u64;
        if count == 0 || !last_matches {
            let _ = insert_ring_pose(
                &mut snap_slot.history,
                &Pose12(pose),
                final_ts,
                false,
                0,
                0,
                None,
                None,
                None,
                None,
            );
        }
        if snap_slot.history.pose_count < 2 {
            return false;
        }
    }
    let window = pose::tick_interval(
        rt.frequency,
        rt.vehicle_render_local_interpolation,
        gameplay_mode_2(),
    );
    let query = rt.snapshots[idx]
        .history
        .query_pose_window(rt.visual_ts, window);
    let Some(query) = query else {
        return false;
    };
    let out_pose = query.pose;
    let alpha = query.interval.alpha;
    let Some(expanded) = pose::context_writeback_12030(&out_pose, mode) else {
        return false;
    };
    let out_bytes: Vec<u8> = expanded.iter().flat_map(|v| v.to_le_bytes()).collect();
    write_bytes_at(context + 8, &out_bytes);
    if mode == 0 {
        if let Some(cache_va) = game_va(GAME_SLOT_CACHE + 96 * slot_flag as usize) {
            write_bytes_at(cache_va, &out_bytes);
        }
    }
    reset_cache_104_template(rt);
    rt.cache_valid = true;
    rt.context_cache_valid = true;
    rt.cache_obj = primary;
    rt.cache_type = 19;
    rt.cache_effective_type = 0xFFFF_FFFF;
    rt.cache_timestamp = rt.visual_ts;
    rt.cache_prev_slot = v57;
    rt.cache_prev_value = v60;
    rt.cache_prev_count = rt.snapshots[idx].history.pose_count;
    rt.cache_transition = true;
    rt.cache_alpha = alpha;
    rt.cache_pose = out_pose.0;
    rt.context_cache_timestamp = rt.visual_ts;
    rt.context_cache_type = 19;
    // 0x10013560 probe block after the 104-byte cache write.
    frame_probe_observe_written_pose(rt, mode, &expanded);
    true
}

/// Returns whether the 96-byte pose was written back (unit tests / diagnostics).
fn on_post_context_inner(context: usize) -> bool {
    if context == 0 {
        return false;
    }
    let mut rt = lock();
    // Retail 0x10014210 returns right after the telemetry block when
    // LOBYTE(word_110CF2EC)==0 (ready flag clear) unless the central-sampling
    // early refresh path is enabled.  Do not read the game context/camera
    // pointers in the default UncappedFPS=0 configuration.
    if !rt.central_sampling_enabled && !rt.context_ready {
        return false;
    }
    // 0x10014210: when byte_110A5178 is set, 0x10013560 runs before the
    // type-19 / ready checks and its success clears the ready byte and
    // returns 1.
    let early = if rt.central_sampling_enabled {
        early_refresh_13560(&mut rt, context)
    } else {
        false
    };
    let Some(mode) = read_u32_at(context) else {
        if early {
            rt.context_ready = false;
            rt.global_history.out_flags &= 0xFF00;
            return true;
        }
        return false;
    };
    let flag = read_u32_at(context + 4).unwrap_or(0) & 1;
    let slot = if game_u32(GAME_GLOBAL_7C4BEC) == Some(1) {
        flag
    } else {
        0
    };
    let camera_object = camera_slot_object(slot);
    let camera_object_present = camera_object != 0;
    let camera_lens = if camera_object_present {
        read_f32_at(camera_object as usize + 84).unwrap_or(f32::NAN)
    } else {
        f32::NAN
    };
    let effective_type = if (rt.cache_effective_type as i32) >= 0 {
        rt.cache_effective_type
    } else {
        rt.cache_type
    };
    let frequency = rt.frequency;
    let tick = tick_interval_for(&rt, frequency);
    // 0x10014210 selects the instance with query_ts = timestamp - tick and
    // the cache's effective type (dword_10094494 if >= 0 else dword_10094490).
    let (selected, selected_type, _selected_instance) = {
        let query_ts = rt.visual_ts.wrapping_sub(tick);
        let (history, ty, is_instance) = select_instance_ref(&rt, query_ts, effective_type);
        (history.clone(), ty, is_instance)
    };
    let count = selected.pose_count;
    let last_valid = (1..=8).contains(&count) && selected.scalar1_valid[(count - 1) as usize] != 0;
    let input = PostContextInput {
        central_sampling: rt.central_sampling_enabled,
        tracking_ready: rt.tracking_installed,
        context_present: true,
        ready_flag: rt.context_ready,
        context_mode: mode,
        early_refresh_handled: early,
        current_is_type19: context_current_is_type19(context),
        cache_valid: rt.cache_valid,
        cache_interpolated: rt.cache_transition,
        cache_timestamp: rt.cache_timestamp,
        canonical_timestamp: rt.visual_ts,
        camera_object_present,
        instance_present: true,
        instance_count: count,
        instance_last_slot_valid: last_valid,
        camera_lens,
    };
    let decision = pose::post_context(&input);
    if decision.clear_ready {
        rt.context_ready = false;
        rt.global_history.out_flags &= 0xFF00;
    }
    if decision.type19_reset {
        clear_context_c05d0(&mut rt);
        return false;
    }
    if decision.already_applied {
        return true;
    }
    if !decision.process {
        return false;
    }

    let mut pose = Pose12(rt.context_pose);
    if decision.direct_pose_path {
        // 0x10012350: append the context/raw position delta; retail passes
        // the pre-write context+8 pose (not byte_110CF2BC).
        if decision.record_context_slot0 && camera_object_present {
            if let Some(raw_pose) = read_camera_pose(camera_object) {
                if let Some(bytes) = read_bytes_at(context + 8, 48) {
                    let mut arr = [0.0f32; 12];
                    for (i, slot) in arr.iter_mut().enumerate() {
                        let b = &bytes[4 * i..4 * i + 4];
                        *slot = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                    }
                    let _ = rt
                        .global_history
                        .append_v1(camera_object, &raw_pose, &Pose12(arr));
                }
            }
        }
        // 0x10012530/0x10012640/0x10012D10 use the instance-type-dependent
        // step: 3*frequency/128 for type 23, otherwise 0x10010740().
        let dt = if selected_type == 23 {
            3 * (frequency / 128)
        } else {
            tick
        };
        let query_ts = rt.visual_ts.wrapping_sub(dt);
        let _ = apply_v1_offset(&selected, &mut pose, query_ts);
        // 0x10012640 vehicle/camera orientation reconstruction (target_ts is
        // qword_110B3878, not the query timestamp).
        let module = find_module_history(&rt, &selected).cloned();
        if module.is_some() || selected_type == 23 {
            let _ = crate::pose_vehicle::reconstruct_orientation_12640(
                &selected,
                module.as_ref(),
                selected_type,
                rt.visual_ts,
                &mut pose,
                frequency,
                rt.vehicle_render_local_interpolation,
                gameplay_mode_2(),
            );
        }
        if decision.projection_scale_eligible {
            if let Some(out) = projection_ratio_12d10(
                &selected,
                selected_type,
                camera_object,
                camera_lens,
                query_ts,
            ) {
                if out[0] != 1.0 {
                    if let (Some(h), Some(v)) =
                        (game_f32(GAME_PROJECTION_H), game_f32(GAME_PROJECTION_V))
                    {
                        if let Some((new_h, new_v)) = apply_projection_scale(h, v, out[0]) {
                            // 0x100068D0 saves the untouched projection the
                            // first time a camera override writes H/V.
                            if !rt.projection_saved {
                                rt.saved_projection_h = h;
                                rt.saved_projection_v = v;
                                rt.projection_saved = true;
                            }
                            let _ = write_f32_va(GAME_PROJECTION_H, new_h);
                            let _ = write_f32_va(GAME_PROJECTION_V, new_v);
                        }
                    }
                }
            }
        }
    }
    let Some(expanded) = pose::context_writeback_12030(&pose, mode) else {
        return false;
    };
    let bytes: Vec<u8> = expanded
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    write_bytes_at(context + 8, &bytes);
    if mode == 0 {
        if let Some(cache_va) = game_va(GAME_SLOT_CACHE + 96 * slot as usize) {
            write_bytes_at(cache_va, &bytes);
        }
    }
    // 0x10014210 probe block after the 96-byte writeback.
    frame_probe_observe_written_pose(&mut rt, mode, &expanded);
    rt.context_applied = true;
    true
}

/// `0x10014770` + `0x10006B80` scene restore.
pub fn on_scene_restore() {
    let mut rt = lock();
    rt.context_ready = false;
    rt.global_history.out_flags &= 0xFF00;
    // 0x10014770 clears LOBYTE(word_110CF2EC) and byte_110CEB7E.
    rt.context_applied = false;
    rt.global_history.applied = 0;
    for i in 0..MODULE_SLOT_COUNT {
        if rt.module_pending[i] != 0 {
            let object = rt.module_object[i];
            if object != 0 {
                // Retail reads the 48-byte pose at module slot +0x9C.
                let pose = Pose12(rt.module_slots[i].pose_z);
                if rt.module_direct[i] != 0 {
                    let pos = pose.position();
                    let mut bytes = [0u8; 12];
                    bytes[0..4].copy_from_slice(&pos[0].to_le_bytes());
                    bytes[4..8].copy_from_slice(&pos[1].to_le_bytes());
                    bytes[8..12].copy_from_slice(&pos[2].to_le_bytes());
                    write_bytes_at(object as usize + 8, &bytes);
                } else {
                    // 0x10009B20 writes only the source-layout fields
                    // (object+8..20 and object+52..88); preserve the rest of
                    // the object by patching a copy of its 88-byte prefix.
                    let mut bytes = read_bytes_at(object as usize, Pose12::SOURCE_OBJECT_BYTES)
                        .unwrap_or_else(|| vec![0u8; Pose12::SOURCE_OBJECT_BYTES]);
                    if pose.write_to_source_object(&mut bytes) {
                        write_bytes_at(object as usize, &bytes);
                    }
                }
            }
        }
        rt.module_pending[i] = 0;
        rt.module_direct[i] = 0;
    }
    // 0x10006B80 restores the projection H/V saved before a camera override.
    if rt.projection_saved {
        if let Some(addr) = game_va(GAME_PROJECTION_H) {
            write_bytes_at(addr, &rt.saved_projection_h.to_le_bytes());
        }
        if let Some(addr) = game_va(GAME_PROJECTION_V) {
            write_bytes_at(addr, &rt.saved_projection_v.to_le_bytes());
        }
    }
    rt.projection_saved = false;
}

fn reset_state_locked(rt: &mut Runtime) {
    let frequency = rt.frequency;
    let tracking_installed = rt.tracking_installed;
    let camera_tracking_armed = rt.camera_tracking_armed;
    let simulation_timing_enabled = rt.simulation_timing_enabled;
    let central_sampling_enabled = rt.central_sampling_enabled;
    let camera_interpolation_enabled = rt.camera_interpolation_enabled;
    let coherent_render_interpolation = rt.coherent_render_interpolation;
    let vehicle_render_local_interpolation = rt.vehicle_render_local_interpolation;
    let canonical_visual_timeline = rt.canonical_visual_timeline;
    let presentation_coherent_camera = rt.presentation_coherent_camera;
    let probe = FrameProbeState::take(rt);
    *rt = Runtime::default();
    rt.frequency = frequency;
    rt.tracking_installed = tracking_installed;
    rt.camera_tracking_armed = camera_tracking_armed;
    rt.simulation_timing_enabled = simulation_timing_enabled;
    rt.central_sampling_enabled = central_sampling_enabled;
    rt.camera_interpolation_enabled = camera_interpolation_enabled;
    rt.coherent_render_interpolation = coherent_render_interpolation;
    rt.vehicle_render_local_interpolation = vehicle_render_local_interpolation;
    rt.canonical_visual_timeline = canonical_visual_timeline;
    rt.presentation_coherent_camera = presentation_coherent_camera;
    probe.restore(rt);
    rt.timeline.coherent_render_interpolation = coherent_render_interpolation;
    rt.timeline.simulation_timing = simulation_timing_enabled;
    rt.timeline.vehicle_render_local_interpolation = vehicle_render_local_interpolation;
    rt.timeline.frequency = frequency;
    crate::pose_vehicle::reset();
}

pub fn debug_snapshot() -> String {
    let rt = lock();
    format!(
        "pose: track_installed={} armed={} sim={} central={} cam_interp={} coherent={} vehicle={} \
         central_gate={} central_count={} overflow={} hist_count={} hist_obj={:#x} cache_obj={:#x} \
         sim_time={} visual_ts={} context_ready={}",
        rt.tracking_installed,
        rt.camera_tracking_armed,
        rt.simulation_timing_enabled,
        rt.central_sampling_enabled,
        rt.camera_interpolation_enabled,
        rt.coherent_render_interpolation,
        rt.vehicle_render_local_interpolation,
        rt.central.gate,
        rt.central.count,
        rt.central.overflow,
        rt.global_history.pose_count,
        rt.global_history.object,
        rt.pause_cache.object,
        rt.timeline.sim_time,
        rt.visual_ts,
        rt.context_ready
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn test_guard() -> (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) {
        let runtime = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // reset_all()/init() also reset pose_vehicle's global tables; share
        // its test lock so the two modules' tests cannot interleave.
        let vehicle = crate::pose_vehicle::test_lock();
        (runtime, vehicle)
    }

    fn reset_for_test() {
        let mut rt = lock();
        *rt = Runtime::default();
    }

    #[test]
    fn default_gate_is_closed_until_all_flags_are_set() {
        let _guard = test_guard();
        reset_for_test();
        {
            let mut rt = lock();
            rt.tracking_installed = true;
            rt.simulation_timing_enabled = true;
            let (tracking, sim, central) = (
                rt.tracking_installed,
                rt.simulation_timing_enabled,
                rt.central_sampling_enabled,
            );
            let gate = rt.central.reset_frame(tracking, sim, central);
            assert!(!gate);
            rt.central_sampling_enabled = true;
            let gate = rt.central.reset_frame(true, true, true);
            assert!(gate);
        }
    }

    #[test]
    fn init_mirrors_final_uncapped_flags() {
        let _guard = test_guard();
        reset_for_test();
        let previous = crate::uncapped_fps();
        // init() reads the process-wide config; the test only verifies that
        // every derived flag mirrors the UncappedFPS override.
        init();
        let rt = lock();
        assert_eq!(rt.simulation_timing_enabled, previous);
        assert_eq!(rt.central_sampling_enabled, previous);
        assert_eq!(rt.camera_interpolation_enabled, previous);
        assert_eq!(rt.coherent_render_interpolation, previous);
        assert_eq!(rt.vehicle_render_local_interpolation, previous);
        assert_eq!(rt.canonical_visual_timeline, previous);
    }

    #[test]
    fn reset_all_preserves_install_flags() {
        let _guard = test_guard();
        reset_for_test();
        {
            let mut rt = lock();
            rt.tracking_installed = true;
            rt.camera_tracking_armed = true;
            rt.frequency = 10_000_000;
            rt.global_history.object = 0x1234;
        }
        reset_all();
        let rt = lock();
        assert!(rt.tracking_installed);
        assert!(rt.camera_tracking_armed);
        assert_eq!(rt.frequency, 10_000_000);
        assert_eq!(rt.global_history.object, 0);
    }

    #[test]
    fn tire_spray_gate_setter_getter_and_reset_preserves() {
        let _guard = test_guard();
        reset_for_test();
        assert!(!tire_spray_enabled());
        set_tire_spray_enabled(true);
        assert!(tire_spray_enabled());
        reset_all();
        // Install-time flags survive 0x10009BD0.
        assert!(tire_spray_enabled());
        set_tire_spray_enabled(false);
        assert!(!tire_spray_enabled());
        // The independent gate must not clear the vehicle flag.
        {
            let mut rt = lock();
            rt.vehicle_render_local_interpolation = true;
        }
        set_tire_spray_enabled(false);
        assert!(vehicle_hooks_vehicle_enabled());
        reset_for_test();
    }

    #[test]
    fn host_hooks_do_not_panic_without_game() {
        let _guard = test_guard();
        reset_for_test();
        on_camera_source_window();
        on_camera_path_done(0);
        on_camera_path_done(0x1234);
        on_object_update_done(0, 0, 0);
        on_pause_camera_sample();
        on_pre_context(0);
        on_post_context(0);
        on_scene_restore();
        let _ = debug_snapshot();
    }

    #[test]
    fn source_window_resets_central_table() {
        let _guard = test_guard();
        reset_for_test();
        {
            let mut rt = lock();
            rt.tracking_installed = true;
            rt.simulation_timing_enabled = true;
            rt.central_sampling_enabled = true;
            rt.central.count = 5;
            rt.central.overflow = true;
            rt.central.pending_slots = [1, 2];
        }
        on_camera_source_window();
        let rt = lock();
        assert_eq!(rt.central.count, 0);
        assert!(!rt.central.overflow);
        assert_eq!(rt.central.pending_slots, [0, 0]);
        assert!(rt.central.gate);
    }

    #[test]
    fn scene_restore_clears_ready_and_restores_projection() {
        let _guard = test_guard();
        reset_for_test();
        {
            let mut rt = lock();
            rt.context_ready = true;
            rt.projection_saved = true;
            rt.saved_projection_h = 1.25;
            rt.saved_projection_v = 1.5;
        }
        on_scene_restore();
        let rt = lock();
        assert!(!rt.context_ready);
        assert!(!rt.projection_saved);
    }

    #[test]
    fn post_context_without_ready_flag_is_a_noop() {
        let _guard = test_guard();
        reset_for_test();
        {
            let mut rt = lock();
            rt.central_sampling_enabled = true;
            rt.context_ready = false;
        }
        on_post_context(0x1000);
        let rt = lock();
        assert!(!rt.context_ready);
    }

    fn make_pose(x: f32) -> Pose12 {
        Pose12([x, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    }

    fn test_runtime() -> Runtime {
        let mut rt = Runtime::default();
        rt.frequency = 1_000_000;
        rt.timeline.frequency = 1_000_000;
        rt
    }

    #[test]
    fn snapshot_and_instance_layout_sizes() {
        let _guard = test_guard();
        assert_eq!(std::mem::size_of::<InstanceSnapshot>(), 2128);
        assert_eq!(std::mem::size_of::<SnapshotEntry>(), 2144);
        assert_eq!(std::mem::size_of::<PoseHistory>(), 2112);
        let rt = Runtime::default();
        assert_eq!(rt.instances.len(), 8);
        assert_eq!(rt.snapshots.len(), 4);
        assert_eq!(rt.history_type, 0xFFFF_FFFF);
        assert_eq!(rt.snapshots[0].pose_type, 0);
    }

    #[test]
    fn insert_ring_pose_matches_1000cb50() {
        let _guard = test_guard();
        let mut h = PoseHistory::new();
        let p1 = make_pose(1.0);
        let p2 = make_pose(2.0);
        let pb = make_pose(20.0);
        let pc = make_pose(30.0);

        assert!(!insert_ring_pose(
            &mut h, &p1, 0, false, 0, 0, None, None, None, None
        ));
        assert!(insert_ring_pose(
            &mut h,
            &p1,
            100,
            true,
            0x1111,
            0x2222,
            Some(&pc),
            Some(&pb),
            Some(0xAAAA),
            Some(0xBBBB)
        ));
        assert_eq!(h.pose_count, 1);
        assert_eq!(h.poses_a[0], p1.0);
        assert_eq!(h.poses_b[0], pb.0);
        assert_eq!(h.b_valid[0], 1);
        assert_eq!(h.poses_c[0], pc.0);
        assert_eq!(h.c_valid[0], 1);
        assert_eq!(h.scalar1[0], 0xAAAA);
        assert_eq!(h.scalar1_valid[0], 1);
        assert_eq!(h.scalar2[0], 0xBBBB);
        assert_eq!(h.scalar2_valid[0], 1);
        assert_eq!(h.aux_d[0], 0x1111);
        assert_eq!(h.aux_e[0], 0x2222);
        assert_eq!(h.timestamps[0], 100);

        // Equal timestamp overwrites the last slot in place; the optional
        // fields are cleared and aux_d/aux_e are written unconditionally.
        assert!(insert_ring_pose(
            &mut h, &p2, 100, false, 0x33, 0x44, None, None, None, None
        ));
        assert_eq!(h.pose_count, 1);
        assert_eq!(h.timestamps[0], 100);
        assert_eq!(h.poses_a[0], p2.0);
        assert_eq!(h.b_valid[0], 0);
        assert_eq!(h.c_valid[0], 0);
        assert_eq!(h.scalar1_valid[0], 0);
        assert_eq!(h.scalar2_valid[0], 0);
        assert_eq!(h.aux_d[0], 0x33);
        assert_eq!(h.aux_e[0], 0x44);

        // Newer timestamps append; when 8 are present the rings shift left.
        for ts in (200..=800).step_by(100) {
            assert!(insert_ring_pose(
                &mut h,
                &make_pose(ts as f32),
                ts,
                false,
                0,
                0,
                None,
                None,
                None,
                None
            ));
        }
        assert_eq!(h.pose_count, 8);
        assert_eq!(h.timestamps[0], 100);
        assert_eq!(h.timestamps[7], 800);
        let p9 = make_pose(9.0);
        assert!(insert_ring_pose(
            &mut h, &p9, 900, false, 0, 0, None, None, None, None
        ));
        assert_eq!(h.pose_count, 8);
        assert_eq!(h.timestamps[0], 200);
        assert_eq!(h.timestamps[7], 900);
        assert_eq!(h.poses_a[7], p9.0);
        assert_eq!(h.poses_a[0], make_pose(200.0).0);

        // Older timestamp clears the entries and starts at slot 0.
        let p0 = make_pose(50.0);
        assert!(insert_ring_pose(
            &mut h, &p0, 50, false, 0, 0, None, None, None, None
        ));
        assert_eq!(h.pose_count, 1);
        assert_eq!(h.timestamps[0], 50);
        assert_eq!(h.timestamps[1], 0);
        assert_eq!(h.poses_a[0], p0.0);
        assert_eq!(h.b_valid[0], 0);
        assert_eq!(h.c_valid[0], 0);
    }

    #[test]
    fn da90_appends_instance_resets_global_and_selects() {
        let _guard = test_guard();
        let mut rt = test_runtime();
        rt.tracking_installed = true;
        rt.central_sampling_enabled = true;
        rt.global_history.initialized = 1;
        rt.global_history.ready = 1;
        rt.global_history.object = 10;
        rt.global_history.field4 = 42;
        rt.global_history.field8 = 43;
        rt.global_history.pose_count = 2;
        rt.global_history.timestamps[0] = 1000;
        rt.global_history.timestamps[1] = 2000;
        rt.global_history.poses_a[0] = make_pose(1.0).0;
        rt.global_history.poses_a[1] = make_pose(2.0).0;
        rt.history_type = 7;
        let old = rt.global_history.clone();
        let raw = make_pose(3.0);
        let cam = Da90Camera {
            object: 10,
            pose_type: 8,
            entry: None,
            raw_pose: raw,
            field4: 42,
            field8: 43,
        };
        da90_core(&mut rt, 100_000, 2, 1_000_000, 16_000, Some(cam));
        assert_eq!(rt.instance_count, 1);
        assert_eq!(rt.instances[0].history, old);
        assert_eq!(rt.instances[0].pose_type, 7);
        assert_eq!(rt.instances[0].timestamp, 100_000 - 16_000);
        assert_eq!(rt.global_history.object, 10);
        assert_eq!(rt.global_history.pose_count, 1);
        assert_eq!(rt.global_history.timestamps[0], 100_000);
        assert_eq!(rt.global_history.poses_a[0], raw.0);
        assert_eq!(rt.global_history.pose_x, raw.0);
        assert_eq!(rt.global_history.pose_y, raw.0);
        assert_eq!(rt.global_history.pose_current, raw.0);
        assert_eq!(rt.global_history.initialized, 1);
        assert_eq!(rt.history_type, 8);
        assert_eq!(rt.timeline.transition_stage, 1);
        assert_eq!(rt.timeline.render_t0, 100_000);
        assert_eq!(rt.timeline.render_t1, 100_000);
        assert_eq!(rt.qword_986c8, 100_000);
        assert_eq!(rt.global_history.ready, 0);
        assert_eq!(rt.global_history.context, 2);

        // 0x10011FC0 selection rules.
        let (hist, ty, is_inst) = select_instance_ref(&rt, 83_999, 7);
        assert!(is_inst);
        assert_eq!(ty, 7);
        assert_eq!(hist.object, 10);
        let (hist, ty, is_inst) = select_instance_ref(&rt, 84_000, 7);
        assert!(!is_inst);
        assert_eq!(ty, 7);
        assert_eq!(hist.object, 10);
        let (_, ty, is_inst) = select_instance_ref(&rt, 90_000, 7);
        assert!(!is_inst);
        assert_eq!(ty, 7);
        let (_, _, is_inst) = select_instance_ref(&rt, 0, 23);
        assert!(!is_inst);
        rt.tracking_installed = false;
        let (_, _, is_inst) = select_instance_ref(&rt, 0, 7);
        assert!(!is_inst);
        rt.tracking_installed = true;
        rt.history_type = 23;
        let (_, _, is_inst) = select_instance_ref(&rt, 0, 7);
        assert!(!is_inst);
        rt.history_type = 8;
        rt.instance_count = 0;
        let (_, _, is_inst) = select_instance_ref(&rt, 0, 7);
        assert!(!is_inst);
    }

    #[test]
    fn da90_transition_nontracking_insert_aux_and_tail() {
        let _guard = test_guard();
        let mut rt = test_runtime();
        rt.tracking_installed = false;
        rt.central_sampling_enabled = true;
        rt.history_type = 5;
        rt.global_history.initialized = 1;
        rt.global_history.ready = 1;
        rt.global_history.object = 10;
        rt.global_history.field4 = 1;
        rt.global_history.field8 = 2;
        rt.global_history.pose_count = 1;
        rt.global_history.timestamps[0] = 500_000;
        rt.global_history.poses_a[0] = make_pose(1.0).0;
        rt.global_history.pose_y = make_pose(4.0).0;
        rt.global_history.pose_current = make_pose(5.0).0;
        rt.timeline.transition_stage = 2;
        rt.timeline.render_t1 = 550_000;
        rt.qword_986c8 = 560_000;

        let mut entry = CentralPoseEntry::new();
        entry.field4 = 99;
        entry.lens = 1.5;
        entry.lens_valid = 1;
        entry.scalar80 = 2.5;
        entry.scalar80_valid = 1;
        entry.source_object = 1;
        entry.source_pose = make_pose(7.0).0;
        entry.aux = 7;
        entry.aux_valid = 1;
        entry.type9_index = 2;
        entry.type9_limit = 5;
        entry.type9_valid = 1;
        let raw = make_pose(3.0);
        let cam = Da90Camera {
            object: 10,
            pose_type: 5,
            entry: Some(entry),
            raw_pose: raw,
            field4: 1,
            field8: 2,
        };
        da90_core(&mut rt, 600_000, 2, 1_000_000, 16_000, Some(cam));

        // Non-transition branch advanced the transition stage and stores.
        assert_eq!(rt.timeline.transition_stage, 3);
        assert_eq!(rt.timeline.render_t0, 550_000);
        assert_eq!(rt.timeline.render_t1, 560_000);
        assert_eq!(rt.qword_986c8, 600_000);
        assert_eq!(rt.global_history.pose_x, make_pose(4.0).0);
        assert_eq!(rt.global_history.pose_y, make_pose(5.0).0);
        assert_eq!(rt.global_history.pose_current, raw.0);
        assert_eq!(rt.global_history.context, 2);

        // ts - frequency/64 insert followed by the LABEL_104 insert at ts.
        assert_eq!(rt.global_history.pose_count, 3);
        assert_eq!(rt.global_history.timestamps[0], 500_000);
        assert_eq!(rt.global_history.timestamps[1], 600_000 - 1_000_000 / 64);
        assert_eq!(rt.global_history.timestamps[2], 600_000);
        assert_eq!(rt.global_history.poses_a[1], raw.0);
        assert_eq!(rt.global_history.poses_a[2], raw.0);
        assert_eq!(rt.global_history.b_valid[2], 1);
        assert_eq!(rt.global_history.poses_b[2], make_pose(7.0).0);
        assert_eq!(rt.global_history.scalar1_valid[2], 1);
        assert_eq!(f32::from_bits(rt.global_history.scalar1[2]), 1.5);
        assert_eq!(rt.global_history.scalar2_valid[2], 1);
        assert_eq!(f32::from_bits(rt.global_history.scalar2[2]), 2.5);
        assert_eq!(rt.global_history.aux_d[2], 0);
        assert_eq!(rt.global_history.aux_e[2], 0);
        assert_eq!(rt.global_history.source_ptr, 99);
        assert_eq!(rt.global_history.ready, 1);
        assert_eq!(rt.global_history.aux_value, 7);
        assert_eq!(rt.global_history.aux_valid, 1);
        assert_eq!(rt.global_history.type9_a, 2);
        assert_eq!(rt.global_history.type9_b, 5);
        assert_eq!(rt.global_history.type9_valid, 1);
        assert!(rt.last_aux_valid);
        assert_eq!(rt.last_aux_value, 7);

        // Even tick skipped the timeline tail.
        assert_eq!(rt.timeline.anchor_time, 0);
        // Odd tick with cam == None runs only the LABEL_153 tail.
        da90_core(&mut rt, 700_000, 1, 1_000_000, 16_000, None);
        assert_eq!(rt.timeline.anchor_time, 700_000);
        assert_eq!(rt.timeline.window, 1_000_000 / 32);
        assert_eq!(rt.timeline.anchor_prev, 0);
        // Next odd tick uses the 5ms..100ms interval rule.
        da90_core(&mut rt, 700_000 + 50_000, 3, 1_000_000, 16_000, None);
        assert_eq!(rt.timeline.window, 50_000);
        assert_eq!(rt.timeline.anchor_prev, 700_000);
        assert_eq!(rt.timeline.anchor_time, 750_000);
    }

    #[test]
    fn snapshot_maintenance_matches_1000c620() {
        let _guard = test_guard();
        let mut rt = Runtime::default();
        for entry in &mut rt.snapshots {
            entry.history.initialized = 1;
        }
        rt.snapshots[0].object = 100;
        rt.snapshots[0].timestamp = 0;
        rt.snapshots[1].object = 100;
        rt.snapshots[1].timestamp = 5;
        rt.snapshots[2].object = 200;
        rt.snapshots[2].timestamp = 0;
        rt.snapshots[3].object = 0;
        rt.snapshots[3].timestamp = 0;
        let before0 = rt.snapshots[0].clone();
        let before1 = rt.snapshots[1].clone();

        // mode == 1 -> only slot 0 is active; slot 1 snapshots clear.
        update_snapshots_with(&mut rt, 1234, 1, [Some((100, false)), Some((300, false))]);
        assert_eq!(rt.snapshots[0].history.initialized, 1);
        assert_eq!(rt.snapshots[0].object, 100);
        assert_eq!(rt.snapshots[0].timestamp, 1234);
        assert_eq!(
            rt.snapshots[0].history.pose_count,
            before0.history.pose_count
        );
        assert_eq!(rt.snapshots[1].timestamp, 5);
        assert_eq!(rt.snapshots[1].object, 100);
        assert_eq!(rt.snapshots[1].history, before1.history);
        assert_eq!(rt.snapshots[2].history.initialized, 0);
        assert_eq!(rt.snapshots[2].pose_type, 0xFFFF_FFFF);
        assert_eq!(rt.snapshots[2].timestamp, 0);
        assert_eq!(rt.snapshots[3].history.initialized, 0);

        // mode == 2 -> both slots active.
        let mut rt = Runtime::default();
        for entry in &mut rt.snapshots {
            entry.history.initialized = 1;
        }
        rt.snapshots[0].object = 100;
        rt.snapshots[0].timestamp = 0;
        rt.snapshots[2].object = 200;
        rt.snapshots[2].timestamp = 0;
        rt.snapshots[3].object = 0;
        rt.snapshots[3].timestamp = 0;
        update_snapshots_with(&mut rt, 4321, 2, [Some((100, false)), Some((300, false))]);
        assert_eq!(rt.snapshots[0].timestamp, 4321);
        assert_eq!(rt.snapshots[0].object, 100);
        // Mismatched object clears; 0 object with timestamp 0 records slot.
        assert_eq!(rt.snapshots[2].history.initialized, 0);
        assert_eq!(rt.snapshots[2].pose_type, 0xFFFF_FFFF);
        assert_eq!(rt.snapshots[3].timestamp, 4321);
        assert_eq!(rt.snapshots[3].object, 300);

        // Type-19 primary skips the whole slot without touching entries.
        let mut rt = Runtime::default();
        for entry in &mut rt.snapshots {
            entry.history.initialized = 1;
        }
        rt.snapshots[0].object = 100;
        rt.snapshots[0].timestamp = 9;
        update_snapshots_with(&mut rt, 777, 2, [Some((100, true)), None]);
        assert_eq!(rt.snapshots[0].timestamp, 9);
        assert_eq!(rt.snapshots[0].object, 100);
        assert_eq!(rt.snapshots[0].history.initialized, 1);
        assert_eq!(rt.snapshots[1].history.initialized, 1);
        assert_eq!(rt.snapshots[2].history.initialized, 0);
        assert_eq!(rt.snapshots[3].history.initialized, 0);
    }

    #[test]
    fn type9_discontinuity_matches_1000aca0() {
        let _guard = test_guard();
        let mut global = PoseHistory::new();
        let mut entry = CentralPoseEntry::new();
        assert!(!type9_discontinuity(&global, &entry));
        global.type9_valid = 1;
        global.type9_a = 3;
        global.type9_b = 5;
        assert!(!type9_discontinuity(&global, &entry));
        entry.type9_valid = 1;
        entry.type9_limit = 5;
        entry.type9_index = 3;
        assert!(!type9_discontinuity(&global, &entry));
        entry.type9_index = 4; // next
        assert!(!type9_discontinuity(&global, &entry));
        entry.type9_index = 2; // prev
        assert!(!type9_discontinuity(&global, &entry));
        entry.type9_index = 1;
        assert!(type9_discontinuity(&global, &entry));
        entry.type9_index = 3;
        entry.type9_limit = 6;
        assert!(type9_discontinuity(&global, &entry));
        // Wrap: next == 0 when global+1 == limit.
        global.type9_a = 4;
        global.type9_b = 5;
        entry.type9_limit = 5;
        for (index, expected) in [(0, false), (3, false), (2, true), (4, false)] {
            entry.type9_index = index;
            assert_eq!(
                type9_discontinuity(&global, &entry),
                expected,
                "index {index}"
            );
        }
        // global index 0 uses the entry limit for the last-entry check.
        global.type9_a = 0;
        global.type9_b = 5;
        entry.type9_limit = 5;
        entry.type9_index = 4;
        assert!(!type9_discontinuity(&global, &entry));
        entry.type9_index = 2;
        assert!(type9_discontinuity(&global, &entry));
    }

    #[test]
    fn projection_ratio_12d10_and_scale_thresholds() {
        let _guard = test_guard();
        let mut h = PoseHistory::new();
        h.initialized = 1;
        h.ready = 1;
        h.object = 500;
        h.pose_count = 2;
        h.timestamps[0] = 1000;
        h.timestamps[1] = 2000;
        h.scalar1_valid[0] = 1;
        h.scalar1_valid[1] = 1;
        h.scalar1[0] = 2.0f32.to_bits();
        h.scalar1[1] = 4.0f32.to_bits();

        // a8 true: last scalar equals camera lens 4.0; query 1500 -> 3/4.
        let out = projection_ratio_12d10(&h, 5, 500, 4.0, 1500).unwrap();
        assert!((out[0] - 0.75).abs() < 1e-6);
        assert!((out[1] + 0.75).abs() < 1e-6);
        // a8 false: camera lens 3.0, interpolated lens 3.0 -> ratio 1.0.
        let out = projection_ratio_12d10(&h, 5, 999, 3.0, 1500).unwrap();
        assert!((out[0] - 1.0).abs() < 1e-6);
        // a8 true mismatch (last scalar 4.0 != lens 3.0) rejects.
        assert!(projection_ratio_12d10(&h, 5, 500, 3.0, 1500).is_none());
        // Invalid type / history state / count / validity.
        assert!(projection_ratio_12d10(&h, 19, 999, 3.0, 1500).is_none());
        assert!(projection_ratio_12d10(&h, 23, 999, 3.0, 1500).is_none());
        assert!(projection_ratio_12d10(&h, 5, 999, -1.0, 1500).is_none());
        assert!(projection_ratio_12d10(&h, 5, 999, f32::NAN, 1500).is_none());
        let mut bad = h.clone();
        bad.initialized = 0;
        assert!(projection_ratio_12d10(&bad, 5, 999, 3.0, 1500).is_none());
        bad = h.clone();
        bad.ready = 0;
        assert!(projection_ratio_12d10(&bad, 5, 999, 3.0, 1500).is_none());
        bad = h.clone();
        bad.scalar1_valid[1] = 0;
        assert!(projection_ratio_12d10(&bad, 5, 999, 3.0, 1500).is_none());
        bad = h.clone();
        bad.scalar1_valid[0] = 0;
        assert!(projection_ratio_12d10(&bad, 5, 999, 3.0, 1500).is_none());
        bad = h.clone();
        bad.pose_count = 0;
        assert!(projection_ratio_12d10(&bad, 5, 999, 3.0, 1500).is_none());

        // Zero lens values become 1.0.
        let mut zero = h.clone();
        zero.object = 500;
        zero.scalar1[0] = 0.0f32.to_bits();
        zero.scalar1[1] = 0.0f32.to_bits();
        let out = projection_ratio_12d10(&zero, 5, 500, 0.0, 1500).unwrap();
        assert!((out[0] - 1.0).abs() < 1e-6);
        assert!((out[1] + 1.0).abs() < 1e-6);

        // Non-zero values <= 0.0001 are rejected by 0x10012D10.
        let mut too_small = h.clone();
        too_small.scalar1[0] = 0.0001f32.to_bits();
        assert!(projection_ratio_12d10(&too_small, 5, 999, 1.0, 1500).is_none());

        // Apply/validation helper.
        assert_eq!(apply_projection_scale(1.0, 2.0, 0.5), Some((0.5, 1.0)));
        assert_eq!(apply_projection_scale(1.0, 2.0, 0.0), None);
        assert_eq!(apply_projection_scale(1.0, 2.0, f32::NAN), None);
        assert_eq!(apply_projection_scale(1.0, 0.0, 0.5), None);
        assert_eq!(apply_projection_scale(100_000.0, 1.0, 1.0), None);
        assert_eq!(apply_projection_scale(2.0, 2.0, 100_000.0), None);
        assert_eq!(apply_projection_scale(-1.0, 2.0, 0.5), Some((-0.5, 1.0)));
    }

    #[test]
    fn sample_11cb0_uses_single_tick_subtraction_and_type23_step() {
        let _guard = test_guard();
        let mut rt = test_runtime();
        rt.frequency = 6400;
        rt.timeline.frequency = 6400;
        rt.vehicle_render_local_interpolation = false;
        rt.tracking_installed = true;
        rt.history_type = 5;
        let mut h = PoseHistory::new();
        h.initialized = 1;
        h.ready = 1;
        h.object = 10;
        h.pose_count = 2;
        h.timestamps[0] = 1000;
        h.timestamps[1] = 2000;
        h.poses_a[0] = make_pose(0.0).0;
        h.poses_a[1] = make_pose(10.0).0;

        // tick = frequency/64 = 100; query at 1500 -> 1400 -> alpha 0.4.
        let (pose, alpha) = sample_11cb0(&rt, &h, 10, 5, 1500, false).unwrap();
        assert!((alpha - 0.4).abs() < 1e-12);
        assert!((pose.0[0] - 4.0).abs() < 1e-5);
        // A double subtraction would have produced 0.3 / 3.0.
        assert!((pose.0[0] - 3.0).abs() > 0.5);

        // Non-instance query requires history_type == input_type.
        assert!(sample_11cb0(&rt, &h, 10, 6, 1500, false).is_none());
        assert!(sample_11cb0(&rt, &h, 10, 6, 1500, true).is_some());
        // Target object must match the history object.
        assert!(sample_11cb0(&rt, &h, 11, 5, 1500, false).is_none());
        // count == 1 requires history.ready.
        let mut single = h.clone();
        single.pose_count = 1;
        assert!(sample_11cb0(&rt, &single, 10, 5, 1500, false).is_some());
        single.ready = 0;
        assert!(sample_11cb0(&rt, &single, 10, 5, 1500, false).is_none());

        // Type 23 with matching pause cache: dt = 3 * frequency/128 = 150.
        rt.pause_cache.object = 10;
        rt.pause_cache.virtual_ts = 1;
        let (pose, alpha) = sample_11cb0(&rt, &h, 10, 23, 1500, true).unwrap();
        assert!((alpha - 0.35).abs() < 1e-12);
        assert!((pose.0[0] - 3.5).abs() < 1e-5);
        // Without pause-cache match the normal tick is used (100).
        rt.pause_cache.object = 0;
        let (pose, alpha) = sample_11cb0(&rt, &h, 10, 23, 1500, true).unwrap();
        assert!((alpha - 0.4).abs() < 1e-12);
        assert!((pose.0[0] - 4.0).abs() < 1e-5);

        // Direct ring sample: 1700 -> 0.7 / 7.0.
        let (pose, alpha) = sample_history_pose(&h, 1700).unwrap();
        assert!((alpha - 0.7).abs() < 1e-12);
        assert!((pose.0[0] - 7.0).abs() < 1e-5);
        // V1 offset helper (0x10012530): 0x10014210-style additive position.
        let mut pose = Pose12([1.0, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let mut h_v1 = PoseHistory::new();
        h_v1.v1_count = 2;
        h_v1.t1[0] = 1000;
        h_v1.t1[1] = 2000;
        h_v1.v1[0] = [1.0, 2.0, 3.0];
        h_v1.v1[1] = [3.0, 4.0, 5.0];
        assert!(apply_v1_offset(&h_v1, &mut pose, 1500));
        assert_eq!(&pose.0[0..3], &[3.0, 5.0, 7.0]);
    }

    #[test]
    fn scene_restore_clears_state_and_projection_flag() {
        let _guard = test_guard();
        let mut rt = lock();
        *rt = Runtime::default();
        rt.context_ready = true;
        rt.context_applied = true;
        rt.global_history.out_flags = 0x0101;
        rt.global_history.applied = 1;
        rt.projection_saved = true;
        rt.saved_projection_h = 1.25;
        rt.saved_projection_v = 1.5;
        rt.module_pending[0] = 1;
        rt.module_direct[0] = 1;
        drop(rt);
        on_scene_restore();
        let rt = lock();
        assert!(!rt.context_ready);
        assert_eq!(rt.global_history.out_flags & 0xFF, 0);
        assert!(!rt.context_applied);
        assert_eq!(rt.global_history.applied, 0);
        assert!(!rt.projection_saved);
        assert_eq!(rt.module_pending[0], 0);
        assert_eq!(rt.module_direct[0], 0);
    }

    #[test]
    fn b150_b540_and_b690_smoothing_paths() {
        // Invalid args clear state and return now_qpc.
        let mut st = B150State {
            qpc: 11,
            timestamp: 22,
            offset: 33.0,
        };
        assert_eq!(b150_update(&mut st, 4, 100, 0, 100, false, 1000), 100);
        assert_eq!(st, B150State::default());
        // Transition flag bypasses the +/- frequency/4 boundary check.
        let mut st = B150State::default();
        let out = b150_update(&mut st, 4, 2000, 2000, 1000, true, 1000);
        assert_eq!(out, 2001);
        assert_eq!(st.qpc, 2000);
        assert_eq!(st.timestamp, 2001);
        assert_eq!(st.offset, 0.0);
        // Steady update (v8 = 10, v21 = 2001 + 10 = 2011, v27 = 2011).
        let out = b150_update(&mut st, 4, 2010, 2010, 1000, true, 1000);
        assert_eq!(out, 2011);
        assert_eq!(st.qpc, 2010);
        assert_eq!(st.timestamp, 2011);
        assert_eq!(st.offset, 0.0);
        // Without transition the boundary check rejects |a4 - a5| > freq/4.
        let mut st = B150State::default();
        assert_eq!(b150_update(&mut st, 4, 2000, 2000, 1000, false, 1000), 2000);
        assert_eq!(st, B150State::default());
        // Within +/- freq/4 is accepted.
        let out = b150_update(&mut st, 4, 2000, 1100, 1000, false, 1000);
        assert_eq!(out, 1101);
        assert_eq!(st.timestamp, 1101);

        // 0x1000B540 disabled path zeroes the state and returns now.
        let mut rt = Runtime::default();
        rt.simulation_timing_enabled = false;
        rt.b540_state = B150State {
            qpc: 1,
            timestamp: 2,
            offset: 3.0,
        };
        rt.b540_seen = true;
        let state = State1540 {
            byte0: 0,
            dword1: -1,
            dword2: 4,
            byte12: 0,
            byte13: 0,
        };
        assert_eq!(b540_apply(&mut rt, 777, state), 777);
        assert!(!rt.b540_seen);
        assert_eq!(rt.b540_state, B150State::default());

        // Enabled path records the state, appends the first sample and
        // updates the 24-byte smoothing state.
        rt.simulation_timing_enabled = true;
        rt.canonical_visual_timeline = true;
        rt.frequency = 1000;
        rt.timeline.sim_time = 2000;
        rt.last_boundary_qpc = 1000;
        let state = State1540 {
            byte0: 0,
            dword1: -1,
            dword2: 4,
            byte12: 0,
            byte13: 1,
        };
        let out = b540_apply(&mut rt, 2000, state);
        assert_eq!(out, 2001);
        assert!(rt.b540_seen);
        assert_eq!(rt.b540_last_state, state.to_bytes());
        assert_eq!(rt.b540_state.qpc, 2000);
        assert_eq!(rt.b540_state.timestamp, 2001);
        // Same state next call takes the early-equality branch and keeps
        // the smoothed state; dword2 <= 0 resets on a state change.
        rt.timeline.sim_time = 2010;
        let out = b540_apply(&mut rt, 2010, state);
        assert_eq!(out, 2011);
        let bad_state = State1540 {
            byte0: 1,
            dword1: 0,
            dword2: 0,
            byte12: 0,
            byte13: 0,
        };
        rt.timeline.sim_time = 2020;
        let out = b540_apply(&mut rt, 2020, bad_state);
        assert_eq!(out, 2020);
        assert_eq!(
            rt.b540_state,
            B150State {
                qpc: 2020,
                timestamp: 2020,
                offset: 0.0
            }
        );
        assert_eq!(rt.b540_last_state, bad_state.to_bytes());
    }

    #[test]
    fn snapshot_920_build_and_restore() {
        let mut rt = test_runtime();
        rt.tracking_installed = true;
        rt.global_history.initialized = 1;
        rt.global_history.ready = 1;
        rt.global_history.object = 500;
        rt.global_history.field4 = 500;
        rt.global_history.field8 = 77;
        rt.global_history.pose_count = 3;
        rt.global_history.timestamps[0] = 1000;
        rt.global_history.timestamps[1] = 2000;
        rt.global_history.timestamps[2] = 3000;
        rt.history_type = 8;
        // Module slot with the matching object and two timestamps.
        rt.module_active[0] = true;
        rt.module_object[0] = 500;
        rt.module_slots[0].object = 500;
        rt.module_slots[0].pose_count = 2;
        rt.module_slots[0].timestamps[0] = 1500;
        rt.module_slots[0].timestamps[1] = 2500;

        // mode 2 resets the template even if the rest would match.
        assert!(!build_snapshot_920(&mut rt, 2, None, |_| None));
        assert_eq!(rt.snapshot_920.valid, 0);
        assert_eq!(rt.snapshot_920.type_tag, 0xFFFF_FFFF);

        // Type 8 extracts object+200 while snapshot metadata is populated
        // from the module slot (last ts 2500, key field4=500).
        assert!(build_snapshot_920(
            &mut rt,
            1,
            Some((500, 2, 2500)),
            |off| if off == 200 { Some(0x1234) } else { None }
        ));
        let snap = rt.snapshot_920.clone();
        assert_eq!(snap.valid, 1);
        assert_eq!(snap.object, 500);
        assert_eq!(snap.type_tag, 8);
        assert_eq!(snap.timestamp_lo, 2500);
        assert_eq!(snap.timestamp_hi, 0);
        assert_eq!(snap.aux_offset, 200);
        assert_eq!(snap.aux_value, 0x1234);
        assert_eq!(snap.aux_valid, 1);
        assert_eq!(snap.source_from_field8, 0);
        assert_eq!(snap.history, rt.global_history);

        // Type 16/17 extracts object+336.
        rt.history_type = 16;
        assert!(build_snapshot_920(
            &mut rt,
            1,
            Some((500, 2, 2500)),
            |off| if off == 336 { Some(0x77) } else { None }
        ));
        assert_eq!(rt.snapshot_920.aux_offset, 336);
        assert_eq!(rt.snapshot_920.aux_value, 0x77);
        // Types 19/23 are rejected; camera_tracking_385e returns true and
        // leaves the existing snapshot untouched.
        rt.history_type = 19;
        assert!(!build_snapshot_920(
            &mut rt,
            1,
            Some((500, 2, 2500)),
            |_| None
        ));
        rt.history_type = 23;
        assert!(!build_snapshot_920(
            &mut rt,
            1,
            Some((500, 2, 2500)),
            |_| None
        ));
        rt.history_type = 8;
        assert!(build_snapshot_920(&mut rt, 1, Some((500, 2, 2500)), |_| {
            Some(0x1234)
        }));
        let before = rt.snapshot_920.clone();
        rt.camera_tracking_385e = true;
        assert!(build_snapshot_920(&mut rt, 1, None, |_| None));
        assert_eq!(rt.snapshot_920, before);
        rt.camera_tracking_385e = false;

        // Restore: matching primary/type/fields and auxiliary value.
        rt.camera_tracking_385e = true;
        let mut entry = CentralPoseEntry::new();
        entry.object = 500;
        entry.pose_type = 8;
        assert!(restore_snapshot_920(
            &mut rt,
            500,
            8,
            500,
            77,
            Some(&entry),
            50_000,
            true,
            Some((500, 2, 2500)),
            Some(0x1234)
        ));
        // delta = snap T[2] (3000) + slot T[1] (2500) - saved (2500) = 3000.
        assert_eq!(&rt.global_history.timestamps[0..3], &[4000, 5000, 6000]);
        assert_eq!(rt.global_history.pose_count, 3);
        assert_eq!(rt.timeline.render_t0, 5000);
        assert_eq!(rt.timeline.render_t1, 3000);
        assert_eq!(rt.qword_986c8, 3000);
        assert_eq!(rt.timeline.transition_stage, 3);
        assert_eq!(rt.instance_count, 0);
        assert!(!rt.camera_tracking_385e);
        assert_eq!(rt.global_history.out_flags, 0);
        assert!(!rt.context_ready);
        assert_eq!(rt.history_type, 8);
        assert!(!rt.cache_valid);
        assert_eq!(rt.cache_type, 0xFFFF_FFFF);
        assert_eq!(rt.cache_effective_type, 0xFFFF_FFFF);
        assert!(!rt.visual_base_valid);
        assert_eq!(rt.snapshot_920.valid, 0);

        // A failed restore still consumes the snapshot valid byte.
        rt.camera_tracking_385e = true;
        assert!(build_snapshot_920(&mut rt, 1, Some((500, 2, 2500)), |_| {
            Some(0x1234)
        }));
        let mut wrong = CentralPoseEntry::new();
        wrong.object = 501;
        wrong.pose_type = 8;
        assert!(!restore_snapshot_920(
            &mut rt,
            500,
            8,
            500,
            77,
            Some(&wrong),
            50_000,
            true,
            Some((500, 2, 2500)),
            Some(0x1234)
        ));
        assert_eq!(rt.snapshot_920.valid, 0);
        // mode_ok false resets the whole snapshot template.
        assert!(!restore_snapshot_920(
            &mut rt,
            500,
            8,
            500,
            77,
            Some(&entry),
            50_000,
            false,
            None,
            None
        ));
        assert_eq!(rt.snapshot_920.type_tag, 0xFFFF_FFFF);
    }

    #[test]
    fn c5d0_clears_only_invalid_last_instance() {
        let mut rt = test_runtime();
        rt.context_ready = true;
        rt.global_history.out_flags = 0x0101;
        rt.cache_valid = true;
        rt.visual_base_valid = true;
        rt.instance_count = 2;
        rt.instances[0].history.initialized = 1;
        rt.instances[0].history.ready = 1;
        rt.instances[1].history.initialized = 1;
        rt.instances[1].history.ready = 0;
        clear_context_c05d0(&mut rt);
        assert_eq!(rt.instance_count, 0);
        assert_eq!(rt.global_history.out_flags, 0);
        assert!(!rt.cache_valid);
        assert!(!rt.visual_base_valid);

        rt.instance_count = 2;
        rt.instances[1].history.ready = 1;
        clear_context_c05d0(&mut rt);
        assert_eq!(rt.instance_count, 2);
    }

    #[test]
    fn cf10_module_snapshot_dedup_and_global_reset() {
        let mut rt = test_runtime();
        rt.vehicle_render_local_interpolation = true;
        rt.central_sampling_enabled = true;
        rt.module_active[0] = true;
        rt.module_object[0] = 77;
        rt.module_slots[0].object = 77;
        rt.module_snapshots[0] = [0xAA; 3448];
        let pose = make_pose(2.0);
        // First observed code only records slot+288/+292 (dedup pass).
        cf10_apply_slot(&mut rt, 0, 5, Some(&pose), Some((1.5, 2.5)), 1000);
        assert_eq!(rt.module_code[0], 5);
        assert_eq!(rt.module_code_valid[0], 1);
        assert_eq!(rt.module_slots[0].pose_count, 0);
        assert_eq!(rt.module_snapshots[0], [0xAA; 3448]);
        // Same/lower code is skipped.
        cf10_apply_slot(&mut rt, 0, 5, Some(&pose), Some((1.5, 2.5)), 1000);
        cf10_apply_slot(&mut rt, 0, 4, Some(&pose), Some((1.5, 2.5)), 1000);
        assert_eq!(rt.module_slots[0].pose_count, 0);
        // Higher code refreshes the slot ring, aux pair, V2 and snapshot.
        cf10_apply_slot(&mut rt, 0, 6, Some(&pose), Some((1.5, 2.5)), 2000);
        assert_eq!(rt.module_code[0], 6);
        assert_eq!(rt.module_slots[0].pose_count, 1);
        assert_eq!(rt.module_slots[0].timestamps[0], 2000);
        assert_eq!(rt.module_slots[0].poses_a[0], pose.0);
        assert_eq!(rt.module_slots[0].pose_x, pose.0);
        assert_eq!(rt.module_slots[0].pose_y, pose.0);
        assert_eq!(rt.module_aux_valid[0], 1);
        assert_eq!(rt.module_aux_cur0[0], 1.5f32.to_bits());
        assert_eq!(rt.module_aux_cur1[0], 2.5f32.to_bits());
        assert_eq!(rt.module_slots[0].aux_d[0], 1.5f32.to_bits());
        assert_eq!(rt.module_slots[0].aux_e[0], 2.5f32.to_bits());
        assert_eq!(rt.module_slots[0].v2_count, 1);
        assert_eq!(rt.module_slots[0].t2[0], 2000);
        assert_eq!(rt.module_snapshots[0], [0u8; 3448]);

        // Invalid pair writes zeros and clears the aux valid byte.
        cf10_apply_slot(&mut rt, 0, 7, Some(&pose), None, 3000);
        assert_eq!(rt.module_aux_valid[0], 0);
        assert_eq!(rt.module_aux_cur0[0], 0);
        assert_eq!(rt.module_aux_cur1[0], 0);
        assert_eq!(rt.module_slots[0].aux_d[0], 0);
        assert_eq!(rt.module_slots[0].aux_e[0], 0);

        // Global field4 match resets global history, instances, transition,
        // cache and the 4 snapshot entries.
        rt.global_history.field4 = 77;
        rt.global_history.object = 9;
        rt.global_history.pose_count = 3;
        rt.global_history.timestamps[0] = 123;
        rt.global_history.ready = 1;
        rt.global_history.initialized = 1;
        rt.instance_count = 2;
        rt.timeline.transition_stage = 2;
        rt.timeline.render_t0 = 5;
        rt.timeline.render_t1 = 6;
        rt.qword_986c8 = 7;
        rt.cache_valid = true;
        rt.cache_type = 3;
        rt.visual_base_valid = true;
        rt.snapshots[0].pose_type = 0xFFFF_FFFF;
        rt.snapshots[0].object = 5;
        cf10_apply_slot(&mut rt, 0, 8, Some(&pose), None, 4000);
        assert_eq!(rt.global_history.object, 0);
        assert_eq!(rt.global_history.pose_count, 0);
        assert_eq!(rt.instance_count, 0);
        assert_eq!(rt.timeline.transition_stage, 0);
        assert_eq!(rt.timeline.render_t0, 0);
        assert_eq!(rt.timeline.render_t1, 0);
        assert_eq!(rt.qword_986c8, 0);
        assert!(!rt.cache_valid);
        assert_eq!(rt.cache_type, 0xFFFF_FFFF);
        assert!(!rt.visual_base_valid);
        for snap in &rt.snapshots {
            assert_eq!(snap.object, 0);
            assert_eq!(snap.pose_type, 0);
            assert_eq!(snap.timestamp, 0);
        }
    }

    #[test]
    fn a320_rebase_shifts_global_snapshots_instances_and_modules() {
        let mut rt = test_runtime();
        rt.frequency = 1_000_000;
        rt.global_history.pose_count = 2;
        rt.global_history.timestamps[0] = 1_000_000;
        rt.global_history.timestamps[1] = 2_000_000;
        rt.timeline.render_t0 = 100;
        rt.timeline.render_t1 = 200;
        rt.qword_986c8 = 300;
        rt.snapshots[0].history.pose_count = 2;
        rt.snapshots[0].history.timestamps[0] = 1_000_000;
        rt.snapshots[0].history.timestamps[1] = 1_500_000;
        rt.snapshots[0].timestamp = 1_500_000;
        rt.instance_count = 1;
        rt.instances[0].history.pose_count = 2;
        rt.instances[0].history.timestamps[0] = 1_000_000;
        rt.instances[0].history.timestamps[1] = 2_000_000;
        rt.instances[0].history.v1_count = 1;
        rt.instances[0].history.t1[0] = 2_000_000;
        rt.instances[0].timestamp = 2_000_000;
        rt.module_active[0] = true;
        rt.module_slots[0].pose_count = 2;
        rt.module_slots[0].timestamps[0] = 1_000_000;
        rt.module_slots[0].timestamps[1] = 2_000_000;
        rt.module_slots[0].v2_count = 1;
        rt.module_slots[0].t2[0] = 2_000_000;
        apply_rebase(&mut rt, 5_000_000, 1_000_000);
        // Global anchor = 5_000_000 - 15625; delta = anchor - 2_000_000.
        assert_eq!(&rt.global_history.timestamps[0..2], &[3_984_375, 4_984_375]);
        // Snapshot uses its own last timestamp against the same anchor.
        assert_eq!(
            &rt.snapshots[0].history.timestamps[0..2],
            &[4_484_375, 4_984_375]
        );
        assert_eq!(rt.snapshots[0].timestamp, 4_984_375);
        // Instances use the global delta.
        assert_eq!(
            &rt.instances[0].history.timestamps[0..2],
            &[3_984_375, 4_984_375]
        );
        assert_eq!(rt.instances[0].history.t1[0], 4_984_375);
        assert_eq!(rt.instances[0].timestamp, 4_984_375);
        assert_eq!(rt.timeline.render_t0, 2_984_475);
        assert_eq!(rt.timeline.render_t1, 2_984_575);
        assert_eq!(rt.qword_986c8, 2_984_675);
        // Module slots use the frequency/32 anchor (v3).
        assert_eq!(
            &rt.module_slots[0].timestamps[0..2],
            &[3_968_750, 4_968_750]
        );
        assert_eq!(rt.module_slots[0].t2[0], 4_968_750);
    }

    #[test]
    fn rebuild_13080_gate_and_failure_paths() {
        let mut rt = test_runtime();
        rt.frequency = 6400;
        rt.vehicle_render_local_interpolation = false;
        let mut dest = PoseHistory::new();
        // Destination must be empty.
        dest.pose_count = 1;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        // No instances.
        let mut dest = PoseHistory::new();
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        // Instance count > 8.
        rt.instance_count = 9;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        // Valid last instance.
        rt.instance_count = 1;
        rt.instances[0].history.initialized = 1;
        rt.instances[0].history.ready = 1;
        rt.instances[0].history.object = 10;
        rt.instances[0].history.pose_count = 3;
        rt.instances[0].history.timestamps[0] = 1000;
        rt.instances[0].history.timestamps[1] = 2000;
        rt.instances[0].history.timestamps[2] = 3000;
        rt.instances[0].pose_type = 5;
        // Gate: initialized / ready / count / type 19,23.
        rt.instances[0].history.initialized = 0;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].history.initialized = 1;
        rt.instances[0].history.ready = 0;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].history.ready = 1;
        let good_count = rt.instances[0].history.pose_count;
        rt.instances[0].history.pose_count = 0;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].history.pose_count = 9;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].history.pose_count = good_count;
        rt.instances[0].pose_type = 19;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].pose_type = 23;
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        rt.instances[0].pose_type = 5;
        // Timestamp gate: last must be strictly older and <= frequency/32 (200).
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3000));
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 2999));
        assert!(!rebuild_history_from_instance_13080(&mut dest, &rt, 3201));
        assert_eq!(dest.pose_count, 0);
        // Boundary 3200 is accepted.
        assert!(rebuild_history_from_instance_13080(&mut dest, &rt, 3200));
    }

    #[test]
    fn rebuild_13080_populates_entries_and_last_six_window() {
        let mut rt = test_runtime();
        rt.frequency = 6400;
        rt.vehicle_render_local_interpolation = false;
        rt.instance_count = 1;
        let inst = &mut rt.instances[0];
        inst.history.initialized = 1;
        inst.history.ready = 1;
        inst.history.object = 10;
        inst.history.pose_count = 3;
        inst.history.timestamps[0] = 1000;
        inst.history.timestamps[1] = 2000;
        inst.history.timestamps[2] = 3000;
        inst.history.poses_a[0] = make_pose(1.0).0;
        inst.history.poses_a[1] = make_pose(2.0).0;
        inst.history.poses_a[2] = make_pose(3.0).0;
        inst.pose_type = 5;
        let mut dest = PoseHistory::new();
        assert!(rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        assert_eq!(dest.pose_count, 3);
        assert_eq!(&dest.timestamps[0..3], &[1000, 2000, 3000]);
        assert_eq!(dest.poses_a[0], make_pose(1.0).0);
        assert_eq!(dest.poses_a[1], make_pose(2.0).0);
        assert_eq!(dest.poses_a[2], make_pose(3.0).0);

        // Count 8 replays only the last 6 entries (indices 2..7).
        let mut big = Runtime::default();
        big.frequency = 6400;
        big.instance_count = 1;
        let inst = &mut big.instances[0];
        inst.history.initialized = 1;
        inst.history.ready = 1;
        inst.history.object = 20;
        inst.history.pose_count = 8;
        for i in 0..8 {
            inst.history.timestamps[i] = (i as u64 + 1) * 100;
            inst.history.poses_a[i] = make_pose(i as f32).0;
        }
        inst.pose_type = 5;
        let mut dest = PoseHistory::new();
        assert!(rebuild_history_from_instance_13080(&mut dest, &big, 850));
        assert_eq!(dest.pose_count, 6);
        assert_eq!(&dest.timestamps[0..6], &[300, 400, 500, 600, 700, 800]);
        assert_eq!(dest.poses_a[0], make_pose(2.0).0);
        assert_eq!(dest.poses_a[5], make_pose(7.0).0);
    }

    #[test]
    fn rebuild_13080_applies_v1_offset_and_orientation() {
        let mut rt = test_runtime();
        rt.frequency = 6400;
        rt.vehicle_render_local_interpolation = true;
        rt.instance_count = 1;
        let inst = &mut rt.instances[0];
        inst.history.initialized = 1;
        inst.history.ready = 1;
        inst.history.object = 10;
        inst.history.field8 = 55;
        inst.history.pose_count = 3;
        inst.history.timestamps[0] = 1000;
        inst.history.timestamps[1] = 2000;
        inst.history.timestamps[2] = 3000;
        inst.history.poses_a[0] = make_pose(1.0).0;
        inst.history.poses_a[1] = make_pose(2.0).0;
        inst.history.poses_a[2] = make_pose(3.0).0;
        inst.history.scalar2_valid = [1; 8];
        inst.history.v1_count = 2;
        inst.history.t1[0] = 1000;
        inst.history.t1[1] = 3000;
        inst.history.v1[0] = [0.0, 0.0, 0.0];
        inst.history.v1[1] = [10.0, 20.0, 30.0];
        inst.pose_type = 5;
        // Module keyed by history.field8 = 55 for 0x10012640.
        rt.module_active[0] = true;
        rt.module_slots[0].initialized = 1;
        rt.module_slots[0].object = 55;
        rt.module_slots[0].pose_count = 2;
        rt.module_slots[0].timestamps[0] = 500;
        rt.module_slots[0].timestamps[1] = 5000;
        rt.module_slots[0].poses_a[0] = make_pose(100.0).0;
        rt.module_slots[0].poses_a[1] = make_pose(100.0).0;
        let mut dest = PoseHistory::new();
        assert!(rebuild_history_from_instance_13080(&mut dest, &rt, 3050));
        assert_eq!(dest.pose_count, 3);
        // 12530 V1 offset at T = [1000, 2000, 3000] over t1 [1000, 3000]:
        // T=1000 at_start offset 0; T=2000 alpha 0.5 -> [5,10,15];
        // T=3000 at_end -> [10,20,30].
        assert_eq!(&dest.poses_a[0][0..3], &[1.0, 0.0, 0.0]);
        assert_eq!(&dest.poses_a[1][0..3], &[7.0, 10.0, 15.0]);
        assert_eq!(&dest.poses_a[2][0..3], &[13.0, 20.0, 30.0]);
        // 12640 replaced the basis (not identity anymore) but kept position.
        let identity_basis = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_ne!(&dest.poses_a[0][3..12], &identity_basis);
        assert!(dest.poses_a.iter().all(|p| p.iter().all(|v| v.is_finite())));

        // Without the module, 12640 fails and the basis remains identity
        // while the 12530 offset is still applied.
        rt.module_active[0] = false;
        rt.module_slots[0] = PoseHistory::new();
        let mut dest2 = PoseHistory::new();
        assert!(rebuild_history_from_instance_13080(&mut dest2, &rt, 3050));
        assert_eq!(dest2.pose_count, 3);
        assert_eq!(&dest2.poses_a[0][0..3], &[1.0, 0.0, 0.0]);
        assert_eq!(&dest2.poses_a[0][3..12], &identity_basis);
    }

    #[test]
    fn frame_probe_pre_context_counters() {
        // Cache hit with byte_100944AC = 1 and alpha 0.5 -> LABEL_67 counts
        // w70[0], w70[1], w80[0]; w80[1] stays 0 when AD = 0.
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = true;
        rt.cache_interpolated = false;
        rt.cache_alpha = 0.5;
        rt.cache_pose = make_pose(7.0).0;
        rt.global_history.pose_count = 0;
        let raw = make_pose(1.0);
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 1]);
        assert_eq!(rt.w80, [1, 0]);
        assert_eq!(rt.w90, [0, 0]);
        assert_eq!(rt.wa0, [0, 0]);
        assert_eq!(rt.context_pose, make_pose(7.0).0);
        assert!(rt.context_ready);

        // Cache hit AC=1 and AD=1: both w80 counters increment.
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = true;
        rt.cache_interpolated = true;
        rt.cache_alpha = 0.5;
        rt.cache_pose = make_pose(7.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 1]);
        assert_eq!(rt.w80, [1, 1]);

        // Alpha 0.0 is outside (0.0001, 0.9999): w80[0] not incremented.
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = true;
        rt.cache_interpolated = false;
        rt.cache_alpha = 0.0;
        rt.cache_pose = make_pose(7.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 1]);
        assert_eq!(rt.w80, [0, 0]);

        // Cache hit AC=0, AD=1: no LABEL_67; ready set and w80[1]++.
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = false;
        rt.cache_interpolated = true;
        rt.cache_pose = make_pose(7.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 0]);
        assert_eq!(rt.w80, [0, 1]);
        assert!(rt.context_ready);

        // Cache hit AC=0, AD=0 with fallback allowed: w80[1]++; with
        // tracking installed the LABEL_94 jump skips ready and w80[1].
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = false;
        rt.cache_interpolated = false;
        rt.cache_pose = make_pose(7.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 0]);
        assert_eq!(rt.w80, [0, 1]);
        assert!(rt.context_ready);
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.tracking_installed = true;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = false;
        rt.cache_interpolated = false;
        rt.cache_pose = make_pose(7.0).0;
        rt.context_ready = false;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [1, 0]);
        assert_eq!(rt.w80, [0, 0]);
        assert!(!rt.context_ready);

        // Cache miss but 0x10011CB0 succeeds (alpha 0.4): LABEL_67 path
        // increments w70[0], w70[1], w80[0] and stores AC=1/AD=0.
        let mut rt = test_runtime();
        rt.frequency = 6400;
        rt.timeline.frequency = 6400;
        rt.frame_probe_enabled = true;
        rt.history_type = 5;
        rt.global_history.initialized = 1;
        rt.global_history.ready = 1;
        rt.global_history.object = 100;
        rt.global_history.pose_count = 2;
        rt.global_history.timestamps[0] = 1000;
        rt.global_history.timestamps[1] = 2000;
        rt.global_history.poses_a[0] = make_pose(1.0).0;
        rt.global_history.poses_a[1] = make_pose(2.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 1500, 100, 6400);
        assert_eq!(rt.w70, [1, 1]);
        assert_eq!(rt.w80, [1, 0]);
        assert!(rt.cache_valid);
        assert!(rt.cache_transition);
        assert!(!rt.cache_interpolated);
        assert!((rt.cache_pose[0] - 1.4).abs() < 1e-5);

        // Disabled: nothing increments.
        let mut rt = test_runtime();
        rt.frame_probe_enabled = false;
        rt.cache_valid = true;
        rt.cache_obj = 100;
        rt.cache_type = 5;
        rt.cache_timestamp = 5000;
        rt.cache_prev_slot = 0;
        rt.cache_prev_value = 0;
        rt.cache_prev_count = 0;
        rt.cache_transition = true;
        rt.cache_alpha = 0.5;
        rt.cache_pose = make_pose(7.0).0;
        pre_context_central(&mut rt, 100, 5, &raw, 5000, 100, 6400);
        assert_eq!(rt.w70, [0, 0]);
        assert_eq!(rt.w80, [0, 0]);
    }

    #[test]
    fn frame_probe_pose_history_counter() {
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        rt.instance_count = 0;
        let raw = make_pose(1.0);
        let cam = Da90Camera {
            object: 10,
            pose_type: 5,
            entry: None,
            raw_pose: raw,
            field4: 0,
            field8: 0,
        };
        da90_core(&mut rt, 1000, 2, 1_000_000, 16_000, Some(cam));
        assert_eq!(rt.frame_probe_count, 1);
        // cam == None (early skip to LABEL_153) does not count.
        da90_core(&mut rt, 2000, 2, 1_000_000, 16_000, None);
        assert_eq!(rt.frame_probe_count, 1);
        // Disabled: no increment.
        rt.frame_probe_enabled = false;
        let cam = Da90Camera {
            object: 10,
            pose_type: 5,
            entry: None,
            raw_pose: raw,
            field4: 0,
            field8: 0,
        };
        da90_core(&mut rt, 3000, 2, 1_000_000, 16_000, Some(cam));
        assert_eq!(rt.frame_probe_count, 1);
    }

    #[test]
    fn frame_probe_written_pose_hash_mode_and_177e0() {
        let mut rt = test_runtime();
        rt.frame_probe_enabled = true;
        let mut expanded = [0.0f32; 24];
        for (i, slot) in expanded.iter_mut().enumerate() {
            *slot = i as f32 + 0.5;
        }
        // First mode-0 write: no prior hash, so wa0[0] stays 0.
        frame_probe_observe_written_pose(&mut rt, 0, &expanded);
        assert_eq!(rt.w90, [1, 0]);
        assert_eq!(rt.wa0, [0, 0]);
        assert!(rt.pose_hash_valid);
        for i in 0..23 {
            assert_eq!(rt.pose_hash[i], expanded[i].to_bits());
        }
        // Identical 92 bytes: no wa0[0] change.
        frame_probe_observe_written_pose(&mut rt, 0, &expanded);
        assert_eq!(rt.w90, [2, 0]);
        assert_eq!(rt.wa0, [0, 0]);
        // Change inside first 92 bytes: wa0[0]++.
        expanded[22] += 1.0;
        frame_probe_observe_written_pose(&mut rt, 0, &expanded);
        assert_eq!(rt.w90, [3, 0]);
        assert_eq!(rt.wa0, [1, 0]);
        assert_eq!(rt.pose_hash[22], expanded[22].to_bits());
        // Change only the 24th float (byte 92..95): ignored by the 92-byte
        // comparison.
        expanded[23] += 1.0;
        frame_probe_observe_written_pose(&mut rt, 0, &expanded);
        assert_eq!(rt.w90, [4, 0]);
        assert_eq!(rt.wa0, [1, 0]);
        // Mode 1: w90[1]++ only; hash not compared/updated.
        let old_hash = rt.pose_hash;
        expanded[0] += 1.0;
        frame_probe_observe_written_pose(&mut rt, 1, &expanded);
        assert_eq!(rt.w90, [4, 1]);
        assert_eq!(rt.wa0, [1, 0]);
        assert_eq!(rt.pose_hash, old_hash);
        // Disabled: no counters and no hash update.
        rt.frame_probe_enabled = false;
        expanded[0] += 1.0;
        frame_probe_observe_written_pose(&mut rt, 0, &expanded);
        assert_eq!(rt.w90, [4, 1]);
        assert_eq!(rt.wa0, [1, 0]);
        assert_eq!(rt.pose_hash, old_hash);

        // Global API: enable/disable, snapshot and 0x100177E0 counter.
        let _guard = test_guard();
        reset_for_test();
        assert!(!frame_probe_enabled());
        frame_probe_note_177e0();
        assert_eq!(frame_probe_snapshot().wa0, [0, 0]);
        set_frame_probe_enabled(true);
        assert!(frame_probe_enabled());
        frame_probe_note_177e0();
        frame_probe_note_177e0();
        let snap = frame_probe_snapshot();
        assert!(snap.enabled);
        assert_eq!(snap.wa0, [0, 2]);
        assert_eq!(snap.w90, [0, 0]);
        set_frame_probe_enabled(false);
        frame_probe_note_177e0();
        assert_eq!(frame_probe_snapshot().wa0, [0, 2]);
    }

    #[test]
    fn frame_probe_reset_preserves_globals() {
        let _guard = test_guard();
        reset_for_test();
        set_frame_probe_enabled(true);
        {
            let mut rt = lock();
            rt.frame_probe_count = 7;
            rt.w70 = [1, 2];
            rt.w80 = [3, 4];
            rt.w90 = [5, 6];
            rt.wa0 = [7, 8];
            rt.pose_hash = [9; 23];
            rt.pose_hash_valid = true;
        }
        let check = |rt: &Runtime| {
            assert!(rt.frame_probe_enabled);
            assert_eq!(rt.frame_probe_count, 7);
            assert_eq!(rt.w70, [1, 2]);
            assert_eq!(rt.w80, [3, 4]);
            assert_eq!(rt.w90, [5, 6]);
            assert_eq!(rt.wa0, [7, 8]);
            assert_eq!(rt.pose_hash, [9; 23]);
            assert!(rt.pose_hash_valid);
        };
        reset_all();
        check(&lock());
        {
            let mut rt = lock();
            reset_state_locked(&mut rt);
            check(&rt);
        }
        init();
        check(&lock());
        // Runtime::default has zeroed probe globals.
        let fresh = Runtime::default();
        assert!(!fresh.frame_probe_enabled);
        assert_eq!(fresh.frame_probe_count, 0);
        assert_eq!(fresh.w70, [0, 0]);
        assert_eq!(fresh.w80, [0, 0]);
        assert_eq!(fresh.w90, [0, 0]);
        assert_eq!(fresh.wa0, [0, 0]);
        assert!(!fresh.pose_hash_valid);
        reset_for_test();
    }
}
