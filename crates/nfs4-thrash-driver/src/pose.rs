//! Pure-Rust port of the retail camera/vehicle render-pose state and math
//! (THRASH driver `vulkana.dll`, F89/F93).
//!
//! This module is deliberately self-contained: it contains no game pointers,
//! no FFI, no hooks and no global state.  Every retail address in comments is
//! the `vulkana.dll` function that the pure logic below mirrors.
//!
//! Layout summary:
//! * [`PoseHistory`] is a 2112-byte (`0x840`) value compatible with the fields
//!   of retail `dword_110CEAB0`, the 16 module slots at `unk_110CF780`
//!   (528 dwords each) and the first 2112 bytes of each 8-entry instance
//!   snapshot at `unk_10090200` (2128 bytes/entry).
//! * [`CentralPoseEntry`] is the 152-byte (`0x98`) entry of the 16-entry
//!   central pose table at `unk_1008C5E0`.
//! * [`PauseCameraCache`] mirrors the 64-byte cache at `0x110CF718`.
//! * [`Timeline`] holds the QPC/timeline fields consumed by the retail alpha
//!   formulas (`0x1000F810`, `0x1000F9C0`) and tick interval (`0x10010740`).
//!
//! The fields and branches are documented per retail function address in the
//! method comments.

// ---------------------------------------------------------------------------
// Fixed offsets of the 2112-byte PoseHistory (retail `dword_110CEAB0`).
// ---------------------------------------------------------------------------

/// Field offsets of [`PoseHistory`] (retail layout at `dword_110CEAB0`).
pub mod pose_history_offsets {
    pub const OBJECT: usize = 0x000;
    pub const FIELD4: usize = 0x004;
    pub const FIELD8: usize = 0x008;
    pub const SOURCE_PTR: usize = 0x00C;
    pub const READY: usize = 0x010;
    pub const EFFECTIVE_POS: usize = 0x014;
    pub const EFFECTIVE_POS_VALID: usize = 0x020;
    pub const TYPE9_A: usize = 0x024;
    pub const TYPE9_B: usize = 0x028;
    pub const TYPE9_VALID: usize = 0x02C;
    pub const AUX_VALUE: usize = 0x030;
    pub const AUX_VALID: usize = 0x034;
    pub const CONTEXT: usize = 0x038;
    pub const POSE_X: usize = 0x03C;
    pub const POSE_Y: usize = 0x06C;
    pub const POSE_Z: usize = 0x09C;
    pub const INITIALIZED: usize = 0x0CC;
    pub const BYTE_CD: usize = 0x0CD;
    pub const APPLIED: usize = 0x0CE;
    pub const POSE_W: usize = 0x0D0;
    pub const BYTE_100: usize = 0x100;
    pub const RESERVED_104: usize = 0x104;
    pub const POSE_CURRENT: usize = 0x128;
    pub const POSES_A: usize = 0x158;
    pub const POSES_B: usize = 0x2D8;
    pub const B_VALID: usize = 0x458;
    pub const SCALAR1: usize = 0x460;
    pub const SCALAR1_VALID: usize = 0x480;
    pub const SCALAR2: usize = 0x488;
    pub const SCALAR2_VALID: usize = 0x4A8;
    pub const POSES_C: usize = 0x4B0;
    pub const C_VALID: usize = 0x630;
    pub const TIMESTAMPS: usize = 0x638;
    pub const AUX_D: usize = 0x678;
    pub const AUX_E: usize = 0x698;
    pub const POSE_COUNT: usize = 0x6B8;
    pub const V1: usize = 0x6BC;
    pub const V1_PAD: usize = 0x71C;
    pub const T1: usize = 0x720;
    pub const V1_COUNT: usize = 0x760;
    pub const V2: usize = 0x764;
    pub const V2_PAD: usize = 0x7C4;
    pub const T2: usize = 0x7C8;
    pub const V2_COUNT: usize = 0x808;
    pub const OUT_POSE: usize = 0x80C;
    pub const OUT_FLAGS: usize = 0x83C;
    pub const SIZE: usize = 0x840;
}

/// Field offsets of [`CentralPoseEntry`] (retail `unk_1008C5E0`, stride 152).
pub mod central_pose_offsets {
    pub const OBJECT: usize = 0x00;
    pub const FIELD4: usize = 0x04;
    pub const POSE_TYPE: usize = 0x08;
    pub const SLOT: usize = 0x0C;
    pub const RAW_POSE: usize = 0x10;
    pub const SOURCE_OBJECT: usize = 0x40;
    pub const SOURCE_POSE: usize = 0x44;
    pub const LENS: usize = 0x74;
    pub const LENS_VALID: usize = 0x78;
    pub const SCALAR80: usize = 0x7C;
    pub const SCALAR80_VALID: usize = 0x80;
    pub const TYPE9_INDEX: usize = 0x84;
    pub const TYPE9_LIMIT: usize = 0x88;
    pub const TYPE9_VALID: usize = 0x8C;
    pub const AUX: usize = 0x90;
    pub const AUX_VALID: usize = 0x94;
    pub const SIZE: usize = 0x98;
}

/// Constants shared by the retail math routines.
pub mod constants {
    /// `sub_100011F0` square-root guard and the basis normalization threshold
    /// used by `0x1000FAA0`, `0x1000FB40` and `0x1000FD60`.
    pub const NORM_SQ_EPS: f32 = 0.000_001;
    /// Lower bound for lens/projection values in `0x1000FAA0`-adjacent code
    /// and the central-pose validation rules.
    /// Binary32 value of the retail threshold printed as `0.000099999997`
    /// (`0.0001f32` is bit-identical).
    pub const LENS_EPS: f32 = 0.000_1;
    /// Double-precision threshold used by `0x10012D10` for its computed
    /// projection factors.
    pub const LENS_EPS_F64: f64 = 0.000_099_999_997;
    /// `0x10012D10` rejects non-zero lens values at or below this threshold.
    pub const LENS_ZERO_EPS: f32 = 0.000_1;
    /// Upper bound for lens/projection values (`dword_1007D8A0` = 100000.0f).
    pub const LENS_MAX: f32 = 100_000.0;
}

// ---------------------------------------------------------------------------
// Pose12: 48-byte pose (position + 3x3 basis).
// ---------------------------------------------------------------------------

/// Twelve floats: position `[0..3]` followed by a 3x3 basis `[3..12]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose12(pub [f32; 12]);

fn read_f32_le(src: &[u8], off: usize) -> Option<f32> {
    let bytes: [u8; 4] = src.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(f32::from_le_bytes(bytes))
}

fn write_f32_le(dst: &mut [u8], off: usize, value: f32) -> bool {
    let Some(slot) = dst.get_mut(off..off.saturating_add(4)) else {
        return false;
    };
    slot.copy_from_slice(&value.to_le_bytes());
    true
}

impl Pose12 {
    /// Raw byte size of a pose.
    pub const BYTES: usize = 48;
    /// Minimum camera-object size needed by `0x10008E80`/`0x10009770`.
    pub const CAMERA_OBJECT_BYTES: usize = 80;
    /// Minimum source-object size needed by `0x10009820`/`0x10009B20`.
    pub const SOURCE_OBJECT_BYTES: usize = 88;

    #[inline]
    pub fn from_array(values: [f32; 12]) -> Self {
        Self(values)
    }

    #[inline]
    pub fn as_array(&self) -> &[f32; 12] {
        &self.0
    }

    /// Position `[0..3]`.
    #[inline]
    pub fn position(&self) -> [f32; 3] {
        [self.0[0], self.0[1], self.0[2]]
    }

    /// All twelve values pass retail `sub_10049CB0` (neither NaN nor Inf).
    #[inline]
    pub fn is_finite(&self) -> bool {
        self.0.iter().all(|v| v.is_finite())
    }

    /// Retail `0x10008E80`: read the camera-object pose layout.
    ///
    /// Object fields: position at byte offsets `+20/+24/+28`, 3x3 basis at
    /// `+44..+79`.  Returns `None` if `obj` is shorter than 80 bytes.
    pub fn from_camera_object(obj: &[u8]) -> Option<Self> {
        if obj.len() < Self::CAMERA_OBJECT_BYTES {
            return None;
        }
        let mut out = [0.0f32; 12];
        for (i, slot) in out.iter_mut().take(3).enumerate() {
            *slot = read_f32_le(obj, 20 + 4 * i)?;
        }
        for (i, slot) in out.iter_mut().skip(3).enumerate() {
            *slot = read_f32_le(obj, 44 + 4 * i)?;
        }
        Some(Self(out))
    }

    /// Retail `0x10009820`: read the source-object pose layout.
    ///
    /// Source fields: position at `+8/+12/+16`, 3x3 basis at `+52..+87`.
    /// Returns `None` if `src` is shorter than 88 bytes.
    pub fn from_source_object(src: &[u8]) -> Option<Self> {
        if src.len() < Self::SOURCE_OBJECT_BYTES {
            return None;
        }
        let mut out = [0.0f32; 12];
        for (i, slot) in out.iter_mut().take(3).enumerate() {
            *slot = read_f32_le(src, 8 + 4 * i)?;
        }
        for (i, slot) in out.iter_mut().skip(3).enumerate() {
            *slot = read_f32_le(src, 52 + 4 * i)?;
        }
        Some(Self(out))
    }

    /// Retail `0x10009770`: write the camera-object pose layout.
    ///
    /// Returns `false` (without writing) when `obj` is shorter than 80 bytes.
    pub fn write_to_camera_object(&self, obj: &mut [u8]) -> bool {
        if obj.len() < Self::CAMERA_OBJECT_BYTES {
            return false;
        }
        for i in 0..3 {
            if !write_f32_le(obj, 20 + 4 * i, self.0[i]) {
                return false;
            }
        }
        for i in 0..9 {
            if !write_f32_le(obj, 44 + 4 * i, self.0[3 + i]) {
                return false;
            }
        }
        true
    }

    /// Retail `0x10009B20`: write the source-object pose layout.
    ///
    /// Returns `false` (without writing) when `src` is shorter than 88 bytes.
    pub fn write_to_source_object(&self, src: &mut [u8]) -> bool {
        if src.len() < Self::SOURCE_OBJECT_BYTES {
            return false;
        }
        for i in 0..3 {
            if !write_f32_le(src, 8 + 4 * i, self.0[i]) {
                return false;
            }
        }
        for i in 0..9 {
            if !write_f32_le(src, 52 + 4 * i, self.0[3 + i]) {
                return false;
            }
        }
        true
    }

    /// Retail `0x1000FAA0`: normalize a 3-vector in place.
    ///
    /// Returns `false` and leaves `v` unchanged when `|v|^2 < 1e-6`.
    pub fn normalize3(v: &mut [f32; 3]) -> bool {
        let norm2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        if norm2 < constants::NORM_SQ_EPS {
            return false;
        }
        let inv = 1.0f32 / norm2.sqrt();
        v[0] *= inv;
        v[1] *= inv;
        v[2] *= inv;
        true
    }

    /// Retail `0x1000FB40`: normalize the first basis vector, Gram-Schmidt the
    /// second, and rebuild the third from their cross product while preserving
    /// the original handedness (sign of the dot product with the old third).
    pub fn orthonormalize(&mut self) {
        let old3 = [self.0[9], self.0[10], self.0[11]];
        let mut b1 = [self.0[3], self.0[4], self.0[5]];
        let norm1 = b1[0] * b1[0] + b1[1] * b1[1] + b1[2] * b1[2];
        if norm1.is_nan() || norm1 < constants::NORM_SQ_EPS {
            return;
        }
        let inv1 = 1.0f32 / norm1.sqrt();
        b1[0] *= inv1;
        b1[1] *= inv1;
        b1[2] *= inv1;
        self.0[3] = b1[0];
        self.0[4] = b1[1];
        self.0[5] = b1[2];

        let mut b2 = [self.0[6], self.0[7], self.0[8]];
        let dot = b2[0] * b1[0] + b2[1] * b1[1] + b2[2] * b1[2];
        b2[0] -= dot * b1[0];
        b2[1] -= dot * b1[1];
        b2[2] -= dot * b1[2];
        self.0[6] = b2[0];
        self.0[7] = b2[1];
        self.0[8] = b2[2];

        let norm2 = b2[0] * b2[0] + b2[1] * b2[1] + b2[2] * b2[2];
        if norm2.is_nan() || norm2 < constants::NORM_SQ_EPS {
            return;
        }
        let inv2 = 1.0f32 / norm2.sqrt();
        b2[0] *= inv2;
        b2[1] *= inv2;
        b2[2] *= inv2;
        self.0[6] = b2[0];
        self.0[7] = b2[1];
        self.0[8] = b2[2];

        let cross = [
            b1[1] * b2[2] - b1[2] * b2[1],
            b1[2] * b2[0] - b1[0] * b2[2],
            b1[0] * b2[1] - b1[1] * b2[0],
        ];
        let sign = if cross[0] * old3[0] + cross[1] * old3[1] + cross[2] * old3[2] >= 0.0 {
            1.0f32
        } else {
            -1.0f32
        };
        self.0[9] = cross[0] * sign;
        self.0[10] = cross[1] * sign;
        self.0[11] = cross[2] * sign;
    }

    /// Retail `0x1000FD60`: interpolate `older` -> `newer` by `alpha`
    /// (`out = older + (newer - older) * alpha`) using double intermediates,
    /// then orthonormalize the basis with `0x1000FB40`.
    pub fn interpolate(newer: &Self, older: &Self, alpha: f64) -> Self {
        let mut out = [0.0f32; 12];
        for (i, slot) in out.iter_mut().enumerate() {
            let value = older.0[i] as f64 + (newer.0[i] as f64 - older.0[i] as f64) * alpha;
            *slot = value as f32;
        }
        let mut pose = Self(out);
        pose.orthonormalize();
        pose
    }
}

// ---------------------------------------------------------------------------
// PoseHistory (2112 bytes).
// ---------------------------------------------------------------------------

use pose_history_offsets as ph;

/// Pure helper for `0x1000A280`: target-anchor rebase delta for a history
/// whose last timestamp is `last_history_timestamp`.
///
/// `0x1000A320` calls `0x1000A280(timestamp - interval)` with `interval` equal
/// to `freq/64` (main ring plus V1 ring) or `freq/32` (V2 ring).
/// Returns 0 when there is no valid timestamp to shift.
pub fn rebase_shift(timestamp: i64, last_history_timestamp: Option<i64>, interval: i64) -> i64 {
    if timestamp <= 0 || interval <= 0 {
        return 0;
    }
    let anchor = timestamp.wrapping_sub(interval);
    if anchor <= 0 {
        return 0;
    }
    match last_history_timestamp {
        Some(last) if last > 0 => anchor.wrapping_sub(last),
        _ => 0,
    }
}

/// One entry of the 16-slot central pose table (`0x10008E80`..`0x10009B20`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CentralPoseEntry {
    /// Object pointer passed as `a1`.
    pub object: u32,
    /// `*(u32*)(obj + 4)` for types 16/17.
    pub field4: u32,
    /// Object type.
    pub pose_type: u32,
    /// Slot (0 or 1).
    pub slot: u32,
    /// Raw pose from `0x10008E80`.
    pub raw_pose: [f32; 12],
    /// Source object pointer (`*(u32*)(obj + 4)`) for types in `0x10008F80`.
    pub source_object: u32,
    /// Effective pose from `0x10009820`.
    pub source_pose: [f32; 12],
    /// `*(f32*)(obj + 84)`.
    pub lens: f32,
    /// `lens` is finite and in `[0, 100000)`.
    pub lens_valid: u8,
    pub _pad_121: [u8; 3],
    /// `*(f32*)(obj + 80)`.
    pub scalar80: f32,
    /// `scalar80` is finite and `|v| < 100000`.
    pub scalar80_valid: u8,
    pub _pad_129: [u8; 3],
    /// `*(u32*)(0x660F88 + 4*slot)` for type 9.
    pub type9_index: u32,
    /// `MEMORY[0x65A9D0]` for type 9.
    pub type9_limit: u32,
    /// `type9_limit > 1 && type9_index < type9_limit`.
    pub type9_valid: u8,
    pub _pad_141: [u8; 3],
    /// `*(u32*)(0x661968 + 4*slot)` for types `{1..6,10,22,26,29}`.
    pub aux: u32,
    /// `aux <= 3`.
    pub aux_valid: u8,
    pub _pad_149: [u8; 3],
}

impl CentralPoseEntry {
    pub const SIZE: usize = central_pose_offsets::SIZE;

    pub fn new() -> Self {
        Self {
            object: 0,
            field4: 0,
            pose_type: 0,
            slot: 0,
            raw_pose: [0.0; 12],
            source_object: 0,
            source_pose: [0.0; 12],
            lens: 0.0,
            lens_valid: 0,
            _pad_121: [0; 3],
            scalar80: 0.0,
            scalar80_valid: 0,
            _pad_129: [0; 3],
            type9_index: 0,
            type9_limit: 0,
            type9_valid: 0,
            _pad_141: [0; 3],
            aux: 0,
            aux_valid: 0,
            _pad_149: [0; 3],
        }
    }
}

impl Default for CentralPoseEntry {
    fn default() -> Self {
        Self::new()
    }
}

/// Object memory reads required by `0x10009060`, injected so tests and the
/// host build never touch game memory.
pub trait CentralPoseSource {
    /// Retail `0x10008E80(obj)`.
    fn camera_pose(&mut self, object: u32) -> Option<Pose12>;
    /// Retail `0x10009820(source_object)`.
    fn source_pose(&mut self, source_object: u32) -> Option<Pose12>;
    /// Retail `*(u32*)(obj + 4)`.
    fn field4(&mut self, object: u32) -> u32;
    /// Retail `*(f32*)(obj + 80)`.
    fn field80(&mut self, object: u32) -> f32;
    /// Retail `*(f32*)(obj + 84)`.
    fn field84(&mut self, object: u32) -> f32;
    /// Retail `*(u32*)(0x660F88 + 4*slot)`.
    fn type9_index(&mut self, slot: u32) -> u32;
    /// Retail `MEMORY[0x65A9D0]`.
    fn type9_limit(&mut self) -> u32;
    /// Retail `*(u32*)(0x661968 + 4*slot)`.
    fn aux_661968(&mut self, slot: u32) -> u32;
}

/// 16-entry central pose table plus the retail global state around it
/// (`dword_110B3850`, `byte_1109913E`, `byte_110B385C`, `dword_110B3A1C[2]`).
#[derive(Clone, Debug, PartialEq)]
pub struct CentralPoseTable {
    pub entries: [CentralPoseEntry; 16],
    /// `dword_110B3850`.
    pub count: u32,
    /// `byte_1109913E`.
    pub overflow: bool,
    /// `byte_110B385C` (written by `0x10008F30`).
    pub gate: bool,
    /// `dword_110B3A1C[0..2]` (type-9 pending completed objects).
    pub pending_slots: [u32; 2],
    /// Mirror of `byte_110990FD` used by `lookup` (`0x100094D0`).
    pub tracking_ready: bool,
    /// Mirror of `byte_110B3885` used by `note_completed_camera_object`
    /// (`0x10008FB0`).
    pub camera_tracking_armed: bool,
}

impl Default for CentralPoseTable {
    fn default() -> Self {
        Self::new()
    }
}

impl CentralPoseTable {
    pub const ENTRY_SIZE: usize = CentralPoseEntry::SIZE;
    pub const ENTRY_COUNT: usize = 16;

    /// All-zero table state (the retail globals are zero-initialized; the
    /// `0x10009BD0` reset clears table count, gate, overflow and pending
    /// slots).
    pub fn new() -> Self {
        Self {
            entries: [CentralPoseEntry::new(); Self::ENTRY_COUNT],
            count: 0,
            overflow: false,
            gate: false,
            pending_slots: [0; 2],
            tracking_ready: false,
            camera_tracking_armed: false,
        }
    }

    /// Retail `0x10009BD0` reset of the table portion.
    ///
    /// Does not clear the external hook-install flags (`byte_110990FD`,
    /// `byte_110B3885`) or `byte_110B2A18`/snapshots which live outside this
    /// table.
    pub fn reset_full(&mut self) {
        for entry in &mut self.entries {
            *entry = CentralPoseEntry::new();
        }
        self.count = 0;
        self.overflow = false;
        self.gate = false;
        self.pending_slots = [0; 2];
    }

    /// Retail `0x10008F30`: clear the per-frame table count, overflow and
    /// pending slots, then compute `byte_110B385C`:
    /// `tracking_ready && simulation_timing && central_sampling`.
    pub fn reset_frame(
        &mut self,
        tracking_ready: bool,
        simulation_timing: bool,
        central_sampling: bool,
    ) -> bool {
        self.count = 0;
        self.overflow = false;
        self.pending_slots = [0; 2];
        self.gate = tracking_ready && simulation_timing && central_sampling;
        self.gate
    }

    /// Retail `0x10008F80`: types that also carry a source-object pose.
    pub fn type_has_source_pose(pose_type: u32) -> bool {
        matches!(pose_type, 1..=7 | 24)
    }

    /// Retail slot rule used by `0x100094D0`: `(mode == 1) ? (MEMORY[0x828FEC] & 1) : 0`.
    pub fn lookup_slot(mode_is_one: bool, flag_828fec: u32) -> u32 {
        if mode_is_one {
            flag_828fec & 1
        } else {
            0
        }
    }

    /// Retail `0x10008FB0`: record the most recently completed camera object
    /// in `dword_110B3A1C[slot]` when both the tracking gate and per-frame
    /// gate are set.
    pub fn note_completed_camera_object(&mut self, object: u32, slot: u32) -> bool {
        if self.camera_tracking_armed && self.gate && object != 0 && slot <= 1 {
            self.pending_slots[slot as usize] = object;
            true
        } else {
            false
        }
    }

    /// Retail `0x10009060`: sample one object update into the table.
    ///
    /// Mirrors the complete gate:
    /// * `byte_110B385C != 0`, `byte_1109913E == 0`, `obj != 0`,
    ///   `type <= 0x1F`, `slot <= 1`;
    /// * type 9 with `byte_110B3885` requires/clears the pending object;
    /// * camera pose and (for `0x10008F80` types) source pose must pass
    ///   `sub_10049CB0` (all values finite);
    /// * deduplicate by `(object, type, slot)` and overflow at entry 17.
    pub fn sample<S: CentralPoseSource>(
        &mut self,
        object: u32,
        pose_type: u32,
        slot: u32,
        source: &mut S,
    ) -> bool {
        if !self.gate || self.overflow || object == 0 || pose_type > 0x1F || slot > 1 {
            return false;
        }
        if pose_type == 9 && self.camera_tracking_armed {
            if self.pending_slots[slot as usize] != object {
                return false;
            }
            self.pending_slots[slot as usize] = 0;
        }

        let Some(camera_pose) = source.camera_pose(object) else {
            return false;
        };
        if !camera_pose.is_finite() {
            return false;
        }

        let count = self.count.min(Self::ENTRY_COUNT as u32) as usize;
        let mut index = None;
        for (i, entry) in self.entries.iter().take(count).enumerate() {
            if entry.object == object && entry.pose_type == pose_type && entry.slot == slot {
                index = Some(i);
                break;
            }
        }
        let index = match index {
            Some(i) => i,
            None => {
                if count >= Self::ENTRY_COUNT {
                    self.overflow = true;
                    return false;
                }
                self.count = (count + 1) as u32;
                count
            }
        };

        let mut entry = CentralPoseEntry::new();
        entry.object = object;
        entry.pose_type = pose_type;
        entry.slot = slot;
        entry.raw_pose = camera_pose.0;

        if pose_type == 16 || pose_type == 17 {
            entry.field4 = source.field4(object);
        }

        if matches!(pose_type, 1..=6 | 10 | 22 | 26 | 29) {
            let aux = source.aux_661968(slot);
            entry.aux = aux;
            entry.aux_valid = (aux <= 3) as u8;
        }

        let lens = source.field84(object);
        entry.lens = lens;
        entry.lens_valid = (lens.is_finite() && (0.0..constants::LENS_MAX).contains(&lens)) as u8;

        let scalar80 = source.field80(object);
        entry.scalar80 = scalar80;
        entry.scalar80_valid = (scalar80.is_finite() && scalar80.abs() < constants::LENS_MAX) as u8;

        if pose_type == 9 {
            let idx = source.type9_index(slot);
            let limit = source.type9_limit();
            entry.type9_index = idx;
            entry.type9_limit = limit;
            entry.type9_valid = (limit > 1 && idx < limit) as u8;
        }

        if Self::type_has_source_pose(pose_type) {
            let source_object = source.field4(object);
            if let Some(source_pose) = source.source_pose(source_object) {
                if source_pose.is_finite() {
                    entry.source_object = source_object;
                    entry.source_pose = source_pose.0;
                }
            }
        }

        self.entries[index] = entry;
        true
    }

    /// Retail `0x100094D0`: lookup by `(object, type, slot)`.
    ///
    /// Gated by `byte_110990FD != 0` (mirrored in [`Self::tracking_ready`]) and
    /// `byte_1109913E == 0`.
    pub fn lookup(&self, object: u32, pose_type: u32, slot: u32) -> Option<&CentralPoseEntry> {
        self.lookup_with_tracking(object, pose_type, slot, self.tracking_ready)
    }

    /// Variant of `0x100094D0` with an explicit `byte_110990FD` input.
    pub fn lookup_with_tracking(
        &self,
        object: u32,
        pose_type: u32,
        slot: u32,
        tracking_ready: bool,
    ) -> Option<&CentralPoseEntry> {
        if !tracking_ready || self.overflow {
            return None;
        }
        let count = self.count.min(Self::ENTRY_COUNT as u32) as usize;
        self.entries.iter().take(count).find(|entry| {
            entry.object == object && entry.pose_type == pose_type && entry.slot == slot
        })
    }

    /// Retail `0x100095D0`: return `object+4` for types
    /// `{1,2,3,4,5,6,7,8,9,24}`, otherwise 0.
    pub fn lookup_field4(object: u32, pose_type: u32, object_field4: u32) -> u32 {
        if object != 0 && matches!(pose_type, 1..=9 | 24) {
            object_field4
        } else {
            0
        }
    }

    /// Retail `0x10009680`: return `object+8` for the secondary type set;
    /// types 8/9 skip the `*(u32*)(obj+228) != 0` requirement.
    pub fn lookup_field8(
        object: u32,
        pose_type: u32,
        object_field8: u32,
        field228_nonzero: bool,
    ) -> u32 {
        let allowed = matches!(
            pose_type,
            3..=9 | 11..=14 | 16..=18 | 23 | 24
        );
        if object != 0 && allowed && (matches!(pose_type, 8 | 9) || field228_nonzero) {
            object_field8
        } else {
            0
        }
    }

    /// Retail `0x100098D0`: convert the 12 consecutive floats at object
    /// offsets `+2364..+2408` (9 basis floats followed by 3 position floats)
    /// into a [`Pose12`] and validate it.
    ///
    /// All 12 values must be finite and each of the three 3D basis vectors
    /// must have squared length in `[0.25, 4.0]`.
    pub fn validate_pose48(fields_2364_to_2408: &[f32; 12]) -> Option<Pose12> {
        let mut pose = [0.0f32; 12];
        pose[0] = fields_2364_to_2408[9];
        pose[1] = fields_2364_to_2408[10];
        pose[2] = fields_2364_to_2408[11];
        pose[3..12].copy_from_slice(&fields_2364_to_2408[0..9]);
        if !pose.iter().all(|v| v.is_finite()) {
            return None;
        }
        for vector in [&pose[3..6], &pose[6..9], &pose[9..12]] {
            let x = vector[0] as f64;
            let y = vector[1] as f64;
            let z = vector[2] as f64;
            let len2 = x * x + y * y + z * z;
            if !(0.25..=4.0).contains(&len2) {
                return None;
            }
        }
        Some(Pose12(pose))
    }

    /// Retail `0x10009A20`: read/validate the pair of floats at object
    /// offsets `+2460` and `+2464`; both must be finite.
    pub fn validate_pair(a: f32, b: f32) -> Option<(f32, f32)> {
        if a.is_finite() && b.is_finite() {
            Some((a, b))
        } else {
            None
        }
    }
}

/// 64-byte camera sampling cache at `0x110CF718` (used by `0x1000F650` /
/// `0x1000EB60`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PauseCameraCache {
    /// `0x110CF718`: cached object pointer.
    pub object: u32,
    /// `0x110CF71C`: marker at the last full reset.
    pub reset_marker: u32,
    /// `0x110CF720`: marker at the last accepted sample.
    pub last_marker: u32,
    /// `0x110CF724`: reserved flags.
    pub flags: u32,
    /// `0x110CF728`: QPC at the last full reset (virtual-time base).
    pub base_qpc: i64,
    /// `0x110CF730`: virtual timestamp of the last accepted sample.
    pub virtual_ts: i64,
    /// `0x110CF738`: QPC of the last accepted sample.
    pub last_qpc: i64,
    /// `0x110CF740..0x110CF757`: 24-byte `0x1000B150` filter state.
    pub filter_state: [u8; 24],
}

impl PauseCameraCache {
    pub const SIZE: usize = 64;

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Inputs for [`PoseHistory::insert_pause_pose`] (`0x1000EB60`).
#[derive(Clone, Copy, Debug)]
pub struct PausePoseSample<'a> {
    /// Object pointer (`a1`).
    pub object: u32,
    /// `*(u32*)(obj + 0x120)` marker (`a2`).
    pub marker: u32,
    /// Pose sampled by `0x10008E80` (`a3`).
    pub pose: &'a Pose12,
    /// QPC timestamp (`a4`).
    pub qpc: i64,
    /// Result of `0x10009680(obj, 23)`, stored at `PoseHistory::field8`.
    pub source_ptr: u32,
    /// `*(f32*)(obj+80)` when finite and `|v| < 100000`; otherwise `None`.
    pub extra_scalar: Option<f32>,
    /// First three floats read by `0x10009820(*(u32*)(obj+4))` when finite.
    pub effective_pos: Option<[f32; 3]>,
}

/// 2112-byte pose history compatible with retail `dword_110CEAB0`, each
/// `unk_110CF780` module slot and the first 2112 bytes of each `unk_10090200`
/// instance snapshot.
#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
pub struct PoseHistory {
    /// `+0x000` object pointer.
    pub object: u32,
    /// `+0x004` `0x100095D0` value.
    pub field4: u32,
    /// `+0x008` `0x10009680` value.
    pub field8: u32,
    /// `+0x00C` attached source pointer.
    pub source_ptr: u32,
    /// `+0x010` ready (`byte_110CEAC0`).
    pub ready: u8,
    pub _pad_011: [u8; 3],
    /// `+0x014` effective source position.
    pub effective_pos: [f32; 3],
    /// `+0x020` effective position valid (`byte_110CEAD0`).
    pub effective_pos_valid: u8,
    pub _pad_021: [u8; 3],
    /// `+0x024` type-9 `0x660F88[slot]`.
    pub type9_a: u32,
    /// `+0x028` type-9 `0x65A9D0`.
    pub type9_b: u32,
    /// `+0x02C` type-9 index valid.
    pub type9_valid: u8,
    pub _pad_02d: [u8; 3],
    /// `+0x030` `0x661968[slot]`.
    pub aux_value: u32,
    /// `+0x034` aux valid.
    pub aux_valid: u8,
    pub _pad_035: [u8; 3],
    /// `+0x038` module/context handle.
    pub context: u32,
    /// `+0x03C` pose buffer X.
    pub pose_x: [f32; 12],
    /// `+0x06C` pose buffer Y.
    pub pose_y: [f32; 12],
    /// `+0x09C` pose buffer Z.
    pub pose_z: [f32; 12],
    /// `+0x0CC` history initialized (`byte_110CEB7C`).
    pub initialized: u8,
    /// `+0x0CD` reserved.
    pub byte_cd: u8,
    /// `+0x0CE` applied flag (`byte_110CEB7E`).
    pub applied: u8,
    pub _pad_0cf: u8,
    /// `+0x0D0` pose buffer W.
    pub pose_w: [f32; 12],
    /// `+0x100` `byte_110CEBB0`.
    pub byte_100: u8,
    pub _pad_101: [u8; 3],
    /// `+0x104..+0x127` reserved space (36 bytes).
    pub reserved_104: [u8; 36],
    /// `+0x128` most recent raw pose (`xmmword_110CEBD8`).
    pub pose_current: [f32; 12],
    /// `+0x158` primary 8-slot pose ring A (`xmmword_110CEC08`).
    pub poses_a: [[f32; 12]; 8],
    /// `+0x2D8` extra 8-slot pose ring B (`xmmword_110CED88`).
    pub poses_b: [[f32; 12]; 8],
    /// `+0x458` B-valid flags (`qword_110CEF08`).
    pub b_valid: [u8; 8],
    /// `+0x460` scalar-1 values (`dword_110CEF10`).
    pub scalar1: [u32; 8],
    /// `+0x480` scalar-1 valid flags (`qword_110CEF30`).
    pub scalar1_valid: [u8; 8],
    /// `+0x488` scalar-2 values (`dword_110CEF38`).
    pub scalar2: [u32; 8],
    /// `+0x4A8` scalar-2 valid flags (`qword_110CEF58`).
    pub scalar2_valid: [u8; 8],
    /// `+0x4B0` extra 8-slot full pose ring C (`unk_110CEF60`).
    pub poses_c: [[f32; 12]; 8],
    /// `+0x630` C-valid flags (`dword_110CF0E0` bytes).
    pub c_valid: [u8; 8],
    /// `+0x638` 8-slot main timestamps T[8].
    pub timestamps: [u64; 8],
    /// `+0x678` auxiliary D values (`dword_110CF128`).
    pub aux_d: [u32; 8],
    /// `+0x698` auxiliary E values (`dword_110CF148`).
    pub aux_e: [u32; 8],
    /// `+0x6B8` number of main pose entries (`dword_110CF168`, 0..=8).
    pub pose_count: u32,
    /// `+0x6BC` V1 8-slot 3D vector ring.
    pub v1: [[f32; 3]; 8],
    /// `+0x71C` padding.
    pub v1_pad: u32,
    /// `+0x720` V1 timestamps T1[8].
    pub t1: [u64; 8],
    /// `+0x760` V1 count (`dword_110CF210`).
    pub v1_count: u32,
    /// `+0x764` V2 8-slot 3D vector ring.
    pub v2: [[f32; 3]; 8],
    /// `+0x7C4` padding.
    pub v2_pad: u32,
    /// `+0x7C8` V2 timestamps T2[8].
    pub t2: [u64; 8],
    /// `+0x808` V2 count (`dword_110CF2B8`).
    pub v2_count: u32,
    /// `+0x80C` interpolated output pose (`byte_110CF2BC`).
    pub out_pose: [f32; 12],
    /// `+0x83C` output flags (`word_110CF2EC`; low byte = pose ready).
    pub out_flags: u16,
    /// `+0x83E` padding.
    pub out_pad: u16,
}

impl Default for PoseHistory {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of a `0x10010150` interval lookup.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    /// Lower index (`output +0`).
    pub lo: u32,
    /// Upper index (`output +4`).
    pub hi: u32,
    /// Interpolation alpha (`output +8`, double).
    pub alpha: f64,
    /// `output +16` byte set for `timestamp <= T[0]`.
    pub at_start: bool,
    /// `output +17` byte set for `timestamp >= T[last]`.
    pub at_end: bool,
}

/// Result of `0x10010330`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueryPoseWindow {
    /// Interpolated pose, with the position replaced by the V2 interpolation
    /// when the V2 ring was applicable.
    pub pose: Pose12,
    /// Interval returned by the main-ring lookup at `target_timestamp - window`.
    pub interval: Interval,
    /// Interval from the V2 lookup, when applied.
    pub v2_interval: Option<Interval>,
}

impl PoseHistory {
    pub const SIZE: usize = ph::SIZE;
    pub const SLOT_COUNT: usize = 8;

    /// Zeroed 2112-byte history.
    pub fn new() -> Self {
        Self {
            object: 0,
            field4: 0,
            field8: 0,
            source_ptr: 0,
            ready: 0,
            _pad_011: [0; 3],
            effective_pos: [0.0; 3],
            effective_pos_valid: 0,
            _pad_021: [0; 3],
            type9_a: 0,
            type9_b: 0,
            type9_valid: 0,
            _pad_02d: [0; 3],
            aux_value: 0,
            aux_valid: 0,
            _pad_035: [0; 3],
            context: 0,
            pose_x: [0.0; 12],
            pose_y: [0.0; 12],
            pose_z: [0.0; 12],
            initialized: 0,
            byte_cd: 0,
            applied: 0,
            _pad_0cf: 0,
            pose_w: [0.0; 12],
            byte_100: 0,
            _pad_101: [0; 3],
            reserved_104: [0; 36],
            pose_current: [0.0; 12],
            poses_a: [[0.0; 12]; 8],
            poses_b: [[0.0; 12]; 8],
            b_valid: [0; 8],
            scalar1: [0; 8],
            scalar1_valid: [0; 8],
            scalar2: [0; 8],
            scalar2_valid: [0; 8],
            poses_c: [[0.0; 12]; 8],
            c_valid: [0; 8],
            timestamps: [0; 8],
            aux_d: [0; 8],
            aux_e: [0; 8],
            pose_count: 0,
            v1: [[0.0; 3]; 8],
            v1_pad: 0,
            t1: [0; 8],
            v1_count: 0,
            v2: [[0.0; 3]; 8],
            v2_pad: 0,
            t2: [0; 8],
            v2_count: 0,
            out_pose: [0.0; 12],
            out_flags: 0,
            out_pad: 0,
        }
    }

    /// Retail `0x10009BD0` reset of the PoseHistory (the retail call clears all
    /// 2112 bytes via `sub_100470C0(&dword_110CEAB0, 0, 2112)`).
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Retail `0x1000CAF0`: clear the main/V1/V2 entry counts, timestamps and
    /// the three per-slot valid-byte arrays while preserving object/source
    /// identity and ring storage.
    pub fn clear_entries(&mut self) {
        self.pose_count = 0;
        self.v2_count = 0;
        self.v1_count = 0;
        self.timestamps = [0; 8];
        self.b_valid = [0; 8];
        self.scalar1_valid = [0; 8];
        self.scalar2_valid = [0; 8];
    }

    /// Retail `0x1000EB60`: insert a completed pause-camera/type-23 sample.
    ///
    /// Reproduces:
    /// * gate `object != 0 && pose finite && qpc > 0 && frequency >= 128`;
    /// * cache match and duplicate-marker rejection;
    /// * incremental path when `same object`, `marker delta <= 16` and
    ///   `0 < qpc delta <= frequency/4`;
    /// * full reset with an initial sample at `qpc - frequency/64` (only if
    ///   positive) followed by the current sample;
    /// * `virtual_ts = base_qpc + (marker - reset_marker) * frequency / 128`;
    /// * ordered 8-slot insertion: equal timestamp overwrites the last entry
    ///   in place, newer timestamp appends (shifting all rings left when full),
    ///   older timestamp clears entries first.
    ///
    /// Returns `false` without mutating state on gate failure or duplicate
    /// marker.  On `true`, `cache.virtual_ts` holds the computed timestamp.
    ///
    /// External state toggled around retail `0x1000EB60` (`0x1000B910`,
    /// `dword_110B2A18`, `byte_110B385E`, `byte_10094488`, `dword_100944F0`)
    /// belongs to the runtime glue and is intentionally not stored here.
    pub fn insert_pause_pose(
        &mut self,
        cache: &mut PauseCameraCache,
        sample: PausePoseSample<'_>,
        frequency: i64,
    ) -> bool {
        if sample.object == 0 || !sample.pose.is_finite() || sample.qpc <= 0 || frequency < 128 {
            return false;
        }

        let same = cache.object == sample.object && cache.virtual_ts > 0;
        if same && sample.marker == cache.last_marker {
            return false;
        }

        let marker_delta = sample.marker.wrapping_sub(cache.last_marker);
        let qpc_delta = sample.qpc.wrapping_sub(cache.last_qpc);
        let incremental = same && marker_delta <= 16 && qpc_delta > 0 && qpc_delta <= frequency / 4;

        let mut reset_history = false;
        if incremental {
            let delta_reset = sample.marker.wrapping_sub(cache.reset_marker) as i64;
            let delta_qpc = delta_reset.wrapping_mul(frequency) / 128;
            cache.virtual_ts = cache.base_qpc.wrapping_add(delta_qpc);
        } else {
            reset_history = true;
            self.reset();
            self.object = sample.object;
            self.initialized = 1;
            cache.reset();
            cache.object = sample.object;
            cache.reset_marker = sample.marker;
            cache.base_qpc = sample.qpc;
            cache.last_marker = sample.marker;
            cache.last_qpc = sample.qpc;
            cache.virtual_ts = sample.qpc;

            let initial_ts = sample.qpc.wrapping_sub(frequency / 64);
            if initial_ts > 0 {
                self.poses_a[0] = sample.pose.0;
                self.b_valid[0] = 0;
                self.scalar1_valid[0] = 0;
                self.scalar2_valid[0] = 0;
                self.c_valid[0] = 0;
                self.timestamps[0] = initial_ts as u64;
                self.aux_d[0] = 0;
                self.aux_e[0] = 0;
                self.pose_count = 1;
            }
        }

        cache.last_marker = sample.marker;
        cache.last_qpc = sample.qpc;

        self.field8 = sample.source_ptr;
        self.effective_pos_valid = 0;
        if let Some(pos) = sample.effective_pos {
            if pos.iter().all(|v| v.is_finite()) {
                self.effective_pos = pos;
                self.effective_pos_valid = 1;
            }
        }

        let extra = sample
            .extra_scalar
            .filter(|v| v.is_finite() && v.abs() < constants::LENS_MAX);

        if reset_history {
            if let Some(value) = extra {
                self.scalar2[0] = value.to_bits();
                self.scalar2_valid[0] = 1;
            }
        }

        let virtual_ts = cache.virtual_ts;
        if virtual_ts > 0 {
            let mut count = self.pose_count;
            if count > 8 {
                self.clear_entries();
                count = 0;
            }
            if count != 0 {
                let last_ts = self.timestamps[(count - 1) as usize] as i64;
                if virtual_ts < last_ts {
                    self.clear_entries();
                    self.append_pause_entry(0, sample.pose.0, virtual_ts, extra);
                } else if virtual_ts == last_ts {
                    let index = (count - 1) as usize;
                    self.poses_a[index] = sample.pose.0;
                    self.b_valid[index] = 0;
                    self.scalar1_valid[index] = 0;
                    self.scalar2_valid[index] = extra.is_some() as u8;
                    if let Some(value) = extra {
                        self.scalar2[index] = value.to_bits();
                    }
                    self.aux_d[index] = 0;
                    self.aux_e[index] = 0;
                    self.c_valid[index] = 0;
                } else {
                    if count == 8 {
                        self.shift_pose_ring_left();
                        count = 7;
                    }
                    self.append_pause_entry(count as usize, sample.pose.0, virtual_ts, extra);
                }
            } else {
                self.append_pause_entry(0, sample.pose.0, virtual_ts, extra);
            }
        }

        self.ready = 1;
        self.pose_current = sample.pose.0;
        true
    }

    fn append_pause_entry(
        &mut self,
        index: usize,
        pose: [f32; 12],
        virtual_ts: i64,
        extra: Option<f32>,
    ) {
        self.poses_a[index] = pose;
        self.b_valid[index] = 0;
        self.scalar1_valid[index] = 0;
        self.scalar2_valid[index] = extra.is_some() as u8;
        if let Some(value) = extra {
            self.scalar2[index] = value.to_bits();
        }
        self.timestamps[index] = virtual_ts as u64;
        self.aux_d[index] = 0;
        self.aux_e[index] = 0;
        self.c_valid[index] = 0;
        self.pose_count = (index + 1) as u32;
    }

    /// Left-shift all 8-slot rings by one entry (retail `sub_10046B30` calls
    /// inside `0x1000EB60` when the history is full).  The caller then writes
    /// the new entry at index 7 and sets `pose_count` to 8.
    fn shift_pose_ring_left(&mut self) {
        for i in 0..7 {
            self.poses_a[i] = self.poses_a[i + 1];
            self.poses_b[i] = self.poses_b[i + 1];
            self.b_valid[i] = self.b_valid[i + 1];
            self.scalar1[i] = self.scalar1[i + 1];
            self.scalar1_valid[i] = self.scalar1_valid[i + 1];
            self.scalar2[i] = self.scalar2[i + 1];
            self.scalar2_valid[i] = self.scalar2_valid[i + 1];
            self.timestamps[i] = self.timestamps[i + 1];
            self.aux_d[i] = self.aux_d[i + 1];
            self.aux_e[i] = self.aux_e[i + 1];
            self.poses_c[i] = self.poses_c[i + 1];
            self.c_valid[i] = self.c_valid[i + 1];
        }
    }

    /// Retail `0x10012350`: append a context-to-raw position delta to the V1
    /// ring when the context writeback changed the position of the latest
    /// pose.
    ///
    /// Requires `initialized`, `ready`, matching `object`, a valid main ring,
    /// bit-identical first three floats between `raw_pose` and `A[last]`, a
    /// positive last timestamp, and strictly increasing V1 timestamps.
    pub fn append_v1(&mut self, object: u32, raw_pose: &Pose12, context_pose: &Pose12) -> bool {
        if self.initialized == 0 || self.ready == 0 || self.object != object {
            return false;
        }
        let count = self.pose_count;
        if count == 0 || count > 8 {
            return false;
        }
        let last = &self.poses_a[(count - 1) as usize];
        for (i, raw) in raw_pose.0.iter().take(3).enumerate() {
            if raw.to_bits() != last[i].to_bits() {
                return false;
            }
        }
        let timestamp = self.timestamps[(count - 1) as usize] as i64;
        if timestamp <= 0 {
            return false;
        }
        let v1_count = self.v1_count;
        if v1_count > 8 {
            return false;
        }
        if v1_count != 0 && timestamp <= self.t1[(v1_count - 1) as usize] as i64 {
            return false;
        }

        let mut delta = [0.0f32; 3];
        for (i, slot) in delta.iter_mut().enumerate() {
            let value = context_pose.0[i] - raw_pose.0[i];
            if !value.is_finite() {
                return false;
            }
            *slot = value;
        }

        let mut index = v1_count as usize;
        if v1_count == 8 {
            for i in 0..7 {
                self.v1[i] = self.v1[i + 1];
                self.t1[i] = self.t1[i + 1];
            }
            index = 7;
        }
        self.v1[index] = delta;
        self.t1[index] = timestamp as u64;
        self.v1_count = (index + 1) as u32;
        true
    }

    /// Retail `0x1000AA60`: append a 3D position to the V2 ring.
    ///
    /// Newer timestamps append (shifting when full), equal timestamps overwrite
    /// the last V2 entry, and older timestamps reset the ring to index 0.
    pub fn append_v2(&mut self, position: [f32; 3], timestamp: i64) -> bool {
        if timestamp <= 0 || !position.iter().all(|v| v.is_finite()) {
            return false;
        }
        let mut count = self.v2_count;
        if count > 8 {
            count = 0;
        }
        if count == 0 {
            self.v2[0] = position;
            self.t2[0] = timestamp as u64;
            self.v2_count = 1;
            return true;
        }
        let last_index = (count - 1) as usize;
        let last_ts = self.t2[last_index] as i64;
        if timestamp == last_ts {
            self.v2[last_index] = position;
            return true;
        }
        let index = if timestamp > last_ts {
            if count == 8 {
                for i in 0..7 {
                    self.v2[i] = self.v2[i + 1];
                    self.t2[i] = self.t2[i + 1];
                }
                self.v2[7] = position;
                self.t2[7] = timestamp as u64;
                self.v2_count = 8;
                return true;
            }
            count as usize
        } else {
            0
        };
        self.v2[index] = position;
        self.t2[index] = timestamp as u64;
        self.v2_count = (index + 1) as u32;
        true
    }

    /// Retail `0x1000A280`: shift T[0..count] and T1[0..v1_count] so the last
    /// main timestamp becomes `new_last_anchor`.
    ///
    /// Returns the applied delta (`new_last_anchor - old_last`) when a shift
    /// happened; `None` when the anchor/pose count/last timestamp is invalid.
    pub fn shift_timestamps(&mut self, new_last_anchor: i64) -> Option<i64> {
        if new_last_anchor <= 0 {
            return None;
        }
        let count = self.pose_count.min(8);
        if count == 0 {
            return None;
        }
        let last = self.timestamps[(count - 1) as usize] as i64;
        if last <= 0 {
            return None;
        }
        let delta = new_last_anchor.wrapping_sub(last);
        for timestamp in self.timestamps.iter_mut().take(count as usize) {
            *timestamp = (*timestamp as i64).wrapping_add(delta) as u64;
        }
        let v1_count = self.v1_count.min(8);
        for timestamp in self.t1.iter_mut().take(v1_count as usize) {
            *timestamp = (*timestamp as i64).wrapping_add(delta) as u64;
        }
        Some(delta)
    }

    /// Retail `0x10010150`: bracket `timestamp` in the first `count`
    /// timestamps and compute the clamped interpolation alpha.
    ///
    /// Returns `None` unless `1 <= count <= 8`, the slice holds `count`
    /// entries, `T[0] > 0`, and no adjacent timestamps are non-increasing in
    /// the scanned interval.
    pub fn locate_interval(timestamps: &[u64], count: usize, timestamp: i64) -> Option<Interval> {
        if count == 0 || count > 8 || timestamps.len() < count {
            return None;
        }
        let first = timestamps[0] as i64;
        if first <= 0 {
            return None;
        }
        let last = timestamps[count - 1] as i64;
        if timestamp <= first {
            return Some(Interval {
                lo: 0,
                hi: 0,
                alpha: 0.0,
                at_start: true,
                at_end: false,
            });
        }
        if timestamp >= last {
            return Some(Interval {
                lo: (count - 1) as u32,
                hi: (count - 1) as u32,
                alpha: 1.0,
                at_start: false,
                at_end: true,
            });
        }
        for i in 0..count - 1 {
            let lo = timestamps[i] as i64;
            let hi = timestamps[i + 1] as i64;
            if hi <= lo {
                return None;
            }
            if timestamp <= hi {
                let alpha =
                    ((timestamp as f64 - lo as f64) / (hi as f64 - lo as f64)).clamp(0.0, 1.0);
                return Some(Interval {
                    lo: i as u32,
                    hi: (i + 1) as u32,
                    alpha,
                    at_start: false,
                    at_end: false,
                });
            }
        }
        None
    }

    /// Retail `0x10010330`: sample the main 8-slot pose ring at
    /// `target_timestamp - window`, interpolate with `0x1000FD60`, and, when
    /// the V2 ring has at least two entries, replace the output position with
    /// the V2 position interpolated at the same query time.
    pub fn query_pose_window(&self, target_timestamp: i64, window: i64) -> Option<QueryPoseWindow> {
        if window <= 0 {
            return None;
        }
        let query_time = target_timestamp.wrapping_sub(window);
        let interval = Self::locate_interval(
            &self.timestamps,
            self.pose_count.min(8) as usize,
            query_time,
        )?;
        let mut pose = if interval.lo == interval.hi {
            Pose12(self.poses_a[interval.lo as usize])
        } else {
            let newer = Pose12(self.poses_a[interval.hi as usize]);
            let older = Pose12(self.poses_a[interval.lo as usize]);
            Pose12::interpolate(&newer, &older, interval.alpha)
        };

        let mut v2_interval = None;
        let v2_count = self.v2_count as usize;
        if self.v2_count >= 2 && v2_count <= 8 {
            if let Some(iv) = Self::locate_interval(&self.t2, v2_count, query_time) {
                let lo = self.v2[iv.lo as usize];
                let hi = self.v2[iv.hi as usize];
                for i in 0..3 {
                    pose.0[i] = ((hi[i] as f64 - lo[i] as f64) * iv.alpha + lo[i] as f64) as f32;
                }
                v2_interval = Some(iv);
            }
        }

        Some(QueryPoseWindow {
            pose,
            interval,
            v2_interval,
        })
    }
}

// ---------------------------------------------------------------------------
// Central pose lookup logic for objects (no game memory).
// ---------------------------------------------------------------------------

/// `0x10012D10` lens/projection ratio helper.
///
/// * `sample_lo`/`sample_hi` correspond to an interval found in an instance
///   history's scalar-1 ring (`instance+4*idx+1120`) with the endpoint
///   validity flags at `+1152`; `None` means an endpoint is invalid.
/// * Zero lens values are replaced by `1.0`.
/// * A non-zero value must be finite, `> 0.0001` and `< 100000`.
/// * Computes `ratio = lerp(lo, hi, alpha) / current_lens` and returns
///   `[a5 * ratio, a6 * ratio]` after the finite and magnitude checks
///   (`|v| >= 0.000099999997`, `|v| < 100000`).
///
/// In `0x10014210` `a5 = 1.0`, `a6 = -1.0`, and output element 0 scales the
/// projection H/V pair.
pub fn lens_ratio_12d10(
    sample_lo: Option<f32>,
    sample_hi: Option<f32>,
    alpha: f64,
    current_lens: f32,
    a5: f32,
    a6: f32,
) -> Option<[f32; 2]> {
    let valid_lens = |v: f32| {
        v.is_finite()
            && (0.0..constants::LENS_MAX).contains(&v)
            && (v == 0.0 || v > constants::LENS_ZERO_EPS)
    };
    let lo = sample_lo?;
    let hi = sample_hi?;
    if !valid_lens(lo) || !valid_lens(hi) || !valid_lens(current_lens) {
        return None;
    }
    if !a5.is_finite() || !a6.is_finite() {
        return None;
    }
    let lo_eff = if lo == 0.0 { 1.0 } else { lo as f64 };
    let hi_eff = if hi == 0.0 { 1.0 } else { hi as f64 };
    let current_eff = if current_lens == 0.0 {
        1.0
    } else {
        current_lens as f64
    };
    let interpolated = (hi_eff - lo_eff) * alpha + lo_eff;
    let ratio = interpolated / current_eff;
    let out0 = a5 as f64 * ratio;
    let out1 = a6 as f64 * ratio;
    if !out0.is_finite()
        || !out1.is_finite()
        || out0.abs() < constants::LENS_EPS_F64
        || out1.abs() < constants::LENS_EPS_F64
        || out0.abs() >= constants::LENS_MAX as f64
        || out1.abs() >= constants::LENS_MAX as f64
    {
        return None;
    }
    Some([out0 as f32, out1 as f32])
}

/// Retail `0x10012030`: validate the 12 pose floats, optionally mirror for
/// slot 1, and expand to 96 bytes (24 floats = six 4-float rows).
///
/// The slot-1 mirror negates indices `{3,4,5,9,10,11}` (constant at
/// `0x1007D990` plus `10`/`11`).  Row 3 contains the negated dot products of
/// the position with the three basis vectors followed by `q3`; rows 4 and 5
/// contain the fixed basis/position permutations from the retail code.
///
/// Returns `None` for `slot > 1`, any non-finite input, or a non-finite
/// computed row-3 value (retail `sub_10049CB0` checks).
pub fn context_writeback_12030(pose: &Pose12, slot: u32) -> Option<[f32; 24]> {
    if slot > 1 {
        return None;
    }
    if !pose.is_finite() {
        return None;
    }
    let mut q = pose.0;
    if slot == 1 {
        for index in [3usize, 4, 5, 9, 10, 11] {
            q[index] = -q[index];
        }
    }
    let dot0 = ((q[3] as f64 * -(q[0] as f64)) - (q[4] as f64 * q[1] as f64))
        - (q[5] as f64 * q[2] as f64);
    let dot1 = ((q[6] as f64 * -(q[0] as f64)) - (q[7] as f64 * q[1] as f64))
        - (q[8] as f64 * q[2] as f64);
    let dot2 = ((q[9] as f64 * -(q[0] as f64)) - (q[10] as f64 * q[1] as f64))
        - (q[11] as f64 * q[2] as f64);
    let row3 = [dot0 as f32, dot1 as f32, dot2 as f32, q[3]];
    if !row3.iter().all(|v| v.is_finite()) {
        return None;
    }

    let mut out = [0.0f32; 24];
    out[0..12].copy_from_slice(&q);
    out[12..16].copy_from_slice(&row3);
    out[16] = q[6];
    out[17] = q[9];
    out[18] = q[4];
    out[19] = q[7];
    out[20] = q[10];
    out[21] = q[5];
    out[22] = q[8];
    out[23] = q[11];
    Some(out)
}

/// Input mirror of the state decisions made by the post-context writeback
/// (`0x10014210`).  No pointers or memory writes are involved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostContextInput {
    /// `byte_110A5178` (CentralRenderPoseSampling).
    pub central_sampling: bool,
    /// `byte_110990FD` (camera-update tracking installed).
    pub tracking_ready: bool,
    /// `a1 != nullptr`.
    pub context_present: bool,
    /// `LOBYTE(word_110CF2EC)` ready flag.
    pub ready_flag: bool,
    /// `*(u32*)context` mode/slot index.
    pub context_mode: u32,
    /// Result of the `0x10013560(context)` early path (only consulted when
    /// `central_sampling` is set).
    pub early_refresh_handled: bool,
    /// Result of `0x1000B7B0(context)` (only consulted when `central_sampling`
    /// is set and the early path did not handle the context).
    pub current_is_type19: bool,
    /// `byte_10094488` cache valid.
    pub cache_valid: bool,
    /// `byte_100944AC` cached interpolation/new-sample flag.
    pub cache_interpolated: bool,
    /// `qword_10094498` cache timestamp.
    pub cache_timestamp: i64,
    /// `qword_110B3878` canonical visual timestamp.
    pub canonical_timestamp: i64,
    /// Current camera object for the `0x10008E80`/`0x10012350` call exists.
    pub camera_object_present: bool,
    /// Selected instance from `0x10011FC0` exists.
    pub instance_present: bool,
    /// Selected instance's main history count (`instance+1720`).
    pub instance_count: u32,
    /// Last instance slot's scalar-1 valid byte (`instance+1151+count`).
    pub instance_last_slot_valid: bool,
    /// `*(f32*)(camera_object+84)`.
    pub camera_lens: f32,
}

/// Decision produced by [`post_context`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostContextDecision {
    /// Continue into the pose validation/writeback path.
    pub process: bool,
    /// Clear the low byte of `word_110CF2EC` (`ready_flag`).
    pub clear_ready: bool,
    /// `0x10013560` reported that the early path already applied a pose.
    pub already_applied: bool,
    /// Current object is type 19; retail calls `0x1000C5D0` and returns 0.
    pub type19_reset: bool,
    /// The direct camera-replacement path conditions hold:
    /// `A5178 && 990FD && cache_valid && cache_interpolated &&
    /// cache_timestamp == canonical_timestamp && context_mode <= 1`.
    pub direct_pose_path: bool,
    /// The `0x10012D10` projection-scale branch is eligible: direct path,
    /// `context_mode == 0`, camera object and instance present, instance count
    /// in `1..=8`, last instance scalar flag valid, and non-negative finite
    /// camera lens.
    pub projection_scale_eligible: bool,
    /// `0x10012350` should be called for context slot 0 (record the
    /// context-position/raw-pose delta) when the camera object exists.
    pub record_context_slot0: bool,
}

/// Retail `0x10014210` condition state machine (without pointer writes).
///
/// Mirrors the exact early-return ordering:
/// 1. with `A5178`, a successful `0x10013560` clears the ready byte and
///    returns 1;
/// 2. with `A5178`, current type 19 clears the ready byte, resets via
///    `0x1000C5D0` and returns 0;
/// 3. a zero ready byte returns 0 without clearing;
/// 4. otherwise the ready byte is cleared and a null context returns 0;
/// 5. the direct pose path requires the cache/timestamp/tracking conditions
///    above and `context_mode <= 1`.
pub fn post_context(input: &PostContextInput) -> PostContextDecision {
    let mut decision = PostContextDecision {
        process: false,
        clear_ready: false,
        already_applied: false,
        type19_reset: false,
        direct_pose_path: false,
        projection_scale_eligible: false,
        record_context_slot0: false,
    };

    if input.central_sampling {
        if input.early_refresh_handled {
            decision.clear_ready = true;
            decision.already_applied = true;
            return decision;
        }
        if input.current_is_type19 {
            decision.clear_ready = true;
            decision.type19_reset = true;
            return decision;
        }
    }

    if !input.ready_flag {
        return decision;
    }
    decision.clear_ready = true;
    if !input.context_present {
        return decision;
    }
    decision.process = true;

    decision.direct_pose_path = input.central_sampling
        && input.tracking_ready
        && input.cache_valid
        && input.cache_interpolated
        && input.cache_timestamp == input.canonical_timestamp
        && input.context_mode <= 1;

    decision.record_context_slot0 =
        decision.direct_pose_path && input.context_mode == 0 && input.camera_object_present;

    decision.projection_scale_eligible = decision.record_context_slot0
        && input.instance_present
        && (1..=8).contains(&input.instance_count)
        && input.instance_last_slot_valid
        && input.camera_lens.is_finite()
        && input.camera_lens >= 0.0;

    decision
}

// ---------------------------------------------------------------------------
// Timeline and alpha/tick/clock formulas.
// ---------------------------------------------------------------------------

/// Timeline fields consumed by the retail pure timing formulas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timeline {
    pub frequency: i64,
    /// `byte_110B3887` (CoherentRenderInterpolation).
    pub coherent_render_interpolation: bool,
    /// `byte_110990E6` (SimulationTiming).
    pub simulation_timing: bool,
    /// `byte_110A5147` (VehicleRenderLocalInterpolation).
    pub vehicle_render_local_interpolation: bool,
    /// `dword_110CF708` transition stage (0..3).
    pub transition_stage: u32,
    /// `qword_11099100`.
    pub render_t1: i64,
    /// `qword_110B38D8`.
    pub render_t0: i64,
    /// `qword_110CF778`.
    pub sim_time: i64,
    /// `qword_110990E8`.
    pub sim_prev: i64,
    /// `qword_110CF710`.
    pub sim_window: i64,
    /// `qword_11098458`.
    pub fallback_interval: i64,
    /// `qword_11098308`.
    pub window: i64,
    /// `qword_11098300`.
    pub anchor_time: i64,
    /// `qword_110B38D0`.
    pub anchor_prev: i64,
}

fn clamp_alpha_f810(value: f64) -> f64 {
    if value >= 0.0 {
        value.min(1.0)
    } else {
        0.0
    }
}

fn clamp_alpha_f9c0(value: f64) -> f64 {
    if value < 0.0 {
        0.0
    } else {
        value.min(1.0)
    }
}

impl Timeline {
    /// Retail `0x1000F810`: display/transition alpha with three modes.
    ///
    /// 1. `B3887` coherent mode: `alpha = ((t - B38D8) - window) / (99100 - B38D8)`
    ///    with `window = 98308` if positive else the span; returns 0 when
    ///    `dword_110CF708 < 3` or the times/span are invalid.
    /// 2. `E6` simulation mode: `alpha = ((t - 990E8) - window) / (CF778 - 990E8)`
    ///    with `window = CF710` if positive else the span; returns 0 for
    ///    invalid times/span.
    /// 3. Fallback: `(t - 99100) / 98458` when `98458 > 0`; otherwise returns
    ///    `1.0` (retail initial value).
    pub fn alpha_f810(&self, timestamp: i64) -> f64 {
        if self.coherent_render_interpolation {
            if self.transition_stage < 3 || self.render_t1 <= 0 || self.render_t0 <= 0 {
                return 0.0;
            }
            let span = self.render_t1.wrapping_sub(self.render_t0);
            if span <= 0 {
                return 0.0;
            }
            let window = if self.window > 0 { self.window } else { span };
            let value = (timestamp.wrapping_sub(self.render_t0).wrapping_sub(window) as f64)
                / (span as f64);
            return clamp_alpha_f810(value);
        }
        if self.simulation_timing {
            if self.sim_time <= 0 || self.sim_prev <= 0 {
                return 0.0;
            }
            let span = self.sim_time.wrapping_sub(self.sim_prev);
            if span <= 0 {
                return 0.0;
            }
            let window = if self.sim_window > 0 {
                self.sim_window
            } else {
                span
            };
            let value =
                (timestamp.wrapping_sub(self.sim_prev).wrapping_sub(window) as f64) / (span as f64);
            return clamp_alpha_f810(value);
        }
        if self.fallback_interval > 0 {
            let value =
                (timestamp.wrapping_sub(self.render_t1) as f64) / (self.fallback_interval as f64);
            clamp_alpha_f810(value)
        } else {
            1.0
        }
    }

    /// Retail `0x1000F9C0`: alpha anchored on `98300 - B38D0` with window
    /// `98308`, falling back to `alpha_f810` when `E6` is off or the anchor/
    /// window is non-positive.
    pub fn alpha_f9c0(&self, timestamp: i64) -> f64 {
        if !self.simulation_timing || self.anchor_time <= 0 || self.window <= 0 {
            return self.alpha_f810(timestamp);
        }
        if self.anchor_prev <= 0 {
            return 0.0;
        }
        let span = self.anchor_time.wrapping_sub(self.anchor_prev);
        if span <= 0 {
            return 0.0;
        }
        let value = (timestamp
            .wrapping_sub(self.anchor_prev)
            .wrapping_sub(self.window) as f64)
            / (span as f64);
        clamp_alpha_f9c0(value)
    }

    /// Retail `0x10010740` tick interval.
    ///
    /// * `byte_110A5147 == 0` -> `frequency / 64`.
    /// * `byte_110A5147 != 0` -> `sub_10001540` is checked; its first byte is 1
    ///   exactly when `MEMORY[0x8290A0] == 2`, yielding `frequency / 16`
    ///   otherwise `frequency / 32`.
    pub fn tick_interval(&self, gameplay_mode_2: bool) -> i64 {
        tick_interval(
            self.frequency,
            self.vehicle_render_local_interpolation,
            gameplay_mode_2,
        )
    }

    /// Convenience method mirroring `0x1000A320`/`0x1000ADB0` setting of
    /// `qword_11098308`: when `anchor_time > 0`, keep a delta in
    /// `[frequency/100, frequency/5]` (10 ms..200 ms) else use
    /// `frequency/32`, then advance `anchor_time = timestamp`.
    pub fn update_pose_window(&mut self, timestamp: i64) -> i64 {
        let previous_anchor = self.anchor_time;
        let interval = if previous_anchor > 0 {
            let mut delta = timestamp.wrapping_sub(previous_anchor);
            let low = self.frequency / 100;
            let high = self.frequency / 5;
            if delta < low || delta > high {
                delta = self.frequency / 32;
            }
            delta
        } else {
            self.frequency / 32
        };
        self.window = interval;
        self.anchor_prev = previous_anchor;
        self.anchor_time = timestamp;
        interval
    }
}

/// Free-function form of retail `0x10010740`.
pub fn tick_interval(
    frequency: i64,
    vehicle_render_local_interpolation: bool,
    gameplay_mode_2: bool,
) -> i64 {
    if !vehicle_render_local_interpolation {
        return frequency / 64;
    }
    if gameplay_mode_2 {
        frequency / 16
    } else {
        frequency / 32
    }
}

/// Result of [`clock_boundary_gap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockBoundaryGap {
    /// `[PERF][NFS4_CLOCK_BOUNDARY]` gap in milliseconds.
    pub gap_ms: i64,
    /// `gap > frequency/4` (250 ms): timeline anchors are reset and
    /// `byte_110A517C` is set.
    pub reset_timeline: bool,
    /// New `qword_110CF710` interval from `0x1000ADB0`.
    pub interval: i64,
}

/// `0x1000ADB0` interval formula: use `new - prev` when it is in
/// `[frequency/200, frequency/10]` (5 ms..100 ms), otherwise `frequency/64`.
pub fn boundary_interval(previous_sim_time: i64, new_sim_time: i64, frequency: i64) -> i64 {
    if frequency <= 0 {
        return 0;
    }
    if previous_sim_time > 0 {
        let elapsed = new_sim_time.wrapping_sub(previous_sim_time);
        if elapsed >= frequency / 200 && elapsed <= frequency / 10 {
            return elapsed;
        }
    }
    frequency / 64
}

/// Retail `0x1000ADB0` clock-boundary gap and simulation-interval formulas.
///
/// The first pair of arguments mirrors the previous boundary check at
/// `qword_110B3988`; `reset_timeline` is true when the gap exceeds
/// `frequency/4` (250 ms), in which case `gap_ms = gap * 1000 / frequency`.
/// The second pair mirrors `qword_110CF778 - qword_110990E8` and produces the
/// 5 ms..100 ms interval (or `frequency/64`), which becomes `qword_110CF710`.
///
/// Returns `None` when `frequency <= 0` or `now_qpc <= 0`.
pub fn clock_boundary_gap(
    previous_boundary_qpc: i64,
    now_qpc: i64,
    previous_sim_time: i64,
    new_sim_time: i64,
    frequency: i64,
) -> Option<ClockBoundaryGap> {
    if frequency <= 0 || now_qpc <= 0 {
        return None;
    }
    let mut reset_timeline = false;
    let mut gap_ms = 0i64;
    if previous_boundary_qpc > 0 && now_qpc >= previous_boundary_qpc {
        let gap = now_qpc.wrapping_sub(previous_boundary_qpc);
        if gap > frequency / 4 {
            reset_timeline = true;
            gap_ms = ((gap as i128 * 1000) / frequency as i128) as i64;
        }
    }
    Some(ClockBoundaryGap {
        gap_ms,
        reset_timeline,
        interval: boundary_interval(previous_sim_time, new_sim_time, frequency),
    })
}

/// State used by `0x1000A880` canonical visual timeline calculation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanonicalTickState {
    /// `byte_110984B7` (continuity flag).
    pub continuous: bool,
    /// `dword_110B3990` (last simulation tick).
    pub last_sim_tick: i64,
    /// `qword_110B38C0` (last QPC).
    pub last_qpc: i64,
    /// `dword_110B38B8` (simulation tick at the last epoch reset).
    pub tick_anchor: i64,
    /// `qword_110B38B0` (visual base time at the last epoch reset).
    pub base_time: i64,
}

/// Result of [`canonical_tick`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanonicalTickResult {
    /// Visual timestamp returned to `0x1000ADB0`.
    pub timestamp: i64,
    /// Output flag written by `0x1000A880` (`*a2`): the previous continuity
    /// flag when a reset occurred, otherwise false.
    pub reset_flag: bool,
    /// Updated `byte_110984B7`.
    pub continuous: bool,
    pub last_sim_tick: i64,
    pub last_qpc: i64,
    pub tick_anchor: i64,
    pub base_time: i64,
}

/// Retail `0x1000A880` canonical visual timeline.
///
/// When `enabled` (`byte_11098284`), `frequency > 0` and `now_qpc > 0`:
/// * if the timeline is continuous (`byte_110984B7 != 0`), the game state did
///   not change (`state_changed`, derived from the two `sub_10001540` bytes
///   compared by the retail code), `1 <= sim_tick - last_sim_tick <= 16`, and
///   `0 <= now_qpc - last_qpc <= frequency/4`, the returned timestamp is
///   `base_time + (sim_tick - tick_anchor) * frequency / 64` while
///   `last_sim_tick` and `last_qpc` advance;
/// * otherwise the epoch resets: `last_sim_tick`/`tick_anchor` become
///   `sim_tick`, `last_qpc`/`base_time` become `now_qpc`, `continuous = true`,
///   the timestamp is `now_qpc`, and `reset_flag` carries the previous
///   continuity value (so `0x1000ADB0` can queue a rebase).
pub fn canonical_tick(
    state: &mut CanonicalTickState,
    enabled: bool,
    state_changed: bool,
    sim_tick: i64,
    now_qpc: i64,
    frequency: i64,
) -> CanonicalTickResult {
    let previous_continuous = state.continuous;
    if enabled && frequency > 0 && now_qpc > 0 {
        if previous_continuous {
            let delta_sim = sim_tick.wrapping_sub(state.last_sim_tick);
            let delta_qpc = now_qpc.wrapping_sub(state.last_qpc);
            if !state_changed
                && delta_sim > 0
                && delta_sim <= 16
                && delta_qpc >= 0
                && delta_qpc <= frequency / 4
            {
                state.last_sim_tick = sim_tick;
                state.last_qpc = now_qpc;
                let delta_anchor = sim_tick.wrapping_sub(state.tick_anchor);
                let increment = delta_anchor.wrapping_mul(frequency) / 64;
                let timestamp = state.base_time.wrapping_add(increment);
                return CanonicalTickResult {
                    timestamp,
                    reset_flag: false,
                    continuous: state.continuous,
                    last_sim_tick: state.last_sim_tick,
                    last_qpc: state.last_qpc,
                    tick_anchor: state.tick_anchor,
                    base_time: state.base_time,
                };
            }
        }
        state.last_sim_tick = sim_tick;
        state.tick_anchor = sim_tick;
        state.last_qpc = now_qpc;
        state.base_time = now_qpc;
        state.continuous = true;
        return CanonicalTickResult {
            timestamp: now_qpc,
            reset_flag: previous_continuous,
            continuous: true,
            last_sim_tick: state.last_sim_tick,
            last_qpc: state.last_qpc,
            tick_anchor: state.tick_anchor,
            base_time: state.base_time,
        };
    }
    CanonicalTickResult {
        timestamp: now_qpc,
        reset_flag: false,
        continuous: state.continuous,
        last_sim_tick: state.last_sim_tick,
        last_qpc: state.last_qpc,
        tick_anchor: state.tick_anchor,
        base_time: state.base_time,
    }
}

/// State used by `0x1000A320` rebase completion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimTimestampState {
    /// `byte_110A517C` (rebase pending flag).
    pub rebase_pending: bool,
    /// `byte_110B3B69` (suppress resume extrapolation).
    pub no_resume_extrapolation: bool,
    /// `qword_110B3888` (visual extrapolation grace end timestamp).
    pub grace_until: i64,
}

/// Result of [`sim_timestamp`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimTimestampResult {
    /// The input timestamp, unchanged.
    pub timestamp: i64,
    /// `qword_110B3888` after the call.
    pub grace_until: i64,
    /// `byte_110A517C` was cleared by this call.
    pub pending_cleared: bool,
    /// `byte_110B3B69` was consumed and cleared by this call.
    pub no_resume_cleared: bool,
    /// The 500 ms visual-resume grace was armed (`timestamp + frequency/2`).
    pub visual_resume_grace: bool,
}

impl SimTimestampState {
    /// Retail `0x1000A320`: clear the pending rebase flag and set the 500 ms
    /// (`frequency/2`) visual-resume grace, unless the no-resume flag was set.
    ///
    /// The actual history timestamp shifts use `rebase_shift` and
    /// [`PoseHistory::shift_timestamps`] with `frequency/64` (main/V1) and
    /// `frequency/32` (V2).
    pub fn sim_timestamp(&mut self, timestamp: i64, frequency: i64) -> SimTimestampResult {
        if !self.rebase_pending || timestamp <= 0 || frequency <= 0 {
            return SimTimestampResult {
                timestamp,
                grace_until: self.grace_until,
                pending_cleared: false,
                no_resume_cleared: false,
                visual_resume_grace: false,
            };
        }
        self.rebase_pending = false;
        let mut no_resume_cleared = false;
        let mut visual_resume_grace = false;
        if self.no_resume_extrapolation {
            self.grace_until = 0;
            self.no_resume_extrapolation = false;
            no_resume_cleared = true;
        } else {
            self.grace_until = timestamp.wrapping_add(frequency / 2);
            visual_resume_grace = true;
        }
        SimTimestampResult {
            timestamp,
            grace_until: self.grace_until,
            pending_cleared: true,
            no_resume_cleared,
            visual_resume_grace,
        }
    }
}

/// Free-function form of [`SimTimestampState::sim_timestamp`]
/// (`0x1000A320` rebase/grace completion).
pub fn sim_timestamp(
    state: &mut SimTimestampState,
    timestamp: i64,
    frequency: i64,
) -> SimTimestampResult {
    state.sim_timestamp(timestamp, frequency)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    fn pose_with(pos: [f32; 3], basis: [f32; 9]) -> Pose12 {
        let mut out = [0.0f32; 12];
        out[0..3].copy_from_slice(&pos);
        out[3..12].copy_from_slice(&basis);
        Pose12(out)
    }

    fn identity_pose(pos: [f32; 3]) -> Pose12 {
        pose_with(pos, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    }

    fn get_f32(buf: &[u8], off: usize) -> f32 {
        f32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
    }

    // --- Layout ----------------------------------------------------------

    #[test]
    fn layout_sizes_and_offsets() {
        assert_eq!(size_of::<Pose12>(), 48);
        assert_eq!(size_of::<CentralPoseEntry>(), 152);
        assert_eq!(size_of::<CentralPoseEntry>() * 16, 2432);
        assert_eq!(size_of::<PoseHistory>(), 2112);
        assert_eq!(size_of::<PauseCameraCache>(), 64);

        assert_eq!(offset_of!(PoseHistory, object), ph::OBJECT);
        assert_eq!(offset_of!(PoseHistory, ready), ph::READY);
        assert_eq!(offset_of!(PoseHistory, pose_x), ph::POSE_X);
        assert_eq!(offset_of!(PoseHistory, initialized), ph::INITIALIZED);
        assert_eq!(offset_of!(PoseHistory, pose_current), ph::POSE_CURRENT);
        assert_eq!(offset_of!(PoseHistory, poses_a), ph::POSES_A);
        assert_eq!(offset_of!(PoseHistory, poses_b), ph::POSES_B);
        assert_eq!(offset_of!(PoseHistory, b_valid), ph::B_VALID);
        assert_eq!(offset_of!(PoseHistory, poses_c), ph::POSES_C);
        assert_eq!(offset_of!(PoseHistory, c_valid), ph::C_VALID);
        assert_eq!(offset_of!(PoseHistory, timestamps), ph::TIMESTAMPS);
        assert_eq!(offset_of!(PoseHistory, pose_count), ph::POSE_COUNT);
        assert_eq!(offset_of!(PoseHistory, v1), ph::V1);
        assert_eq!(offset_of!(PoseHistory, t1), ph::T1);
        assert_eq!(offset_of!(PoseHistory, v1_count), ph::V1_COUNT);
        assert_eq!(offset_of!(PoseHistory, v2), ph::V2);
        assert_eq!(offset_of!(PoseHistory, t2), ph::T2);
        assert_eq!(offset_of!(PoseHistory, v2_count), ph::V2_COUNT);
        assert_eq!(offset_of!(PoseHistory, out_pose), ph::OUT_POSE);
        assert_eq!(offset_of!(PoseHistory, out_flags), ph::OUT_FLAGS);

        assert_eq!(
            offset_of!(CentralPoseEntry, raw_pose),
            central_pose_offsets::RAW_POSE
        );
        assert_eq!(
            offset_of!(CentralPoseEntry, source_object),
            central_pose_offsets::SOURCE_OBJECT
        );
        assert_eq!(
            offset_of!(CentralPoseEntry, lens),
            central_pose_offsets::LENS
        );
        assert_eq!(
            offset_of!(CentralPoseEntry, scalar80),
            central_pose_offsets::SCALAR80
        );
        assert_eq!(
            offset_of!(CentralPoseEntry, type9_index),
            central_pose_offsets::TYPE9_INDEX
        );
        assert_eq!(offset_of!(CentralPoseEntry, aux), central_pose_offsets::AUX);
        assert_eq!(
            offset_of!(CentralPoseEntry, aux_valid),
            central_pose_offsets::AUX_VALID
        );
        assert_eq!(offset_of!(CentralPoseEntry, _pad_149), 149);

        assert_eq!(offset_of!(PauseCameraCache, reset_marker), 4);
        assert_eq!(offset_of!(PauseCameraCache, last_marker), 8);
        assert_eq!(offset_of!(PauseCameraCache, base_qpc), 0x10);
        assert_eq!(offset_of!(PauseCameraCache, virtual_ts), 0x18);
        assert_eq!(offset_of!(PauseCameraCache, last_qpc), 0x20);
        assert_eq!(offset_of!(PauseCameraCache, filter_state), 0x28);
    }

    // --- Pose12 object layouts and math ---------------------------------

    #[test]
    fn pose_object_layouts_roundtrip_and_reject_short_slices() {
        let camera = pose_with(
            [1.5, -2.5, 3.25],
            [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        );
        let mut obj = vec![0u8; 80];
        assert!(camera.write_to_camera_object(&mut obj));
        for (i, value) in camera.position().iter().enumerate() {
            assert_eq!(get_f32(&obj, 20 + 4 * i), *value);
        }
        for i in 0..9 {
            assert_eq!(get_f32(&obj, 44 + 4 * i), camera.0[3 + i]);
        }
        assert_eq!(Pose12::from_camera_object(&obj), Some(camera));
        assert_eq!(Pose12::from_camera_object(&obj[..79]), None);
        assert!(!camera.write_to_camera_object(&mut obj[..79]));

        let source = pose_with(
            [7.0, 8.0, 9.0],
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        );
        let mut src = vec![0u8; 88];
        assert!(source.write_to_source_object(&mut src));
        for (i, value) in source.position().iter().enumerate() {
            assert_eq!(get_f32(&src, 8 + 4 * i), *value);
        }
        for i in 0..9 {
            assert_eq!(get_f32(&src, 52 + 4 * i), source.0[3 + i]);
        }
        assert_eq!(Pose12::from_source_object(&src), Some(source));
        assert_eq!(Pose12::from_source_object(&src[..87]), None);
        assert!(!source.write_to_source_object(&mut src[..87]));
    }

    #[test]
    fn normalize_and_orthonormalize_match_1000faa0_1000fb40() {
        let mut tiny = [0.0001f32, 0.0, 0.0];
        assert!(!Pose12::normalize3(&mut tiny));
        assert_eq!(tiny, [0.0001, 0.0, 0.0]);

        let mut v = [3.0f32, 4.0, 0.0];
        assert!(Pose12::normalize3(&mut v));
        assert!((v[0] - 0.6).abs() < 1e-6);
        assert!((v[1] - 0.8).abs() < 1e-6);

        let mut p = pose_with(
            [10.0, 20.0, 30.0],
            [2.0, 0.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 1.0],
        );
        p.orthonormalize();
        let b1 = &p.0[3..6];
        let b2 = &p.0[6..9];
        let b3 = &p.0[9..12];
        let dot12 = b1[0] * b2[0] + b1[1] * b2[1] + b1[2] * b2[2];
        assert!(dot12.abs() < 1e-6);
        for b in [b1, b2, b3] {
            let len = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-6);
        }
        // Input had a right-handed basis (cross(x, y) = +z).
        assert!(b3[2] > 0.99);

        // Left-handed input keeps the old negative third-axis sign.
        let mut left = pose_with(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0],
        );
        left.orthonormalize();
        assert!(left.0[11] < -0.99);
    }

    #[test]
    fn interpolate_matches_1000fd60() {
        let older = identity_pose([1.0, 2.0, 3.0]);
        let newer = identity_pose([3.0, 4.0, 5.0]);
        let p = Pose12::interpolate(&newer, &older, 0.5);
        assert_eq!(&p.0[0..3], &[2.0, 3.0, 4.0]);
        assert!(p.0[3..].iter().all(|v| v.is_finite()));
        assert_eq!(Pose12::interpolate(&newer, &older, 0.0), older);
        let at_one = Pose12::interpolate(&newer, &older, 1.0);
        assert_eq!(&at_one.0[0..3], &[3.0, 4.0, 5.0]);

        // Non-orthogonal bases are repaired after interpolation.
        let a = pose_with([0.0; 3], [2.0, 0.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 1.0]);
        let b = pose_with([0.0; 3], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let mixed = Pose12::interpolate(&a, &b, 0.5);
        let b1 = &mixed.0[3..6];
        let b2 = &mixed.0[6..9];
        let dot = b1[0] * b2[0] + b1[1] * b2[1] + b1[2] * b2[2];
        assert!(dot.abs() < 1e-6);
        assert!(!Pose12([f32::NAN; 12]).is_finite());
        assert!(!Pose12([f32::INFINITY; 12]).is_finite());
    }

    // --- CentralPoseTable ------------------------------------------------

    struct MockSource {
        camera: Option<Pose12>,
        source: Option<Pose12>,
        field4: u32,
        field80: f32,
        field84: f32,
        type9_index: u32,
        type9_limit: u32,
        aux: [u32; 2],
        camera_reads: u32,
        source_reads: u32,
    }

    impl MockSource {
        fn new() -> Self {
            Self {
                camera: Some(identity_pose([1.0, 2.0, 3.0])),
                source: Some(identity_pose([4.0, 5.0, 6.0])),
                field4: 0x1234,
                field80: 42.0,
                field84: 1.25,
                type9_index: 2,
                type9_limit: 5,
                aux: [1, 9],
                camera_reads: 0,
                source_reads: 0,
            }
        }
    }

    impl CentralPoseSource for MockSource {
        fn camera_pose(&mut self, _object: u32) -> Option<Pose12> {
            self.camera_reads += 1;
            self.camera
        }
        fn source_pose(&mut self, _source_object: u32) -> Option<Pose12> {
            self.source_reads += 1;
            self.source
        }
        fn field4(&mut self, _object: u32) -> u32 {
            self.field4
        }
        fn field80(&mut self, _object: u32) -> f32 {
            self.field80
        }
        fn field84(&mut self, _object: u32) -> f32 {
            self.field84
        }
        fn type9_index(&mut self, _slot: u32) -> u32 {
            self.type9_index
        }
        fn type9_limit(&mut self) -> u32 {
            self.type9_limit
        }
        fn aux_661968(&mut self, slot: u32) -> u32 {
            self.aux[slot as usize]
        }
    }

    #[test]
    fn central_gate_and_basic_sample() {
        let mut table = CentralPoseTable::new();
        assert!(table.entries.iter().all(|e| e == &CentralPoseEntry::new()));
        let mut src = MockSource::new();

        // Gate off -> no memory reads / no sample.
        assert!(!table.sample(7, 1, 0, &mut src));
        assert_eq!(src.camera_reads, 0);

        assert!(!table.reset_frame(false, true, true));
        assert!(!table.gate);
        assert!(!table.reset_frame(true, false, true));
        assert!(table.reset_frame(true, true, true));
        assert!(table.gate);
        assert_eq!(table.pending_slots, [0, 0]);

        // type <= 31 and slot <= 1.
        assert!(!table.sample(7, 0x20, 0, &mut src));
        assert!(!table.sample(7, 1, 2, &mut src));
        assert!(!table.sample(0, 1, 0, &mut src));

        assert!(table.sample(7, 1, 0, &mut src));
        assert_eq!(table.count, 1);
        let entry = table.entries[0];
        assert_eq!(entry.object, 7);
        assert_eq!(entry.pose_type, 1);
        assert_eq!(entry.slot, 0);
        assert_eq!(
            entry.raw_pose,
            [1.0, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(entry.field4, 0);
        assert_eq!(entry.aux, 1);
        assert_eq!(entry.aux_valid, 1);
        assert_eq!(entry.lens, 1.25);
        assert_eq!(entry.lens_valid, 1);
        assert_eq!(entry.scalar80, 42.0);
        assert_eq!(entry.scalar80_valid, 1);
        assert_eq!(entry.source_object, 0x1234);
        assert_eq!(entry.source_pose[0], 4.0);

        // Invalid camera pose (NaN/Inf) is rejected before touching entries.
        src.camera = Some(Pose12([f32::NAN; 12]));
        assert!(!table.sample(8, 1, 0, &mut src));
        assert_eq!(table.count, 1);
        src.camera = Some(Pose12([f32::INFINITY; 12]));
        assert!(!table.sample(8, 1, 0, &mut src));
        assert_eq!(table.count, 1);
    }

    #[test]
    fn central_type_sets_and_dedup_overflow() {
        let mut table = CentralPoseTable::new();
        assert!(table.reset_frame(true, true, true));
        let mut src = MockSource::new();

        // Types 16/17 store field4. Type 16 is not in 0x10008F80.
        assert!(table.sample(1, 16, 0, &mut src));
        assert_eq!(table.entries[0].field4, 0x1234);
        assert_eq!(table.entries[0].source_object, 0);
        assert_eq!(table.entries[0].aux, 0);
        assert_eq!(table.entries[0].aux_valid, 0);
        assert!(table.sample(1, 17, 1, &mut src));
        assert_eq!(table.entries[1].field4, 0x1234);

        // Aux type set {1..6,10,22,26,29}; slot 1 returns aux[1]=9 -> invalid.
        assert!(table.sample(1, 10, 1, &mut src));
        assert_eq!(table.entries[2].aux, 9);
        assert_eq!(table.entries[2].aux_valid, 0);
        assert_eq!(table.entries[2].source_object, 0);

        // Source pose is required finite for 0x10008F80 types.
        src.source = Some(Pose12([f32::NAN; 12]));
        assert!(table.sample(1, 24, 0, &mut src));
        assert_eq!(table.entries[3].source_object, 0);
        src.source = Some(identity_pose([4.0, 5.0, 6.0]));
        assert!(table.sample(1, 24, 0, &mut src)); // dedup updates in place
        assert_eq!(table.entries[3].source_object, 0x1234);
        assert_eq!(table.count, 4);

        // Range validation for lens/scalar80.
        src.field84 = 100_000.0;
        src.field80 = -100_000.0;
        assert!(table.sample(1, 7, 0, &mut src));
        assert_eq!(table.entries[4].lens_valid, 0);
        assert_eq!(table.entries[4].scalar80_valid, 0);

        // Fill remaining entries, then overflow on the 17th unique key.
        let mut object = 2u32;
        while table.count < 16 {
            assert!(table.sample(object, 2, 0, &mut src));
            object += 1;
        }
        assert!(!table.overflow);
        assert!(!table.sample(100, 2, 0, &mut src));
        assert!(table.overflow);
        // Lookup is disabled after overflow.
        assert!(table.lookup_with_tracking(1, 16, 0, true).is_none());
    }

    #[test]
    fn central_type9_pending_and_lookup_rules() {
        let mut table = CentralPoseTable::new();
        table.tracking_ready = true;
        table.camera_tracking_armed = true;
        assert!(table.reset_frame(true, true, true));
        let mut src = MockSource::new();

        // Type 9 requires a pending completed camera object in that slot.
        assert!(!table.sample(50, 9, 0, &mut src));
        assert_eq!(table.count, 0);
        assert!(!table.note_completed_camera_object(50, 2));
        assert!(table.note_completed_camera_object(50, 0));
        assert_eq!(table.pending_slots, [50, 0]);
        assert!(table.sample(50, 9, 0, &mut src));
        assert_eq!(table.pending_slots, [0, 0]);
        let entry = table.entries[0];
        assert_eq!(entry.type9_index, 2);
        assert_eq!(entry.type9_limit, 5);
        assert_eq!(entry.type9_valid, 1);
        assert_eq!(entry.source_object, 0);
        assert!(!table.sample(50, 9, 0, &mut src));
        assert_eq!(table.count, 1);

        src.type9_index = 5;
        assert!(table.note_completed_camera_object(50, 0));
        assert!(table.sample(50, 9, 0, &mut src));
        assert_eq!(table.entries[0].type9_valid, 0);
        src.type9_limit = 1;
        src.type9_index = 0;
        assert!(table.note_completed_camera_object(50, 0));
        assert!(table.sample(50, 9, 0, &mut src));
        assert_eq!(table.entries[0].type9_valid, 0);

        // The note helper is gated by 0x10008FB0's B3885 && B385C.
        table.camera_tracking_armed = false;
        assert!(!table.note_completed_camera_object(50, 1));
        table.camera_tracking_armed = true;
        assert!(table.note_completed_camera_object(50, 1));
        assert!(table.gate);
        table.tracking_ready = false;
        assert!(table.lookup(50, 9, 0).is_none());
        table.tracking_ready = true;
        assert!(table.lookup(50, 9, 0).is_some());
        assert!(table.lookup(50, 9, 1).is_none());
        assert!(table.reset_frame(true, true, true));
        assert!(table.lookup(50, 9, 0).is_none());
    }

    #[test]
    fn central_lookup_slot_field_helpers() {
        assert_eq!(CentralPoseTable::lookup_slot(false, 1), 0);
        assert_eq!(CentralPoseTable::lookup_slot(true, 3), 1);
        assert_eq!(CentralPoseTable::lookup_slot(true, 2), 0);

        assert_eq!(CentralPoseTable::lookup_field4(1, 1, 11), 11);
        assert_eq!(CentralPoseTable::lookup_field4(1, 6, 11), 11);
        assert_eq!(CentralPoseTable::lookup_field4(1, 8, 11), 11);
        assert_eq!(CentralPoseTable::lookup_field4(1, 9, 11), 11);
        assert_eq!(CentralPoseTable::lookup_field4(1, 24, 11), 11);
        assert_eq!(CentralPoseTable::lookup_field4(1, 10, 11), 0);
        assert_eq!(CentralPoseTable::lookup_field4(0, 1, 11), 0);

        assert_eq!(CentralPoseTable::lookup_field8(1, 3, 22, true), 22);
        assert_eq!(CentralPoseTable::lookup_field8(1, 8, 22, false), 22);
        assert_eq!(CentralPoseTable::lookup_field8(1, 9, 22, false), 22);
        assert_eq!(CentralPoseTable::lookup_field8(1, 23, 22, true), 22);
        assert_eq!(CentralPoseTable::lookup_field8(1, 23, 22, false), 0);
        assert_eq!(CentralPoseTable::lookup_field8(1, 2, 22, true), 0);
        assert_eq!(CentralPoseTable::lookup_field8(0, 3, 22, true), 0);
    }

    #[test]
    fn validate_pose48_and_pair_match_098d0_09a20() {
        let fields = [
            1.0, 0.0, 0.0, // basis 0
            0.0, 2.0, 0.0, // basis 1
            0.0, 0.0, 0.5, // basis 2
            7.0, 8.0, 9.0, // position
        ];
        let pose = CentralPoseTable::validate_pose48(&fields).expect("valid");
        assert_eq!(pose.position(), [7.0, 8.0, 9.0]);
        assert_eq!(&pose.0[3..12], &fields[0..9]);

        let mut too_small = fields;
        too_small[0] = 0.49; // length^2 = 0.2401 < 0.25
        assert!(CentralPoseTable::validate_pose48(&too_small).is_none());
        let mut too_large = fields;
        too_large[4] = 2.01; // length^2 = 4.0401 > 4.0
        assert!(CentralPoseTable::validate_pose48(&too_large).is_none());
        let mut has_inf = fields;
        has_inf[10] = f32::INFINITY;
        assert!(CentralPoseTable::validate_pose48(&has_inf).is_none());

        assert_eq!(
            CentralPoseTable::validate_pair(1.0, -2.0),
            Some((1.0, -2.0))
        );
        assert_eq!(CentralPoseTable::validate_pair(f32::NAN, 0.0), None);
        assert_eq!(CentralPoseTable::validate_pair(0.0, f32::INFINITY), None);
    }

    // --- PoseHistory -----------------------------------------------------

    fn pause_sample<'a>(
        object: u32,
        marker: u32,
        pose: &'a Pose12,
        qpc: i64,
    ) -> PausePoseSample<'a> {
        PausePoseSample {
            object,
            marker,
            pose,
            qpc,
            source_ptr: 0x1234,
            extra_scalar: Some(5.0),
            effective_pos: Some([1.0, 2.0, 3.0]),
        }
    }

    #[test]
    fn pause_insert_first_sample_reset_and_duplicate() {
        let mut history = PoseHistory::new();
        let mut cache = PauseCameraCache::default();
        let pose = identity_pose([1.0, 2.0, 3.0]);
        let freq = 1_000_000i64;
        let qpc = 10_000_000i64;

        assert!(history.insert_pause_pose(&mut cache, pause_sample(7, 0, &pose, qpc), freq));
        // Full reset inserts the initial pose at qpc - freq/64, then the
        // current sample at qpc.
        assert_eq!(history.pose_count, 2);
        assert_eq!(history.timestamps[0], (qpc - freq / 64) as u64);
        assert_eq!(history.timestamps[1], qpc as u64);
        assert_eq!(history.poses_a[0], pose.0);
        assert_eq!(history.poses_a[1], pose.0);
        assert_eq!(history.object, 7);
        assert_eq!(history.field8, 0x1234);
        assert_eq!(history.ready, 1);
        assert_eq!(history.effective_pos, [1.0, 2.0, 3.0]);
        assert_eq!(history.effective_pos_valid, 1);
        assert_eq!(history.scalar2_valid[0], 1);
        assert_eq!(f32::from_bits(history.scalar2[0]), 5.0);
        assert_eq!(cache.object, 7);
        assert_eq!(cache.reset_marker, 0);
        assert_eq!(cache.last_marker, 0);
        assert_eq!(cache.base_qpc, qpc);
        assert_eq!(cache.virtual_ts, qpc);
        assert_eq!(cache.last_qpc, qpc);

        // Duplicate marker is ignored and does not mutate anything.
        let before = history.clone();
        let cache_before = cache;
        assert!(!history.insert_pause_pose(&mut cache, pause_sample(7, 0, &pose, qpc + 100), freq));
        assert_eq!(history, before);
        assert_eq!(cache, cache_before);

        // Nan/inf pose, invalid frequency, zero object and invalid qpc reject.
        let bad_pose = Pose12::from_array([f32::NAN; 12]);
        assert!(!history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 1, &bad_pose, qpc + 100),
            freq
        ));
        let inf_pose = Pose12::from_array([f32::INFINITY; 12]);
        assert!(!history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 1, &inf_pose, qpc + 100),
            freq
        ));
        assert!(!history.insert_pause_pose(&mut cache, pause_sample(7, 1, &pose, qpc + 100), 127));
        assert!(!history.insert_pause_pose(&mut cache, pause_sample(0, 1, &pose, qpc + 100), freq));
        assert!(!history.insert_pause_pose(&mut cache, pause_sample(7, 1, &pose, 0), freq));
    }

    #[test]
    fn pause_insert_incremental_virtual_timestamp() {
        let mut history = PoseHistory::new();
        let mut cache = PauseCameraCache::default();
        let pose = identity_pose([1.0, 2.0, 3.0]);
        let freq = 1_000_000i64;
        let qpc = 10_000_000i64;
        assert!(history.insert_pause_pose(&mut cache, pause_sample(7, 0, &pose, qpc), freq));

        let pose2 = identity_pose([4.0, 5.0, 6.0]);
        assert!(history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 1, &pose2, qpc + 1000),
            freq
        ));
        // virtual_ts = reset base_qpc + (marker - reset_marker) * freq / 128.
        let expected_vt = qpc + freq / 128;
        assert_eq!(cache.virtual_ts, expected_vt);
        assert_eq!(history.timestamps[2], expected_vt as u64);
        assert_eq!(history.pose_count, 3);
        assert_eq!(history.poses_a[2], pose2.0);
        assert_eq!(history.pose_current, pose2.0);
        assert_eq!(cache.last_marker, 1);
        assert_eq!(cache.last_qpc, qpc + 1000);
        assert_eq!(cache.reset_marker, 0);
        assert_eq!(cache.base_qpc, qpc);

        // A marker jump > 16 forces a full reset even with small QPC delta.
        let pose3 = identity_pose([7.0, 8.0, 9.0]);
        let qpc3 = qpc + 2000;
        assert!(history.insert_pause_pose(&mut cache, pause_sample(7, 18, &pose3, qpc3), freq));
        assert_eq!(history.pose_count, 2);
        assert_eq!(history.timestamps[0], (qpc3 - freq / 64) as u64);
        assert_eq!(history.timestamps[1], qpc3 as u64);
        assert_eq!(cache.reset_marker, 18);
        assert_eq!(cache.last_marker, 18);
        assert_eq!(cache.base_qpc, qpc3);
        assert_eq!(cache.virtual_ts, qpc3);

        // A QPC gap > freq/4 also forces a full reset.
        assert!(history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 19, &pose3, qpc3 + freq / 4 + 1),
            freq
        ));
        assert_eq!(history.pose_count, 2);
        assert_eq!(cache.reset_marker, 19);
    }

    #[test]
    fn pause_insert_full_shift_and_equal_timestamp_guard() {
        let mut history = PoseHistory::new();
        let mut cache = PauseCameraCache::default();
        let freq = 1_000_000i64;
        let qpc = 10_000_000i64;
        let mut pose = identity_pose([0.0, 0.0, 0.0]);
        assert!(history.insert_pause_pose(&mut cache, pause_sample(7, 0, &pose, qpc), freq));
        // First call produced [t0, qpc]. Add markers 1..=6 -> 8 entries.
        for marker in 1..=6u32 {
            pose = identity_pose([marker as f32, 0.0, 0.0]);
            let ok = history.insert_pause_pose(
                &mut cache,
                pause_sample(7, marker, &pose, qpc + 1000 * marker as i64),
                freq,
            );
            assert!(ok);
        }
        assert_eq!(history.pose_count, 8);
        assert_eq!(history.timestamps[0], (qpc - freq / 64) as u64);
        assert_eq!(history.timestamps[1], qpc as u64);
        let before_drop = history.timestamps[1];
        let pose7 = identity_pose([7.0, 0.0, 0.0]);
        assert!(history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 7, &pose7, qpc + 7000),
            freq
        ));
        assert_eq!(history.pose_count, 8);
        // Full ring shifted left by one and appended at index 7.
        assert_eq!(history.timestamps[0], before_drop);
        assert_eq!(history.timestamps[7], (qpc + 7 * freq / 128) as u64);
        assert_eq!(history.poses_a[7], pose7.0);

        // Equal timestamp overwrites the last slot in place.  Use a manually
        // aligned cache: freq=128, marker=1, base_qpc=199 -> vt=200.
        let mut h = PoseHistory::new();
        h.pose_count = 2;
        h.timestamps[0] = 100;
        h.timestamps[1] = 200;
        h.poses_a[0] = identity_pose([1.0, 0.0, 0.0]).0;
        h.poses_a[1] = identity_pose([2.0, 0.0, 0.0]).0;
        h.b_valid[1] = 1;
        h.scalar1_valid[1] = 1;
        h.c_valid[1] = 1;
        let mut c = PauseCameraCache {
            object: 7,
            reset_marker: 0,
            last_marker: 1,
            base_qpc: 200,
            virtual_ts: 200,
            last_qpc: 200,
            ..PauseCameraCache::default()
        };
        let equal = identity_pose([3.0, 0.0, 0.0]);
        // marker 1 would be duplicate; choose marker such that vt equals 200:
        // base_qpc=200 + (marker - 0)*freq/128; with freq=128 marker 0 gives
        // 200 but duplicate. Use freq=0 is invalid, so set base and marker
        // directly: base_qpc=199, marker=1 -> vt=200, last_marker=0.
        c.base_qpc = 199;
        c.reset_marker = 0;
        c.last_marker = 0;
        c.last_qpc = 200;
        c.virtual_ts = 200;
        // freq=128, marker=1 -> vt = 199 + 1 = 200, qpc delta must be in
        // (0, 32].
        assert!(h.insert_pause_pose(&mut c, pause_sample(7, 1, &equal, 201), 128));
        assert_eq!(h.pose_count, 2);
        assert_eq!(h.timestamps[1], 200);
        assert_eq!(h.poses_a[1], equal.0);
        assert_eq!(h.b_valid[1], 0);
        assert_eq!(h.scalar1_valid[1], 0);
        assert_eq!(h.scalar2_valid[1], 1);
        assert_eq!(h.c_valid[1], 0);
    }

    #[test]
    fn pause_insert_out_of_order_resets_entries() {
        let mut history = PoseHistory::new();
        let mut cache = PauseCameraCache::default();
        let pose = identity_pose([1.0, 2.0, 3.0]);
        let freq = 1_000_000i64;
        let qpc = 10_000_000i64;
        assert!(history.insert_pause_pose(&mut cache, pause_sample(7, 0, &pose, qpc), freq));
        // Corrupt the last timestamp so the next computed virtual timestamp is
        // older than the stored last entry.
        let count = history.pose_count as usize;
        history.timestamps[count - 1] = (cache.virtual_ts + 128 + 1_000_000) as u64;
        history.b_valid[0] = 1;
        history.scalar1_valid[0] = 1;
        history.v1_count = 3;
        history.v2_count = 2;
        let new_pose = identity_pose([9.0, 9.0, 9.0]);
        assert!(history.insert_pause_pose(
            &mut cache,
            pause_sample(7, 1, &new_pose, qpc + 500),
            freq
        ));
        assert_eq!(history.pose_count, 1);
        assert_eq!(history.v1_count, 0);
        assert_eq!(history.v2_count, 0);
        assert_eq!(history.timestamps[0], cache.virtual_ts as u64);
        assert_eq!(history.poses_a[0], new_pose.0);
        assert_eq!(history.b_valid[0], 0);
        assert_eq!(history.scalar1_valid[0], 0);
        assert_eq!(history.timestamps[1], 0);
    }

    #[test]
    fn v1_v2_append_shift_and_equality() {
        let raw = identity_pose([10.0, 20.0, 30.0]);
        let mut context = raw;
        context.0[0] += 1.5;
        context.0[1] -= 2.0;
        context.0[2] += 0.25;
        let mut history = PoseHistory::new();
        history.object = 7;
        history.initialized = 1;
        history.ready = 1;
        history.pose_count = 1;
        history.poses_a[0] = raw.0;
        history.timestamps[0] = 1000;

        assert!(!history.append_v1(8, &raw, &context));
        assert!(!history.append_v1(7, &identity_pose([11.0, 20.0, 30.0]), &context));
        assert!(history.append_v1(7, &raw, &context));
        assert_eq!(history.v1_count, 1);
        assert_eq!(history.v1[0], [1.5, -2.0, 0.25]);
        assert_eq!(history.t1[0], 1000);

        // Same main timestamp cannot be appended twice (requires strictly
        // increasing V1 timestamps).
        assert!(!history.append_v1(7, &raw, &context));

        // Grow to 8 entries by advancing the main timestamp each time.
        for i in 1..8 {
            history.timestamps[0] = 1000 + i as u64 * 10;
            assert!(history.append_v1(7, &raw, &context));
        }
        assert_eq!(history.v1_count, 8);
        // Ninth append shifts V1 left and writes index 7.
        history.timestamps[0] = 2000;
        let mut shifted_ctx = raw;
        shifted_ctx.0[0] += 9.0;
        assert!(history.append_v1(7, &raw, &shifted_ctx));
        assert_eq!(history.v1_count, 8);
        assert_eq!(history.v1[7], [9.0, 0.0, 0.0]);
        assert_eq!(history.t1[7], 2000);
        assert_eq!(history.t1[0], 1010);

        // V2 append/equal/newer/older/full shift.
        let mut history = PoseHistory::new();
        assert!(!history.append_v2([0.0; 3], 0));
        assert!(!history.append_v2([f32::NAN, 0.0, 0.0], 100));
        assert!(history.append_v2([1.0, 2.0, 3.0], 100));
        assert_eq!(history.v2_count, 1);
        assert_eq!(history.v2[0], [1.0, 2.0, 3.0]);
        assert!(history.append_v2([9.0, 9.0, 9.0], 100));
        assert_eq!(history.v2_count, 1);
        assert_eq!(history.v2[0], [9.0, 9.0, 9.0]);
        assert!(history.append_v2([4.0, 5.0, 6.0], 200));
        assert_eq!(history.v2_count, 2);
        assert_eq!(history.v2[1], [4.0, 5.0, 6.0]);
        // Older timestamp resets to index 0.
        assert!(history.append_v2([7.0, 8.0, 9.0], 50));
        assert_eq!(history.v2_count, 1);
        assert_eq!(history.v2[0], [7.0, 8.0, 9.0]);
        assert_eq!(history.t2[0], 50);
        // Fill and shift.
        for i in 1..8 {
            assert!(history.append_v2([i as f32, 0.0, 0.0], 50 + i as i64 * 10));
        }
        assert_eq!(history.v2_count, 8);
        assert!(history.append_v2([99.0, 0.0, 0.0], 1000));
        assert_eq!(history.v2_count, 8);
        assert_eq!(history.v2[7], [99.0, 0.0, 0.0]);
        assert_eq!(history.t2[7], 1000);
        assert_eq!(history.v2[0], [1.0, 0.0, 0.0]);
        assert_eq!(history.t2[0], 60);
    }

    #[test]
    fn shift_timestamps_and_locale_interval() {
        let mut h = PoseHistory::new();
        h.pose_count = 3;
        h.timestamps[0] = 100;
        h.timestamps[1] = 200;
        h.timestamps[2] = 300;
        h.v1_count = 3;
        h.t1[0] = 110;
        h.t1[1] = 200;
        h.t1[2] = 300;
        assert_eq!(h.shift_timestamps(500), Some(200));
        assert_eq!(&h.timestamps[0..3], &[300, 400, 500]);
        assert_eq!(&h.t1[0..3], &[310, 400, 500]);
        assert_eq!(h.shift_timestamps(0), None);
        let mut empty = PoseHistory::new();
        assert_eq!(empty.shift_timestamps(500), None);

        let times = [100u64, 200, 300, 0, 0, 0, 0, 0];
        let start = PoseHistory::locate_interval(&times, 3, 50).unwrap();
        assert_eq!(
            start,
            Interval {
                lo: 0,
                hi: 0,
                alpha: 0.0,
                at_start: true,
                at_end: false
            }
        );
        let exact_start = PoseHistory::locate_interval(&times, 3, 100).unwrap();
        assert!(exact_start.at_start);
        let mid = PoseHistory::locate_interval(&times, 3, 250).unwrap();
        assert_eq!(mid.lo, 1);
        assert_eq!(mid.hi, 2);
        assert!((mid.alpha - 0.5).abs() < 1e-12);
        assert!(!mid.at_start && !mid.at_end);
        let end = PoseHistory::locate_interval(&times, 3, 300).unwrap();
        assert_eq!(
            end,
            Interval {
                lo: 2,
                hi: 2,
                alpha: 1.0,
                at_start: false,
                at_end: true
            }
        );
        assert!(
            PoseHistory::locate_interval(&times, 3, 1000)
                .unwrap()
                .at_end
        );
        assert!(PoseHistory::locate_interval(&times, 0, 100).is_none());
        assert!(PoseHistory::locate_interval(&times, 9, 100).is_none());
        assert!(PoseHistory::locate_interval(&times[..2], 3, 100).is_none());
        let bad = [100u64, 100, 300, 0, 0, 0, 0, 0];
        assert!(PoseHistory::locate_interval(&bad, 3, 150).is_none());
        let zero_first = [0u64, 100, 300, 0, 0, 0, 0, 0];
        assert!(PoseHistory::locate_interval(&zero_first, 3, 150).is_none());
    }

    #[test]
    fn query_pose_window_with_v2_offset() {
        let mut h = PoseHistory::new();
        h.pose_count = 2;
        h.timestamps[0] = 1000;
        h.timestamps[1] = 2000;
        h.poses_a[0] = identity_pose([0.0, 0.0, 0.0]).0;
        h.poses_a[1] = identity_pose([10.0, 0.0, 0.0]).0;
        h.v2_count = 2;
        h.t2[0] = 500;
        h.t2[1] = 2500;
        h.v2[0] = [1.0, 2.0, 3.0];
        h.v2[1] = [3.0, 4.0, 5.0];

        // target=1700, window=200 -> query=1500 -> T alpha 0.5, V2 alpha 0.5.
        // Retail 0x10010330 overwrites the output position with the V2
        // interpolation result, so [2,3,4] replaces the main-ring [5,0,0].
        let result = h.query_pose_window(1700, 200).unwrap();
        assert_eq!(result.interval.lo, 0);
        assert_eq!(result.interval.hi, 1);
        assert!((result.interval.alpha - 0.5).abs() < 1e-12);
        assert_eq!(&result.pose.0[0..3], &[2.0, 3.0, 4.0]);
        let v2 = result.v2_interval.unwrap();
        assert_eq!(v2.lo, 0);
        assert_eq!(v2.hi, 1);
        assert!(h.query_pose_window(1700, 0).is_none());
        assert!(h.query_pose_window(1700, -1).is_none());
        // No V2 entries -> main pose only.
        let mut h2 = PoseHistory::new();
        h2.pose_count = 1;
        h2.timestamps[0] = 1000;
        h2.poses_a[0] = identity_pose([1.0, 2.0, 3.0]).0;
        let r = h2.query_pose_window(1200, 100).unwrap();
        assert_eq!(r.interval.lo, 0);
        assert_eq!(r.pose.position(), [1.0, 2.0, 3.0]);
        assert!(r.v2_interval.is_none());
    }

    // --- Numeric helpers -------------------------------------------------

    #[test]
    fn lens_ratio_12d10_zero_interpolation_and_thresholds() {
        // Zero endpoint/current lens values are replaced by 1.0.
        let out = lens_ratio_12d10(Some(0.0), Some(2.0), 0.5, 1.5, 1.0, -1.0).unwrap();
        assert!((out[0] - 1.0).abs() < 1e-6);
        assert!((out[1] + 1.0).abs() < 1e-6);

        let out = lens_ratio_12d10(Some(0.0), Some(0.0), 0.25, 0.0, 1.0, -1.0).unwrap();
        assert_eq!(out, [1.0, -1.0]);

        // Invalid endpoint validity flags.
        assert!(lens_ratio_12d10(None, Some(2.0), 0.5, 1.0, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), None, 0.5, 1.0, 1.0, -1.0).is_none());
        // Non-positive/too-small/too-large values.
        assert!(lens_ratio_12d10(Some(-1.0), Some(1.0), 0.5, 1.0, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(0.0001), Some(1.0), 0.5, 1.0, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), Some(100000.0), 0.5, 1.0, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), Some(2.0), 0.5, 0.0001, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), Some(2.0), 0.5, f32::NAN, 1.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), Some(2.0), 0.5, 1.0, f32::NAN, -1.0).is_none());
        // Output magnitude thresholds (a5 = 0 -> out0 = 0 rejected).
        assert!(lens_ratio_12d10(Some(1.0), Some(2.0), 0.5, 1.0, 0.0, -1.0).is_none());
        assert!(lens_ratio_12d10(Some(1.0), Some(2.0), 0.5, 1.0, 100000.0, -1.0).is_none());
    }

    #[test]
    fn context_writeback_12030_layout_slot_mirror_and_validation() {
        let values: [f32; 12] = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let pose = Pose12(values);
        let out = context_writeback_12030(&pose, 0).unwrap();
        assert_eq!(&out[0..12], &values);
        assert_eq!(&out[12..16], &[-32.0, -50.0, -68.0, 4.0]);
        assert_eq!(&out[16..20], &[7.0, 10.0, 5.0, 8.0]);
        assert_eq!(&out[20..24], &[11.0, 6.0, 9.0, 12.0]);

        let mirrored = context_writeback_12030(&pose, 1).unwrap();
        assert_eq!(
            &mirrored[0..12],
            &[1.0, 2.0, 3.0, -4.0, -5.0, -6.0, 7.0, 8.0, 9.0, -10.0, -11.0, -12.0]
        );
        assert_eq!(&mirrored[12..16], &[32.0, -50.0, 68.0, -4.0]);
        assert_eq!(&mirrored[16..20], &[7.0, -10.0, -5.0, 8.0]);
        assert_eq!(&mirrored[20..24], &[-11.0, -6.0, 9.0, -12.0]);

        assert!(context_writeback_12030(&pose, 2).is_none());
        assert!(context_writeback_12030(&Pose12::from_array([f32::NAN; 12]), 0).is_none());
        // Overflow to infinity inside row 3 is rejected after computation.
        let huge = Pose12::from_array([
            1.0e30, 1.0e30, 1.0e30, 1.0e30, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ]);
        assert!(context_writeback_12030(&huge, 0).is_none());
    }

    #[test]
    fn post_context_state_machine_order() {
        let base = PostContextInput {
            central_sampling: true,
            tracking_ready: true,
            context_present: true,
            ready_flag: true,
            context_mode: 0,
            early_refresh_handled: false,
            current_is_type19: false,
            cache_valid: true,
            cache_interpolated: true,
            cache_timestamp: 100,
            canonical_timestamp: 100,
            camera_object_present: true,
            instance_present: true,
            instance_count: 2,
            instance_last_slot_valid: true,
            camera_lens: 1.0,
        };

        let d = post_context(&base);
        assert!(d.process);
        assert!(d.clear_ready);
        assert!(d.direct_pose_path);
        assert!(d.projection_scale_eligible);
        assert!(d.record_context_slot0);
        assert!(!d.already_applied && !d.type19_reset);

        // 1. Early 0x10013560 result wins over type19/ready.
        let mut input = base;
        input.early_refresh_handled = true;
        input.current_is_type19 = true;
        let d = post_context(&input);
        assert!(d.already_applied);
        assert!(d.clear_ready);
        assert!(!d.process && !d.type19_reset);

        // 2. Type 19 resets before ready check.
        input.early_refresh_handled = false;
        let mut input19 = input;
        input19.ready_flag = false;
        let d = post_context(&input19);
        assert!(d.type19_reset);
        assert!(d.clear_ready);
        assert!(!d.process);

        // 3. Ready==0 returns without clearing.
        let mut no_ready = base;
        no_ready.ready_flag = false;
        let d = post_context(&no_ready);
        assert!(!d.process);
        assert!(!d.clear_ready);

        // 4. Ready clears even if context is null.
        let mut no_context = base;
        no_context.context_present = false;
        let d = post_context(&no_context);
        assert!(!d.process);
        assert!(d.clear_ready);

        // 5. Direct path conditions.
        for mutation in [
            |i: &mut PostContextInput| i.central_sampling = false,
            |i: &mut PostContextInput| i.tracking_ready = false,
            |i: &mut PostContextInput| i.cache_valid = false,
            |i: &mut PostContextInput| i.cache_interpolated = false,
            |i: &mut PostContextInput| i.cache_timestamp = 99,
            |i: &mut PostContextInput| i.context_mode = 2,
        ] {
            let mut input = base;
            mutation(&mut input);
            let d = post_context(&input);
            assert!(d.process);
            assert!(!d.direct_pose_path);
            assert!(!d.projection_scale_eligible);
            assert!(!d.record_context_slot0);
        }

        // Projection eligibility subconditions.
        let mut input = base;
        input.context_mode = 1;
        let d = post_context(&input);
        assert!(d.direct_pose_path);
        assert!(!d.record_context_slot0);
        assert!(!d.projection_scale_eligible);

        let mut input = base;
        input.instance_present = false;
        assert!(!post_context(&input).projection_scale_eligible);
        let mut input = base;
        input.instance_count = 0;
        assert!(!post_context(&input).projection_scale_eligible);
        let mut input = base;
        input.instance_count = 9;
        assert!(!post_context(&input).projection_scale_eligible);
        let mut input = base;
        input.instance_last_slot_valid = false;
        assert!(!post_context(&input).projection_scale_eligible);
        let mut input = base;
        input.camera_lens = -0.1;
        assert!(!post_context(&input).projection_scale_eligible);

        // A5178 off skips the 13560/type19 checks but still processes a ready
        // context through validation.
        let mut input = base;
        input.central_sampling = false;
        input.early_refresh_handled = true;
        let d = post_context(&input);
        assert!(d.process);
        assert!(!d.already_applied);
        assert!(!d.direct_pose_path);
    }

    // --- Timeline --------------------------------------------------------

    #[test]
    fn alpha_f810_three_modes_and_clamping() {
        let mut t = Timeline {
            frequency: 1_000_000,
            coherent_render_interpolation: true,
            simulation_timing: true,
            transition_stage: 3,
            render_t1: 1100,
            render_t0: 100,
            window: 100,
            sim_time: 2000,
            sim_prev: 1000,
            sim_window: 200,
            fallback_interval: 100,
            ..Timeline::default()
        };
        // Coherent path takes priority over simulation path.
        assert!((t.alpha_f810(650) - 0.45).abs() < 1e-12);
        assert_eq!(t.alpha_f810(-1000), 0.0);
        assert_eq!(t.alpha_f810(5000), 1.0);
        // Non-positive window falls back to the full span, and the window is
        // subtracted from the elapsed time (clamping to zero here).
        t.window = 0;
        assert_eq!(t.alpha_f810(650), 0.0);
        assert!((t.alpha_f810(1500) - 0.4).abs() < 1e-12);
        // Stage < 3 returns 0 in coherent mode.
        t.transition_stage = 2;
        assert_eq!(t.alpha_f810(650), 0.0);

        // Simulation mode.
        t.coherent_render_interpolation = false;
        t.window = 200;
        assert!((t.alpha_f810(1500) - 0.3).abs() < 1e-12);
        t.sim_window = 0;
        assert_eq!(t.alpha_f810(1500), 0.0);
        assert!((t.alpha_f810(2500) - 0.5).abs() < 1e-12);
        t.sim_prev = 0;
        assert_eq!(t.alpha_f810(1500), 0.0);

        // Fallback mode: (t - 99100) / 98458 when positive, else 1.0.
        t.simulation_timing = false;
        t.render_t1 = 1000;
        t.fallback_interval = 100;
        assert!((t.alpha_f810(1050) - 0.5).abs() < 1e-12);
        assert_eq!(t.alpha_f810(0), 0.0);
        assert_eq!(t.alpha_f810(5000), 1.0);
        t.fallback_interval = 0;
        assert_eq!(t.alpha_f810(1050), 1.0);
    }

    #[test]
    fn alpha_f9c0_and_pose_window_update() {
        let mut t = Timeline {
            frequency: 1_000_000,
            simulation_timing: true,
            anchor_time: 2000,
            anchor_prev: 1000,
            window: 200,
            render_t1: 1000,
            render_t0: 0,
            sim_time: 2000,
            sim_prev: 1000,
            sim_window: 200,
            ..Timeline::default()
        };
        assert!((t.alpha_f9c0(1600) - 0.4).abs() < 1e-12);
        assert_eq!(t.alpha_f9c0(5000), 1.0);
        assert_eq!(t.alpha_f9c0(0), 0.0);
        // Invalid anchor/window delegates to alpha_f810.
        t.window = 0;
        t.coherent_render_interpolation = false;
        assert_eq!(t.alpha_f9c0(1500), t.alpha_f810(1500));
        t.window = 200;
        t.anchor_time = 0;
        assert_eq!(t.alpha_f9c0(1500), t.alpha_f810(1500));
        t.anchor_time = 2000;
        t.anchor_prev = 0;
        assert_eq!(t.alpha_f9c0(1500), 0.0);
        t.anchor_prev = 3000;
        assert_eq!(t.alpha_f9c0(1500), 0.0);

        // 0x1000DA90's qword_11098308 update rule.
        let mut u = Timeline {
            frequency: 1_000_000,
            ..Timeline::default()
        };
        assert_eq!(u.update_pose_window(1000), 1_000_000 / 32);
        assert_eq!(u.anchor_time, 1000);
        assert_eq!(u.anchor_prev, 0);
        assert_eq!(u.update_pose_window(1000 + 50_000), 50_000);
        assert_eq!(u.anchor_time, 51_000);
        assert_eq!(u.anchor_prev, 1000);
        assert_eq!(u.update_pose_window(51_000 + 4_999), 1_000_000 / 32);
        assert_eq!(u.anchor_prev, 51_000);
        let third = 51_000 + 4_999;
        assert_eq!(u.update_pose_window(third + 200_001), 1_000_000 / 32);
        assert_eq!(u.anchor_prev, third);
        assert_eq!(u.update_pose_window(third + 200_001 + 100_001), 100_001);
    }

    #[test]
    fn tick_interval_modes() {
        let freq = 3_200_000i64;
        let mut t = Timeline {
            frequency: freq,
            ..Timeline::default()
        };
        assert_eq!(t.tick_interval(false), 50_000);
        assert_eq!(tick_interval(freq, false, true), 50_000);
        t.vehicle_render_local_interpolation = true;
        assert_eq!(t.tick_interval(false), 100_000);
        assert_eq!(t.tick_interval(true), 200_000);
        assert_eq!(tick_interval(freq, true, false), 100_000);
        assert_eq!(tick_interval(freq, true, true), 200_000);
    }

    #[test]
    fn clock_boundary_gap_and_interval_formulas() {
        let freq = 1_000_000i64;
        // No previous boundary.
        let r = clock_boundary_gap(0, 1_000_000, 0, 100, freq).unwrap();
        assert!(!r.reset_timeline);
        assert_eq!(r.gap_ms, 0);
        assert_eq!(r.interval, freq / 64);
        // Exactly 250 ms does not reset.
        let r = clock_boundary_gap(100, 100 + freq / 4, 100, 100 + freq / 64, freq).unwrap();
        assert!(!r.reset_timeline);
        assert_eq!(r.interval, freq / 64);
        // 250 ms + 1 tick resets and reports milliseconds.
        let r = clock_boundary_gap(100, 100 + freq / 4 + 1, 100, 100 + 50_000, freq).unwrap();
        assert!(r.reset_timeline);
        assert_eq!(r.gap_ms, 250);
        assert_eq!(r.interval, 50_000);
        // 5 ms..100 ms interval bounds; outside -> freq/64.
        assert_eq!(boundary_interval(100, 100 + freq / 200, freq), 5000);
        assert_eq!(boundary_interval(100, 100 + freq / 10, freq), 100_000);
        assert_eq!(boundary_interval(100, 100 + 4999, freq), freq / 64);
        assert_eq!(boundary_interval(100, 100 + 100_001, freq), freq / 64);
        // Previous sim time 0 (qword_110CF778 == 0) always uses freq/64.
        assert_eq!(boundary_interval(0, 100_000, freq), freq / 64);
        // Invalid frequency/now.
        assert!(clock_boundary_gap(100, 200, 100, 200, 0).is_none());
        assert!(clock_boundary_gap(100, 0, 100, 200, freq).is_none());
        // Gap ms uses integer truncation like the retail log computation.
        let r = clock_boundary_gap(0, 1, 0, 0, 1_000_000).unwrap();
        assert!(!r.reset_timeline);
        let r = clock_boundary_gap(1, 1_000_001, 1, 1 + freq / 64, freq).unwrap();
        assert!(r.reset_timeline);
        assert_eq!(r.gap_ms, 1000);
    }

    #[test]
    fn canonical_tick_continuous_and_reset_paths() {
        let freq = 1_000_000i64;
        let mut state = CanonicalTickState {
            continuous: true,
            last_sim_tick: 10,
            last_qpc: 1_000_000,
            tick_anchor: 10,
            base_time: 1_000_000,
        };
        let r = canonical_tick(&mut state, true, false, 12, 1_100_000, freq);
        assert_eq!(r.timestamp, 1_000_000 + (2 * freq) / 64);
        assert!(!r.reset_flag);
        assert!(r.continuous);
        assert_eq!(r.last_sim_tick, 12);
        assert_eq!(r.last_qpc, 1_100_000);
        assert_eq!(r.tick_anchor, 10);
        assert_eq!(r.base_time, 1_000_000);

        // State change resets and reports previous continuity.
        let r = canonical_tick(&mut state, true, true, 13, 1_200_000, freq);
        assert_eq!(r.timestamp, 1_200_000);
        assert!(r.reset_flag);
        assert!(r.continuous);
        assert_eq!(r.last_sim_tick, 13);
        assert_eq!(r.last_qpc, 1_200_000);
        assert_eq!(r.tick_anchor, 13);
        assert_eq!(r.base_time, 1_200_000);

        // Delta simulation tick > 16 resets.
        let r = canonical_tick(&mut state, true, false, 30, 1_300_000, freq);
        assert_eq!(r.timestamp, 1_300_000);
        assert!(r.reset_flag);
        assert_eq!(state.tick_anchor, 30);
        // Delta qpc > freq/4 resets.
        let r = canonical_tick(&mut state, true, false, 31, 1_300_000 + freq / 4 + 1, freq);
        assert_eq!(r.timestamp, 1_300_000 + freq / 4 + 1);
        assert!(r.reset_flag);
        // Delta qpc equal freq/4 is accepted; delta sim must be >0.
        let base = state.base_time;
        let last_qpc = state.last_qpc;
        let r = canonical_tick(&mut state, true, false, 32, last_qpc + freq / 4, freq);
        assert!(!r.reset_flag);
        assert_eq!(r.timestamp, base + freq / 64);
        let last_qpc = state.last_qpc;
        let r = canonical_tick(&mut state, true, false, 32, last_qpc + 1, freq);
        assert!(r.reset_flag);
        assert_eq!(r.timestamp, last_qpc + 1);

        // Disabled / invalid args leave state untouched and return now_qpc.
        let snapshot = state;
        let r = canonical_tick(&mut state, false, false, 40, 2_000_000, freq);
        assert_eq!(r.timestamp, 2_000_000);
        assert!(!r.reset_flag);
        assert_eq!(state, snapshot);
        let r = canonical_tick(&mut state, true, false, 40, 0, freq);
        assert_eq!(r.timestamp, 0);
        assert!(!r.reset_flag);
        assert_eq!(state, snapshot);
    }

    #[test]
    fn sim_timestamp_rebase_grace_and_shift_helper() {
        let freq = 1_000_000i64;
        let mut state = SimTimestampState {
            rebase_pending: true,
            no_resume_extrapolation: false,
            grace_until: 0,
        };
        let r = sim_timestamp(&mut state, 12345, freq);
        assert_eq!(r.timestamp, 12345);
        assert!(r.pending_cleared);
        assert!(r.visual_resume_grace);
        assert!(!r.no_resume_cleared);
        assert_eq!(r.grace_until, 12345 + freq / 2);
        assert_eq!(state.grace_until, 12345 + freq / 2);
        assert!(!state.rebase_pending);

        // Second call is a no-op because the pending flag was cleared.
        let r = sim_timestamp(&mut state, 20000, freq);
        assert!(!r.pending_cleared);
        assert_eq!(r.grace_until, 12345 + freq / 2);

        // No-resume flag clears grace and itself.
        let mut state = SimTimestampState {
            rebase_pending: true,
            no_resume_extrapolation: true,
            grace_until: 999,
        };
        let r = sim_timestamp(&mut state, 1000, freq);
        assert!(r.pending_cleared);
        assert!(r.no_resume_cleared);
        assert!(!r.visual_resume_grace);
        assert_eq!(r.grace_until, 0);
        assert!(!state.no_resume_extrapolation);

        // Guard conditions do not consume the pending flag.
        let mut state = SimTimestampState {
            rebase_pending: true,
            no_resume_extrapolation: false,
            grace_until: 77,
        };
        let r = sim_timestamp(&mut state, 0, freq);
        assert!(!r.pending_cleared);
        assert_eq!(r.grace_until, 77);
        assert!(state.rebase_pending);
        let r = sim_timestamp(&mut state, 1000, 0);
        assert!(!r.pending_cleared);
        assert!(state.rebase_pending);

        assert_eq!(rebase_shift(1000, Some(850), 100), 50);
        assert_eq!(rebase_shift(1000, Some(900), 100), 0);
        assert_eq!(rebase_shift(1000, Some(0), 100), 0);
        assert_eq!(rebase_shift(0, Some(850), 100), 0);
        assert_eq!(rebase_shift(1000, Some(850), 0), 0);
        assert_eq!(rebase_shift(1000, None, 100), 0);
    }
}
