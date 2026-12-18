//! Vehicle-local render-pose runtime helpers for `vulkana.dll`.
//!
//! This module is intentionally independent of the hook glue in
//! `pose_runtime.rs` and `lib.rs`.  It contains:
//!
//! * the two per-tick table maintenance routines `0x10016BF0` (1024x48
//!   vehicle cache + 64x32 mirror of the game's 64x52 table) and `0x10016670`
//!   (600x184 vehicle history table, fed by the game's 600x128 table);
//! * pure-Rust ports of `0x10011130` (types 1/2/7/24), `0x10010790` (types
//!   4/6), `0x10010E00` (types 3..6 extrapolation) and `0x10012640`
//!   (vehicle/camera orientation rebuild).
//!
//! The retail functions read game globals in `nfs4.exe` at
//! `0x8AE388` (64x52 table) and `0x87F76C` (600x128 table).  On 32-bit
//! Windows the runtime table update refreshes its private copies from those
//! addresses through a guarded `GetModuleHandleW("nfs4.exe")` lookup.  On
//! every other target (and for unit tests) the private copies are used
//! directly.  The driver-side tables (`0x11099140`, `0x110986E0`,
//! `0x110B3B70`) are represented by the module's internal `Mutex` state.
//!
//! All game addresses below are `vulkana.dll` virtual addresses unless the
//! text explicitly says "game VA".

use crate::pose::{Pose12, PoseHistory};
use std::sync::{Mutex, MutexGuard, OnceLock};

// ---------------------------------------------------------------------------
// Retail table sizes and game VAs.
// ---------------------------------------------------------------------------

/// `0x11099140`: 1024 entries, 48 bytes each.
const CACHE_1024_STRIDE: usize = 48;
const CACHE_1024_COUNT: usize = 1024;
const CACHE_1024_ACTIVE: usize = 0;
const CACHE_1024_KEY_A: usize = 32;
const CACHE_1024_KEY_B: usize = 40;

/// Game VA `0x8AE388`: 64 entries, 52 bytes each.
#[cfg_attr(not(all(windows, target_arch = "x86")), allow(dead_code))]
const GAME_SOURCE_64_VA: usize = 0x8A_E388;
const SOURCE_64_STRIDE: usize = 52;
const SOURCE_64_COUNT: usize = 64;
const SOURCE_64_CONTENT: usize = 24;
const SOURCE_64_GATE: usize = 40;

/// `0x110986E0`: 64 entries, 32 bytes each (24 content bytes + qword stamp).
const MIRROR_64_STRIDE: usize = 32;
const MIRROR_64_STAMP: usize = 24;

/// Game VA `0x87F76C`: 600 entries, 128 bytes each.
#[cfg_attr(not(all(windows, target_arch = "x86")), allow(dead_code))]
const GAME_SOURCE_600_VA: usize = 0x87_F76C;
const SOURCE_600_STRIDE: usize = 128;
const SOURCE_600_COUNT: usize = 600;
const SOURCE_600_ACTIVE: usize = 0;
const SOURCE_600_POS: usize = 12;
const SOURCE_600_KEY: usize = 124;

/// `0x110B3B70`: 600 entries, 184 bytes each.
const TABLE_600_STRIDE: usize = 184;
const TABLE_600_OBJECT: usize = 0;
const TABLE_600_START: usize = 8;
const TABLE_600_COUNT: usize = 16;
const TABLE_600_TIMESTAMPS: usize = 24;
const TABLE_600_POSES: usize = 88;
const TABLE_600_SLOTS: usize = 8;

#[cfg_attr(not(all(windows, target_arch = "x86")), allow(dead_code))]
const GAME_IMAGE_BASE: usize = 0x40_0000;

/// Byte offsets inside the 3448-byte module snapshot at `unk_110A5180`
/// (`0x10015C50`/`0x10016180`/`0x10016290`/`0x100172C0`/`0x10017400`).
pub mod snapshot_offsets {
    pub const OBJECT: usize = 0;
    pub const TIMESTAMP: usize = 8;
    pub const SOURCE_POSE: usize = 16;
    pub const MODULE_POSE: usize = 64;
    pub const TRANSFORM_POSE: usize = 112;
    /// 3x3 matrix copied from `TRANSFORM_POSE + 12` by `0x10016180`.
    pub const BASIS_MATRIX: usize = 160;
    /// `0x10015C50` adjusted poses-C pose (position + basis).
    pub const ADJUSTED_POSE: usize = 196;
    pub const ADJUSTED_VALID: usize = 244;
    pub const CALLER_FRAME: usize = 248;
    pub const CACHED_OBJECT: usize = 252;
    pub const CACHED_OBJECT_BYTES: usize = 0x13C;
    pub const OBJECT_COPY: usize = 568;
    pub const OBJECT_COPY_BYTES: usize = 2740;
    pub const RENDER_BLOCK: usize = 3308;
    pub const RENDER_BLOCK_BYTES: usize = 0x88;
    pub const RENDER_VALID: usize = 3444;
    /// `0x10017400` returned headlight pose pointer (`+2092`).
    pub const HEADLIGHT_CACHE: usize = 2092;
    /// 24-float headlight pose checked by `0x10017400` (`+2096..+2192`).
    pub const HEADLIGHT_POSE: usize = 2096;
    pub const HEADLIGHT_POSE_BYTES: usize = 0x60;
    /// 136-byte headlight object cache block (`+3308..+3444`).
    pub const HEADLIGHT_COPY: usize = 3308;
    pub const HEADLIGHT_COPY_BYTES: usize = 0x88;
    pub const VALID: usize = 3445;
    pub const SIZE: usize = 3448;
}

// ---------------------------------------------------------------------------
// Internal table state.
// ---------------------------------------------------------------------------

struct VehicleTables {
    /// Driver table `0x11099140` (1024 x 48).
    cache_1024: Vec<u8>,
    /// Private copy of game table `0x8AE388` (64 x 52).
    source_64: Vec<u8>,
    /// Driver mirror `0x110986E0` (64 x 32).
    mirror_64: Vec<u8>,
    /// Private copy of game table `0x87F76C` (600 x 128).
    source_600: Vec<u8>,
    /// Driver table `0x110B3B70` (600 x 184).
    table_600: Vec<u8>,
    /// `dword_11098324`: ring cursor for `0x10016D90` (0..1023).
    cache_cursor: usize,
}

impl VehicleTables {
    fn new() -> Self {
        Self {
            cache_1024: vec![0u8; CACHE_1024_STRIDE * CACHE_1024_COUNT],
            source_64: vec![0u8; SOURCE_64_STRIDE * SOURCE_64_COUNT],
            mirror_64: vec![0u8; MIRROR_64_STRIDE * SOURCE_64_COUNT],
            source_600: vec![0u8; SOURCE_600_STRIDE * SOURCE_600_COUNT],
            table_600: vec![0u8; TABLE_600_STRIDE * SOURCE_600_COUNT],
            cache_cursor: 0,
        }
    }

    fn clear(&mut self) {
        self.cache_1024.fill(0);
        self.source_64.fill(0);
        self.mirror_64.fill(0);
        self.source_600.fill(0);
        self.table_600.fill(0);
        self.cache_cursor = 0;
    }
}

static TABLES: OnceLock<Mutex<VehicleTables>> = OnceLock::new();

fn lock_tables() -> MutexGuard<'static, VehicleTables> {
    let mutex = TABLES.get_or_init(|| Mutex::new(VehicleTables::new()));
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

// ---------------------------------------------------------------------------
// Little-endian byte helpers (never panic).
// ---------------------------------------------------------------------------

fn rd_u32(buf: &[u8], off: usize) -> Option<u32> {
    let bytes: [u8; 4] = buf.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn rd_i64(buf: &[u8], off: usize) -> Option<i64> {
    let bytes: [u8; 8] = buf.get(off..off.checked_add(8)?)?.try_into().ok()?;
    Some(i64::from_le_bytes(bytes))
}

fn rd_f32(buf: &[u8], off: usize) -> Option<f32> {
    let bytes: [u8; 4] = buf.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(f32::from_le_bytes(bytes))
}

fn wr_u32(buf: &mut [u8], off: usize, value: u32) -> bool {
    match buf.get_mut(off..off.checked_add(4).unwrap_or(usize::MAX)) {
        Some(dst) => {
            dst.copy_from_slice(&value.to_le_bytes());
            true
        }
        None => false,
    }
}

fn wr_i64(buf: &mut [u8], off: usize, value: i64) -> bool {
    match buf.get_mut(off..off.checked_add(8).unwrap_or(usize::MAX)) {
        Some(dst) => {
            dst.copy_from_slice(&value.to_le_bytes());
            true
        }
        None => false,
    }
}

fn wr_f32(buf: &mut [u8], off: usize, value: f32) -> bool {
    match buf.get_mut(off..off.checked_add(4).unwrap_or(usize::MAX)) {
        Some(dst) => {
            dst.copy_from_slice(&value.to_le_bytes());
            true
        }
        None => false,
    }
}

fn zero_range(buf: &mut [u8], off: usize, len: usize) {
    if let Some(dst) = buf.get_mut(off..off.saturating_add(len)) {
        dst.fill(0);
    }
}

fn copy_range(buf: &mut [u8], dst: usize, src: usize, len: usize) {
    if let Some(src_end) = src.checked_add(len) {
        if dst.checked_add(len).is_some_and(|end| end <= buf.len()) && src_end <= buf.len() {
            buf.copy_within(src..src_end, dst);
        }
    }
}

// ---------------------------------------------------------------------------
// Guarded game-memory source refresh (32-bit Windows only).
// ---------------------------------------------------------------------------

#[cfg(all(windows, target_arch = "x86"))]
mod win {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    /// Copy `dst.len()` bytes from a game image virtual address.  Returns
    /// `false` when `nfs4.exe` is not loaded; the caller then keeps its
    /// private copy (which is also the host/test behaviour).
    pub fn read_game_table(va: usize, dst: &mut [u8]) -> bool {
        if va < super::GAME_IMAGE_BASE || dst.is_empty() {
            return false;
        }
        let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
        let handle = unsafe { GetModuleHandleW(name.as_ptr()) };
        if handle == 0 {
            return false;
        }
        let addr = (handle as usize).wrapping_add(va - super::GAME_IMAGE_BASE);
        if addr == 0 {
            return false;
        }
        // The game's .bss is mapped whenever nfs4.exe is loaded; the retail
        // driver reads these exact tables unconditionally on this path.
        unsafe {
            std::ptr::copy_nonoverlapping(addr as *const u8, dst.as_mut_ptr(), dst.len());
        }
        true
    }
}

// ---------------------------------------------------------------------------
// 0x10016BF0 / 0x10016670 table maintenance.
// ---------------------------------------------------------------------------

/// Retail `0x10016BF0`: update the 1024x48 driver cache timestamps and mirror
/// the game's 64x52 table into the 64x32 driver table.
fn update_16bf0(tables: &mut VehicleTables, timestamp: i64) {
    // 1024 x 48: active entries whose second stamp is still zero get both
    // stamps written; the first stamp is kept when it is in (0, timestamp].
    for i in 0..CACHE_1024_COUNT {
        let off = i * CACHE_1024_STRIDE;
        let active = rd_u32(&tables.cache_1024, off + CACHE_1024_ACTIVE).unwrap_or(0);
        if active == 0 {
            continue;
        }
        let stamp_b = rd_i64(&tables.cache_1024, off + CACHE_1024_KEY_B).unwrap_or(0);
        if stamp_b != 0 {
            continue;
        }
        let _ = wr_i64(&mut tables.cache_1024, off + CACHE_1024_KEY_B, timestamp);
        let stamp_a = rd_i64(&tables.cache_1024, off + CACHE_1024_KEY_A).unwrap_or(0);
        if !(stamp_a > 0 && stamp_a <= timestamp) {
            let _ = wr_i64(&mut tables.cache_1024, off + CACHE_1024_KEY_A, timestamp);
        }
    }

    // 64 x 52 -> 64 x 32: source gate is the dword at +40.  Content is
    // 24 bytes; change detection compares only the first 20 bytes.
    for j in 0..SOURCE_64_COUNT {
        let so = j * SOURCE_64_STRIDE;
        let mo = j * MIRROR_64_STRIDE;
        let gate = rd_u32(&tables.source_64, so + SOURCE_64_GATE).unwrap_or(0);
        if gate == 0 {
            let _ = wr_i64(&mut tables.mirror_64, mo + MIRROR_64_STAMP, 0);
            continue;
        }
        let mirror_stamp = rd_i64(&tables.mirror_64, mo + MIRROR_64_STAMP).unwrap_or(0);
        let content_changed = match (
            tables.mirror_64.get(mo..mo + 20),
            tables.source_64.get(so..so + 20),
        ) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        if mirror_stamp == 0 || content_changed {
            let mut content = [0u8; SOURCE_64_CONTENT];
            if let Some(src) = tables.source_64.get(so..so + SOURCE_64_CONTENT) {
                content.copy_from_slice(src);
                if let Some(dst) = tables.mirror_64.get_mut(mo..mo + SOURCE_64_CONTENT) {
                    dst.copy_from_slice(&content);
                }
                let _ = wr_i64(&mut tables.mirror_64, mo + MIRROR_64_STAMP, timestamp);
            }
        }
    }
}

/// Retail `0x10016670`: update the 600x184 vehicle history table from the
/// game's 600x128 source table.
fn update_16670(tables: &mut VehicleTables, timestamp: i64) {
    for i in 0..SOURCE_600_COUNT {
        let eo = i * TABLE_600_STRIDE;
        let object = rd_u32(&tables.table_600, eo + TABLE_600_OBJECT).unwrap_or(0);
        if object == 0 {
            continue;
        }
        let so = i * SOURCE_600_STRIDE;
        let active = rd_u32(&tables.source_600, so + SOURCE_600_ACTIVE).unwrap_or(0);
        let key = rd_u32(&tables.source_600, so + SOURCE_600_KEY).unwrap_or(0);
        if active == 0 || key != object {
            zero_range(&mut tables.table_600, eo, TABLE_600_STRIDE);
            continue;
        }
        let p0 = rd_f32(&tables.source_600, so + SOURCE_600_POS).unwrap_or(f32::NAN);
        let p1 = rd_f32(&tables.source_600, so + SOURCE_600_POS + 4).unwrap_or(f32::NAN);
        let p2 = rd_f32(&tables.source_600, so + SOURCE_600_POS + 8).unwrap_or(f32::NAN);
        if !p0.is_finite() || !p1.is_finite() || !p2.is_finite() {
            zero_range(&mut tables.table_600, eo, TABLE_600_STRIDE);
            continue;
        }

        let mut count = rd_u32(&tables.table_600, eo + TABLE_600_COUNT).unwrap_or(0) as usize;
        if count > TABLE_600_SLOTS {
            zero_range(&mut tables.table_600, eo, TABLE_600_STRIDE);
            continue;
        }
        if count != 0 {
            let last_ts = rd_i64(
                &tables.table_600,
                eo + TABLE_600_TIMESTAMPS + 8 * (count - 1),
            )
            .unwrap_or(0);
            if timestamp < last_ts {
                count = 0;
                let _ = wr_u32(&mut tables.table_600, eo + TABLE_600_COUNT, 0);
            }
        }
        let start = rd_i64(&tables.table_600, eo + TABLE_600_START).unwrap_or(0);
        if start == 0 {
            let _ = wr_i64(&mut tables.table_600, eo + TABLE_600_START, timestamp);
        }
        if count != 0 {
            let last_ts = rd_i64(
                &tables.table_600,
                eo + TABLE_600_TIMESTAMPS + 8 * (count - 1),
            )
            .unwrap_or(0);
            if timestamp == last_ts {
                let po = eo + TABLE_600_POSES + 12 * (count - 1);
                let _ = wr_f32(&mut tables.table_600, po, p0);
                let _ = wr_f32(&mut tables.table_600, po + 4, p1);
                let _ = wr_f32(&mut tables.table_600, po + 8, p2);
                continue;
            }
        }
        if count == TABLE_600_SLOTS {
            // Shift the 8 stamps and 8 positions left by one slot.
            copy_range(
                &mut tables.table_600,
                eo + TABLE_600_TIMESTAMPS,
                eo + TABLE_600_TIMESTAMPS + 8,
                56,
            );
            copy_range(
                &mut tables.table_600,
                eo + TABLE_600_POSES,
                eo + TABLE_600_POSES + 12,
                84,
            );
            count = TABLE_600_SLOTS - 1;
            let _ = wr_u32(&mut tables.table_600, eo + TABLE_600_COUNT, count as u32);
        }
        let _ = wr_i64(
            &mut tables.table_600,
            eo + TABLE_600_TIMESTAMPS + 8 * count,
            timestamp,
        );
        let po = eo + TABLE_600_POSES + 12 * count;
        let _ = wr_f32(&mut tables.table_600, po, p0);
        let _ = wr_f32(&mut tables.table_600, po + 4, p1);
        let _ = wr_f32(&mut tables.table_600, po + 8, p2);
        let _ = wr_u32(
            &mut tables.table_600,
            eo + TABLE_600_COUNT,
            (count + 1) as u32,
        );
    }
}

/// Clear all private vehicle table state (initial DLL state / `reset`).
pub fn reset() {
    lock_tables().clear();
}

/// Per-simulation-tick vehicle table update.
///
/// Mirrors the retail order `0x10016BF0` then `0x10016670`.
///
/// * `timestamp` is the 64-bit simulation/QPC timestamp passed as `a1`.
/// * `vehicle_local_interpolation` is `byte_110A5147`.  `0x10016670` also
///   requires `byte_110990FF`; the independent `tire_spray_enabled` parameter
///   is that gate.
/// * `frequency` is accepted for API symmetry; neither retail routine reads it.
///
/// A timestamp `<= 0` is a no-op (retail only runs the loops when `a1 > 0`).
pub fn on_sim_tick(
    timestamp: i64,
    vehicle_local_interpolation: bool,
    tire_spray_enabled: bool,
    frequency: i64,
) {
    let _ = frequency;
    if timestamp <= 0 || !vehicle_local_interpolation {
        return;
    }
    let mut tables = lock_tables();
    #[cfg(all(windows, target_arch = "x86"))]
    {
        let _ = win::read_game_table(GAME_SOURCE_64_VA, &mut tables.source_64);
        let _ = win::read_game_table(GAME_SOURCE_600_VA, &mut tables.source_600);
    }
    update_16bf0(&mut tables, timestamp);
    if tire_spray_enabled {
        update_16670(&mut tables, timestamp);
    }
}

// ---------------------------------------------------------------------------
// `0x10016D90` cache insert, `0x10016F20` game-table update and `0x1000A320`
// rebase.
// ---------------------------------------------------------------------------

/// Retail `0x10016D90`: clear entries with the same `(object, index)` pair and
/// append a 48-byte cache entry at the ring cursor, copying the current
/// mirror timestamp into `+32`.  `payload` is the 24 bytes read from the game
/// object at `+20`/`+36` (entry `+8..+32`).
pub fn insert_cache_entry(object: u32, index: u32, payload: &[u8; 24]) -> bool {
    let mut tables = lock_tables();
    insert_cache_entry_locked(&mut tables, object, index, payload)
}

fn insert_cache_entry_locked(
    tables: &mut VehicleTables,
    object: u32,
    index: u32,
    payload: &[u8; 24],
) -> bool {
    if object == 0 || index >= 64 {
        return false;
    }
    for i in 0..CACHE_1024_COUNT {
        let off = i * CACHE_1024_STRIDE;
        if rd_u32(&tables.cache_1024, off).unwrap_or(0) == object
            && rd_u32(&tables.cache_1024, off + 4).unwrap_or(0) == index
        {
            let _ = wr_u32(&mut tables.cache_1024, off, 0);
        }
    }
    let cursor = tables.cache_cursor & 0x3FF;
    tables.cache_cursor = (cursor + 1) & 0x3FF;
    let off = cursor * CACHE_1024_STRIDE;
    zero_range(&mut tables.cache_1024, off, CACHE_1024_STRIDE);
    let _ = wr_u32(&mut tables.cache_1024, off, object);
    let _ = wr_u32(&mut tables.cache_1024, off + 4, index);
    if let Some(dst) = tables.cache_1024.get_mut(off + 8..off + 32) {
        dst.copy_from_slice(payload);
    }
    let stamp = rd_i64(
        &tables.mirror_64,
        index as usize * MIRROR_64_STRIDE + MIRROR_64_STAMP,
    )
    .unwrap_or(0);
    let _ = wr_i64(&mut tables.cache_1024, off + 32, stamp);
    true
}

fn read_game_f32<R: FnMut(usize, &mut [u8]) -> bool>(read_game: &mut R, va: usize) -> Option<f32> {
    let mut bytes = [0u8; 4];
    if !read_game(va, &mut bytes) {
        return None;
    }
    Some(f32::from_le_bytes(bytes))
}

/// Retail `0x10016F20`: scan the 1024x48 cache for `object`, drop entries whose
/// second stamp is `<= timestamp` or whose 20-byte key no longer matches the
/// game object, and interpolate the two 3-float game rows at `0x867514` /
/// `0x867520` (game VAs) into the 24-byte destination at `0x867520`.
///
/// `read_game`/`write_game` take a game VA and a byte buffer so this stays
/// testable on the host; the x86 hook supplies guarded game-memory closures.
pub fn cache_scan_16f20<R, W>(
    object: u32,
    max_index: u32,
    timestamp: i64,
    read_game: R,
    write_game: W,
) where
    R: FnMut(usize, &mut [u8]) -> bool,
    W: FnMut(usize, &[u8]) -> bool,
{
    let mut tables = lock_tables();
    cache_scan_16f20_locked(
        &mut tables,
        object,
        max_index,
        timestamp,
        read_game,
        write_game,
    );
}

fn cache_scan_16f20_locked<R, W>(
    tables: &mut VehicleTables,
    object: u32,
    max_index: u32,
    timestamp: i64,
    mut read_game: R,
    mut write_game: W,
) where
    R: FnMut(usize, &mut [u8]) -> bool,
    W: FnMut(usize, &[u8]) -> bool,
{
    if object == 0 || max_index > 0x200 {
        return;
    }
    const GAME_ROW_A: usize = 0x867_520;
    const GAME_ROW_B: usize = 0x867_514;
    for i in 0..CACHE_1024_COUNT {
        let off = i * CACHE_1024_STRIDE;
        let active = rd_u32(&tables.cache_1024, off).unwrap_or(0);
        if active == 0 {
            continue;
        }
        let stamp_b = rd_i64(&tables.cache_1024, off + 40).unwrap_or(0);
        if stamp_b <= 0 {
            continue;
        }
        if stamp_b <= timestamp {
            let _ = wr_u32(&mut tables.cache_1024, off, 0);
            continue;
        }
        if active != object {
            continue;
        }
        let index = rd_u32(&tables.cache_1024, off + 4).unwrap_or(0);
        if index >= max_index {
            continue;
        }
        let key_va = object as usize + 24 * index as usize + 20;
        let mut key = [0u8; 20];
        if !read_game(key_va, &mut key) {
            continue;
        }
        let matches = tables
            .cache_1024
            .get(off + 8..off + 28)
            .map(|entry_key| entry_key == key)
            .unwrap_or(false);
        if !matches {
            let _ = wr_u32(&mut tables.cache_1024, off, 0);
            continue;
        }
        let stamp_a = rd_i64(&tables.cache_1024, off + 32).unwrap_or(0);
        let alpha = if stamp_b <= stamp_a || timestamp <= stamp_a {
            0.0f64
        } else {
            (timestamp.wrapping_sub(stamp_a) as f64) / (stamp_b.wrapping_sub(stamp_a) as f64)
        };
        let base = 48 * index as usize;
        let row_a = GAME_ROW_A + base;
        let row_b = GAME_ROW_B + base;
        let mut out = [0u8; 24];
        let mut ok = true;
        for row in 0..2 {
            let a_va = if row == 0 { row_a } else { row_a + 12 };
            let b_va = if row == 0 { row_b } else { row_b - 12 };
            for c in 0..3 {
                let a = match read_game_f32(&mut read_game, a_va + 4 * c) {
                    Some(v) => v,
                    None => {
                        ok = false;
                        break;
                    }
                };
                let b = match read_game_f32(&mut read_game, b_va + 4 * c) {
                    Some(v) => v,
                    None => {
                        ok = false;
                        break;
                    }
                };
                if !a.is_finite() || !b.is_finite() {
                    ok = false;
                    break;
                }
                let value = ((a - b) as f64 * alpha + b as f64) as f32;
                if !value.is_finite() {
                    ok = false;
                    break;
                }
                out[(row * 3 + c) * 4..(row * 3 + c + 1) * 4].copy_from_slice(&value.to_le_bytes());
            }
            if !ok {
                break;
            }
        }
        if ok {
            let _ = write_game(row_a, &out);
        }
    }
}

/// Retail `0x1000A320` table rebase: shift the 64x32 mirror timestamps, the
/// 1024x48 cache stamps and the 600x184 history start/timestamps by
/// `timestamp - module_last - frequency/32`.
///
/// `module_last_timestamp` is the first active module slot's last main-ring
/// timestamp captured before the module rings were shifted (retail `v40/v42`).
/// Returns `true` when the tables were shifted.
pub fn on_rebase(timestamp: i64, frequency: i64, module_last_timestamp: Option<i64>) -> bool {
    let mut tables = lock_tables();
    on_rebase_locked(&mut tables, timestamp, frequency, module_last_timestamp)
}

fn on_rebase_locked(
    tables: &mut VehicleTables,
    timestamp: i64,
    frequency: i64,
    module_last_timestamp: Option<i64>,
) -> bool {
    if timestamp <= 0 || frequency <= 0 {
        return false;
    }
    let Some(last) = module_last_timestamp else {
        return false;
    };
    if last <= 0 {
        return false;
    }
    let v3 = frequency / 32;
    if v3 <= 0 {
        return false;
    }
    let delta = timestamp.wrapping_sub(last).wrapping_sub(v3);
    for j in 0..SOURCE_64_COUNT {
        let off = j * MIRROR_64_STRIDE + MIRROR_64_STAMP;
        let stamp = rd_i64(&tables.mirror_64, off).unwrap_or(0);
        if stamp > 0 {
            let _ = wr_i64(&mut tables.mirror_64, off, stamp.wrapping_add(delta));
        }
    }
    for i in 0..CACHE_1024_COUNT {
        let off = i * CACHE_1024_STRIDE;
        if rd_u32(&tables.cache_1024, off).unwrap_or(0) == 0 {
            continue;
        }
        for stamp_off in [off + CACHE_1024_KEY_A, off + CACHE_1024_KEY_B] {
            let stamp = rd_i64(&tables.cache_1024, stamp_off).unwrap_or(0);
            if stamp > 0 {
                let _ = wr_i64(&mut tables.cache_1024, stamp_off, stamp.wrapping_add(delta));
            }
        }
    }
    for i in 0..SOURCE_600_COUNT {
        let off = i * TABLE_600_STRIDE;
        if rd_u32(&tables.table_600, off + TABLE_600_OBJECT).unwrap_or(0) == 0 {
            continue;
        }
        let start = rd_i64(&tables.table_600, off + TABLE_600_START).unwrap_or(0);
        if start > 0 {
            let _ = wr_i64(
                &mut tables.table_600,
                off + TABLE_600_START,
                start.wrapping_add(delta),
            );
        }
        let count = rd_u32(&tables.table_600, off + TABLE_600_COUNT).unwrap_or(0) as usize;
        for slot in 0..count.min(TABLE_600_SLOTS) {
            let stamp_off = off + TABLE_600_TIMESTAMPS + 8 * slot;
            let stamp = rd_i64(&tables.table_600, stamp_off).unwrap_or(0);
            let _ = wr_i64(&mut tables.table_600, stamp_off, stamp.wrapping_add(delta));
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Tire-spray 600x184 table helpers (0x10016420 / 0x10016450 / 0x100164E0 /
// 0x100169B0).
// ---------------------------------------------------------------------------

/// `0x10016420`: map a game table pointer in `[0x87F76C, +0x12C00)` aligned to
/// 0x80 to a 600x184 entry index.
pub fn table_600_index_for_va(va: u32) -> Option<usize> {
    const SOURCE_BASE: u32 = 0x87_F76C;
    const SOURCE_SIZE: u32 = 0x12_C00;
    if va < SOURCE_BASE {
        return None;
    }
    let offset = va - SOURCE_BASE;
    if offset >= SOURCE_SIZE || (offset & 0x7F) != 0 {
        return None;
    }
    Some((offset >> 7) as usize)
}

/// `0x10016450`: zero the 184-byte entry addressed by a game table pointer.
pub fn clear_table_600_by_va(va: u32) -> bool {
    let Some(index) = table_600_index_for_va(va) else {
        return false;
    };
    let mut tables = lock_tables();
    zero_range(
        &mut tables.table_600,
        index * TABLE_600_STRIDE,
        TABLE_600_STRIDE,
    );
    true
}

/// `0x100164E0`: zero the entry and set its first dword to `first_dword`.
pub fn reset_table_600_by_va(va: u32, first_dword: u32) -> bool {
    let Some(index) = table_600_index_for_va(va) else {
        return false;
    };
    let mut tables = lock_tables();
    let off = index * TABLE_600_STRIDE;
    zero_range(&mut tables.table_600, off, TABLE_600_STRIDE);
    let _ = wr_u32(&mut tables.table_600, off + TABLE_600_OBJECT, first_dword);
    true
}

/// Copy one 184-byte 600x184 table entry for the tire-spray callbacks.
pub fn table_600_entry(index: usize) -> Option<[u8; TABLE_600_STRIDE]> {
    let tables = lock_tables();
    let off = index.checked_mul(TABLE_600_STRIDE)?;
    let slice = tables
        .table_600
        .get(off..off.checked_add(TABLE_600_STRIDE)?)?;
    let mut out = [0u8; TABLE_600_STRIDE];
    out.copy_from_slice(slice);
    Some(out)
}

/// `0x100169B0`: sample the 3-float position at `timestamp` from a 600x184
/// entry's 8-slot history.  Returns `None` when the entry count is invalid or
/// the timestamp interval cannot be located.
pub fn table_600_sample(index: usize, timestamp: i64) -> Option<[f32; 3]> {
    let tables = lock_tables();
    let off = index.checked_mul(TABLE_600_STRIDE)?;
    let count = rd_u32(&tables.table_600, off + TABLE_600_COUNT)? as usize;
    if count == 0 || count > TABLE_600_SLOTS {
        return None;
    }
    let mut timestamps = [0u64; TABLE_600_SLOTS];
    for (i, ts) in timestamps.iter_mut().enumerate().take(count) {
        *ts = rd_i64(&tables.table_600, off + TABLE_600_TIMESTAMPS + 8 * i)? as u64;
    }
    let interval = PoseHistory::locate_interval(&timestamps, count, timestamp)?;
    let lo = off + TABLE_600_POSES + 12 * interval.lo as usize;
    let hi = off + TABLE_600_POSES + 12 * interval.hi as usize;
    let mut out = [0.0f32; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        let a = rd_f32(&tables.table_600, lo + 4 * i)?;
        let b = rd_f32(&tables.table_600, hi + 4 * i)?;
        let value = ((b as f64 - a as f64) * interval.alpha + a as f64) as f32;
        if !value.is_finite() {
            return None;
        }
        *slot = value;
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// Pure pose helpers.
// ---------------------------------------------------------------------------

fn valid_110f0(history: &PoseHistory) -> bool {
    if history.initialized == 0 {
        return false;
    }
    let count = history.pose_count;
    if count == 0 || count > 8 {
        return false;
    }
    if count >= 2 {
        return true;
    }
    history.reserved_104[32] != 0
        && i32::from_le_bytes([
            history.reserved_104[28],
            history.reserved_104[29],
            history.reserved_104[30],
            history.reserved_104[31],
        ]) > 0
}

fn basis_of(pose: &Pose12) -> [[f32; 3]; 3] {
    [
        [pose.0[3], pose.0[4], pose.0[5]],
        [pose.0[6], pose.0[7], pose.0[8]],
        [pose.0[9], pose.0[10], pose.0[11]],
    ]
}

fn orthonormal_basis(pose: &Pose12) -> bool {
    let b = basis_of(pose);
    for i in 0..3 {
        for j in 0..3 {
            let dot = b[i][0] * b[j][0] + b[i][1] * b[j][1] + b[i][2] * b[j][2];
            let target = if i == j { 1.0f32 } else { 0.0f32 };
            if ((dot - target) as f64).abs() > 0.002 {
                return false;
            }
        }
    }
    true
}

fn determinant(b: &[[f32; 3]; 3]) -> f64 {
    let m0 = b[0][0] as f64;
    let m1 = b[0][1] as f64;
    let m2 = b[0][2] as f64;
    let m3 = b[1][0] as f64;
    let m4 = b[1][1] as f64;
    let m5 = b[1][2] as f64;
    let m6 = b[2][0] as f64;
    let m7 = b[2][1] as f64;
    let m8 = b[2][2] as f64;
    m0 * (m8 * m4 - m7 * m5) - (m8 * m3 - m6 * m5) * m1 + m2 * (m7 * m3 - m6 * m4)
}

/// Cofactor inverse of a row-major 3x3 matrix, matching the double-precision
/// arithmetic of `0x10011130`.
fn inverse_basis(b: &[[f32; 3]; 3], det: f64) -> [[f64; 3]; 3] {
    let m0 = b[0][0] as f64;
    let m1 = b[0][1] as f64;
    let m2 = b[0][2] as f64;
    let m3 = b[1][0] as f64;
    let m4 = b[1][1] as f64;
    let m5 = b[1][2] as f64;
    let m6 = b[2][0] as f64;
    let m7 = b[2][1] as f64;
    let m8 = b[2][2] as f64;
    [
        [
            (m8 * m4 - m7 * m5) / det,
            (m7 * m2 - m8 * m1) / det,
            (m5 * m1 - m4 * m2) / det,
        ],
        [
            (m6 * m5 - m8 * m3) / det,
            (m8 * m0 - m6 * m2) / det,
            (m3 * m2 - m5 * m0) / det,
        ],
        [
            (m7 * m3 - m6 * m4) / det,
            (m6 * m1 - m7 * m0) / det,
            (m4 * m0 - m3 * m1) / det,
        ],
    ]
}

/// Transform `poses_a[index]` into the frame of `poses_b[index]` using the
/// latter's inverse basis (the double-precision block of `0x10011130`).
fn relative_pose(index: usize, history: &PoseHistory) -> Option<Pose12> {
    let a = Pose12(history.poses_a[index]);
    let b = Pose12(history.poses_b[index]);
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    if !orthonormal_basis(&b) {
        return None;
    }
    let bm = basis_of(&b);
    let det = determinant(&bm);
    if !det.is_finite() || det.abs() < 0.99 || det.abs() > 1.01 {
        return None;
    }
    let inv = inverse_basis(&bm, det);
    let mut out = [0.0f32; 12];
    // Position delta = A.position - B.position, then row-vector * inv.
    for c in 0..3 {
        let dx = a.0[0] as f64 - b.0[0] as f64;
        let dy = a.0[1] as f64 - b.0[1] as f64;
        let dz = a.0[2] as f64 - b.0[2] as f64;
        out[c] = (dx * inv[0][c] + dy * inv[1][c] + dz * inv[2][c]) as f32;
    }
    // Basis = A.basis * inv(B.basis), row-major.
    for r in 0..3 {
        for c in 0..3 {
            let v = a.0[3 + 3 * r] as f64 * inv[0][c]
                + a.0[4 + 3 * r] as f64 * inv[1][c]
                + a.0[5 + 3 * r] as f64 * inv[2][c];
            out[3 + 3 * r + c] = v as f32;
        }
    }
    Some(Pose12(out))
}

fn compose_11130(module_pose: &Pose12, local_pose: &Pose12) -> Pose12 {
    let m = basis_of(module_pose);
    let l = basis_of(local_pose);
    let mut out = [0.0f32; 12];
    for c in 0..3 {
        let v = module_pose.0[c] as f64
            + local_pose.0[0] as f64 * m[0][c] as f64
            + local_pose.0[1] as f64 * m[1][c] as f64
            + local_pose.0[2] as f64 * m[2][c] as f64;
        out[c] = v as f32;
    }
    for r in 0..3 {
        for c in 0..3 {
            let v = l[r][0] as f64 * m[0][c] as f64
                + l[r][1] as f64 * m[1][c] as f64
                + l[r][2] as f64 * m[2][c] as f64;
            out[3 + 3 * r + c] = v as f32;
        }
    }
    Pose12(out)
}

// ---------------------------------------------------------------------------
// Snapshot math helpers (`0x100153A0`, `0x10015900`).
// ---------------------------------------------------------------------------

fn snapshot_f32(snapshot: &[u8; snapshot_offsets::SIZE], off: usize) -> Option<f32> {
    let bytes: [u8; 4] = snapshot.get(off..off.checked_add(4)?)?.try_into().ok()?;
    Some(f32::from_le_bytes(bytes))
}

/// Retail `0x100153A0`: combine the source pose `a1` and module pose `a2`
/// into the snapshot's `+112` pose.
///
/// The basis is `inv(a1.basis) * a2.basis` (row-major) and the position is
/// `a2.position - a1.position * out_basis`, both computed with double
/// intermediates as in the retail function.
pub fn transform_153a0(a1: &Pose12, a2: &Pose12) -> Option<Pose12> {
    if !a1.is_finite() || !a2.is_finite() {
        return None;
    }
    let b = basis_of(a1);
    let det = determinant(&b);
    if !det.is_finite() || det.abs() < 1.0e-6 {
        return None;
    }
    let inv = inverse_basis(&b, det);
    let a2b = basis_of(a2);
    let mut out_basis = [[0.0f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out_basis[r][c] = inv[r][0] * a2b[0][c] as f64
                + inv[r][1] * a2b[1][c] as f64
                + inv[r][2] * a2b[2][c] as f64;
        }
    }
    let mut out = [0.0f32; 12];
    for c in 0..3 {
        let v = a2.0[c] as f64
            - a1.0[0] as f64 * out_basis[0][c]
            - a1.0[1] as f64 * out_basis[1][c]
            - a1.0[2] as f64 * out_basis[2][c];
        out[c] = v as f32;
    }
    for r in 0..3 {
        for c in 0..3 {
            out[3 + 3 * r + c] = out_basis[r][c] as f32;
        }
    }
    let pose = Pose12(out);
    if pose.is_finite() {
        Some(pose)
    } else {
        None
    }
}

/// Retail `0x10015900`: transform a 3-float input position and a 3x3 input
/// matrix through the module snapshot.
///
/// * input position: `pose_pos`
/// * input matrix: `matrix` (3 rows of 3 floats, row-major)
/// * snapshot: source position at `+16`, module position at `+64`, matrix at
///   `+124` (the basis of `TRANSFORM_POSE` at `+112`)
///
/// Output position = `module_pos + (pose_pos - source_pos) * M`; output basis
/// = `matrix * M`.
pub fn transform_15900(
    matrix: &[f32; 9],
    pose_pos: [f32; 3],
    snapshot: &[u8; snapshot_offsets::SIZE],
) -> Option<Pose12> {
    let mut source = [0.0f32; 3];
    let mut module = [0.0f32; 3];
    let mut m = [0.0f32; 9];
    for i in 0..3 {
        source[i] = snapshot_f32(snapshot, snapshot_offsets::SOURCE_POSE + 4 * i)?;
        module[i] = snapshot_f32(snapshot, snapshot_offsets::MODULE_POSE + 4 * i)?;
    }
    for i in 0..9 {
        m[i] = snapshot_f32(snapshot, snapshot_offsets::TRANSFORM_POSE + 12 + 4 * i)?;
    }
    if !pose_pos.iter().all(|v| v.is_finite())
        || !source.iter().all(|v| v.is_finite())
        || !module.iter().all(|v| v.is_finite())
        || !m.iter().all(|v| v.is_finite())
    {
        return None;
    }
    let delta = [
        pose_pos[0] as f64 - source[0] as f64,
        pose_pos[1] as f64 - source[1] as f64,
        pose_pos[2] as f64 - source[2] as f64,
    ];
    let mut out = [0.0f32; 12];
    for c in 0..3 {
        let v = module[c] as f64
            + delta[0] * m[c] as f64
            + delta[1] * m[3 + c] as f64
            + delta[2] * m[6 + c] as f64;
        out[c] = v as f32;
    }
    for r in 0..3 {
        for c in 0..3 {
            let v = matrix[3 * r] as f64 * m[c] as f64
                + matrix[3 * r + 1] as f64 * m[3 + c] as f64
                + matrix[3 * r + 2] as f64 * m[6 + c] as f64;
            out[3 + 3 * r + c] = v as f32;
        }
    }
    let pose = Pose12(out);
    if pose.is_finite() {
        Some(pose)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 0x10011130: types 1/2/7/24.
// ---------------------------------------------------------------------------

/// Retail `0x10011130`.
///
/// * `history` is the selected instance/module `PoseHistory` (`a1`).
/// * `module` is the module history found by `0x1000B780(history.field4)`.
/// * `tick_interval` is the value returned by `0x10010740` (callers can use
///   [`crate::pose::tick_interval`]).
/// * Returns the reconstructed pose and the interpolation alpha written to
///   `a5`.
///
/// The `0x10010330` module lookup at `target_ts` is implemented through
/// [`PoseHistory::query_pose_window`] with `(target_ts + tick, tick)`, which
/// queries at `target_ts`.
pub fn interpolate_11130(
    history: &PoseHistory,
    module: &PoseHistory,
    pose_type: u32,
    target_ts: i64,
    tick_interval: i64,
    vehicle_local_interpolation: bool,
) -> Option<(Pose12, f64)> {
    if !vehicle_local_interpolation
        || history.initialized == 0
        || history.ready == 0
        || !matches!(pose_type, 1 | 2 | 7 | 24)
        || history.field4 == 0
    {
        return None;
    }
    if module.object != history.field4 || !valid_110f0(module) {
        return None;
    }
    let count = history.pose_count as usize;
    if count == 0 || count > 8 {
        return None;
    }
    let history_interval = PoseHistory::locate_interval(&history.timestamps, count, target_ts)?;
    let (indices, alpha) = if pose_type == 24 && count > 1 && module.pose_count > 1 {
        let module_count = module.pose_count as usize;
        if module_count == 0 || module_count > 8 {
            return None;
        }
        let module_interval =
            PoseHistory::locate_interval(&module.timestamps, module_count, target_ts)?;
        let mut mapped = [0usize; 2];
        for (slot, &module_index) in [module_interval.lo, module_interval.hi].iter().enumerate() {
            let ts = *module.timestamps.get(module_index as usize)?;
            let iv = PoseHistory::locate_interval(&history.timestamps, count, ts as i64)?;
            if !iv.at_start && !iv.at_end {
                if *history.timestamps.get(iv.hi as usize)? != ts {
                    return None;
                }
            }
            mapped[slot] = iv.hi as usize;
        }
        (mapped, module_interval.alpha)
    } else {
        (
            [history_interval.lo as usize, history_interval.hi as usize],
            history_interval.alpha,
        )
    };

    let mut endpoints = [Pose12::default(); 2];
    for (slot, &index) in indices.iter().enumerate() {
        if index >= 8 || history.b_valid.get(index).copied().unwrap_or(0) == 0 {
            return None;
        }
        endpoints[slot] = relative_pose(index, history)?;
    }
    let local_pose = if indices[0] == indices[1] {
        endpoints[0]
    } else {
        Pose12::interpolate(&endpoints[1], &endpoints[0], alpha)
    };

    let module_window =
        module.query_pose_window(target_ts.wrapping_add(tick_interval), tick_interval)?;
    let mut out = compose_11130(&module_window.pose, &local_pose);
    if !out.is_finite() {
        return None;
    }
    if pose_type == 7 || pose_type == 24 {
        let older = Pose12(*history.poses_a.get(indices[0])?);
        let newer = Pose12(*history.poses_a.get(indices[1])?);
        let history_pose = Pose12::interpolate(&newer, &older, alpha);
        out.0[3..12].copy_from_slice(&history_pose.0[3..12]);
        if !out.is_finite() {
            return None;
        }
    }
    Some((out, alpha))
}

// ---------------------------------------------------------------------------
// 0x10010790: types 4/6.
// ---------------------------------------------------------------------------

fn history_pose_at(history: &PoseHistory, timestamp: i64, count: usize) -> Option<Pose12> {
    let iv = PoseHistory::locate_interval(&history.timestamps, count, timestamp)?;
    if iv.lo == iv.hi {
        Some(Pose12(*history.poses_a.get(iv.lo as usize)?))
    } else {
        let older = Pose12(*history.poses_a.get(iv.lo as usize)?);
        let newer = Pose12(*history.poses_a.get(iv.hi as usize)?);
        Some(Pose12::interpolate(&newer, &older, iv.alpha))
    }
}

fn history_position_at(history: &PoseHistory, timestamp: i64, count: usize) -> Option<[f32; 3]> {
    let iv = PoseHistory::locate_interval(&history.timestamps, count, timestamp)?;
    let older = history.poses_a.get(iv.lo as usize)?;
    let newer = history.poses_a.get(iv.hi as usize)?;
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let lo = older[i] as f64;
        let hi = newer[i] as f64;
        out[i] = ((hi - lo) * iv.alpha + lo) as f32;
    }
    Some(out)
}

/// Retail `0x10010790`: type 4/6 vehicle pose interpolation with the module
/// main ring and, when available, the module V2 position overlay.
///
/// `frequency` supplies the `frequency / 32` tolerance used when the target
/// lies past the module's last timestamp.  Returns the pose and the module
/// main-ring alpha written to `a5`.
pub fn interpolate_10790(
    history: &PoseHistory,
    module: &PoseHistory,
    pose_type: u32,
    target_ts: i64,
    frequency: i64,
    vehicle_local_interpolation: bool,
) -> Option<(Pose12, f64)> {
    if !vehicle_local_interpolation
        || !matches!(pose_type, 4 | 6)
        || history.field4 == 0
        || module.object != history.field4
        || module.initialized == 0
    {
        return None;
    }
    let module_count = module.pose_count as usize;
    if !(2..=8).contains(&module_count) {
        return None;
    }
    let module_first = *module.timestamps.first()? as i64;
    if target_ts < module_first {
        return None;
    }
    let module_last = *module.timestamps.get(module_count - 1)? as i64;
    if target_ts > module_last {
        let history_count = history.pose_count as usize;
        if history_count == 0 || history_count > 8 {
            return None;
        }
        let history_last = *history.timestamps.get(history_count - 1)? as i64;
        let tolerance = frequency / 32;
        if history_last.wrapping_sub(module_last) > tolerance {
            return None;
        }
    }

    let module_interval =
        PoseHistory::locate_interval(&module.timestamps, module_count, target_ts)?;
    let history_count = history.pose_count as usize;
    if history_count == 0 || history_count > 8 {
        return None;
    }
    let history_first = *history.timestamps.first()? as i64;
    let history_last = *history.timestamps.get(history_count - 1)? as i64;

    let mut endpoints = [Pose12::default(); 2];
    for (slot, module_index) in [module_interval.lo, module_interval.hi].iter().enumerate() {
        let ts = *module.timestamps.get(*module_index as usize)? as i64;
        if ts < history_first || ts > history_last {
            return None;
        }
        endpoints[slot] = history_pose_at(history, ts, history_count)?;
    }
    let mut pose = if module_interval.lo == module_interval.hi {
        endpoints[0]
    } else {
        Pose12::interpolate(&endpoints[1], &endpoints[0], module_interval.alpha)
    };

    let v2_count = module.v2_count;
    let v2_delta = v2_count.wrapping_sub(2);
    if v2_delta <= 6 {
        let v2_count = v2_count as usize;
        let v2_interval = PoseHistory::locate_interval(&module.t2, v2_count, target_ts)?;
        let mut positions = [[0.0f32; 3]; 2];
        for (slot, module_index) in [v2_interval.lo, v2_interval.hi].iter().enumerate() {
            let ts = *module.t2.get(*module_index as usize)? as i64;
            if ts < history_first || ts > history_last {
                return None;
            }
            positions[slot] = history_position_at(history, ts, history_count)?;
        }
        for i in 0..3 {
            let lo = positions[0][i] as f64;
            let hi = positions[1][i] as f64;
            pose.0[i] = ((hi - lo) * v2_interval.alpha + lo) as f32;
        }
    }
    if !pose.is_finite() {
        return None;
    }
    Some((pose, module_interval.alpha))
}

// ---------------------------------------------------------------------------
// 0x10010E00: types 3..6 extrapolation.
// ---------------------------------------------------------------------------

/// Sample the module's V2 ring if it has 2..=8 entries and a matching
/// interval; otherwise fall back to the module main ring.  Only the position
/// (`0..3`) is read.  Mirrors the sampling block inside `0x10010E00`.
fn module_position_at(module: &PoseHistory, timestamp: i64) -> Option<[f32; 3]> {
    let v2_count = module.v2_count as usize;
    if (2..=8).contains(&v2_count) {
        if let Some(iv) = PoseHistory::locate_interval(&module.t2, v2_count, timestamp) {
            let lo = *module.v2.get(iv.lo as usize)?;
            let hi = *module.v2.get(iv.hi as usize)?;
            let mut out = [0.0f32; 3];
            for i in 0..3 {
                out[i] = ((hi[i] as f64 - lo[i] as f64) * iv.alpha + lo[i] as f64) as f32;
            }
            return Some(out);
        }
    }
    let count = module.pose_count as usize;
    if count == 0 || count > 8 {
        return None;
    }
    let iv = PoseHistory::locate_interval(&module.timestamps, count, timestamp)?;
    let lo = module.poses_a.get(iv.lo as usize)?;
    let hi = module.poses_a.get(iv.hi as usize)?;
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = ((hi[i] as f64 - lo[i] as f64) * iv.alpha + lo[i] as f64) as f32;
    }
    Some(out)
}

/// Retail `0x10010E00`: extrapolate types 3..6 by adding the module-position
/// delta between the history's first timestamp and `target_ts` to `pose`'s
/// position.  Only the position is modified; the basis is left untouched.
///
/// Retail only proceeds when `target_ts < history.timestamps[0]`; the caller
/// passes the already-selected module history (`history.field4`).
pub fn extrapolate_10e00(
    history: &PoseHistory,
    module: &PoseHistory,
    pose_type: u32,
    target_ts: i64,
    pose: &mut Pose12,
    vehicle_local_interpolation: bool,
) -> bool {
    if !vehicle_local_interpolation
        || !matches!(pose_type, 3 | 4 | 5 | 6)
        || history.ready == 0
        || history.field4 == 0
        || history.pose_count == 0
        || module.object != history.field4
        || module.initialized == 0
    {
        return false;
    }
    let first_ts = match history.timestamps.first() {
        Some(&ts) => ts as i64,
        None => return false,
    };
    if target_ts >= first_ts {
        return false;
    }

    let first_sample = if history.b_valid.first().copied().unwrap_or(0) != 0 {
        let p = match history.poses_b.first() {
            Some(p) => *p,
            None => return false,
        };
        [p[0], p[1], p[2]]
    } else {
        match module_position_at(module, first_ts) {
            Some(p) => p,
            None => return false,
        }
    };
    if !first_sample.iter().all(|v| v.is_finite()) {
        return false;
    }
    let target_sample = match module_position_at(module, target_ts) {
        Some(p) => p,
        None => return false,
    };
    if !target_sample.iter().all(|v| v.is_finite()) {
        return false;
    }
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let value = pose.0[i] as f64 + target_sample[i] as f64 - first_sample[i] as f64;
        let value = value as f32;
        if !value.is_finite() {
            return false;
        }
        out[i] = value;
    }
    pose.0[0..3].copy_from_slice(&out);
    true
}

// ---------------------------------------------------------------------------
// 0x10012640: vehicle/camera orientation rebuild.
// ---------------------------------------------------------------------------

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn allowed_12640_type(pose_type: u32) -> bool {
    matches!(
        pose_type,
        3 | 4 | 5 | 6 | 7 | 8 | 9 | 11 | 12 | 13 | 14 | 16 | 17 | 18 | 23 | 24
    )
}

/// Retail `0x10012640`: rebuild the basis of `pose` from the module reference
/// position, the history scalar-2 angle ring and the current position.
///
/// * `pose_type == 23` takes the reference position from
///   `history.effective_pos` (requires `effective_pos_valid`); all other
///   types require `module` with `module.object == history.field8`.
/// * `frequency` is used for the type-23 tick `3 * (frequency / 128)`; other
///   types use [`crate::pose::tick_interval`] and the module is queried at
///   `target_ts - tick`.
/// * Only the basis (`pose[3..12]`) is replaced; the position is preserved.
///
/// Returns `false` on any gate, non-finite, normalization or branch failure
/// (including the `|delta.y| > 0.99` fallback when the fallback row is
/// parallel to the delta).
pub fn reconstruct_orientation_12640(
    history: &PoseHistory,
    module: Option<&PoseHistory>,
    pose_type: u32,
    target_ts: i64,
    pose: &mut Pose12,
    frequency: i64,
    vehicle_local_interpolation: bool,
    gameplay_mode_2: bool,
) -> bool {
    if history.initialized == 0
        || history.ready == 0
        || history.field8 == 0
        || !vehicle_local_interpolation
        || !allowed_12640_type(pose_type)
    {
        return false;
    }

    let tick = if pose_type == 23 {
        3 * (frequency / 128)
    } else {
        crate::pose::tick_interval(frequency, vehicle_local_interpolation, gameplay_mode_2)
    };

    let reference_position: [f32; 3] = if pose_type == 23 {
        if history.effective_pos_valid == 0 {
            return false;
        }
        history.effective_pos
    } else {
        let Some(module) = module else {
            return false;
        };
        if module.object != history.field8 || !valid_110f0(module) {
            return false;
        }
        match module.query_pose_window(target_ts, tick) {
            Some(window) => window.pose.position(),
            None => return false,
        }
    };

    // Angle: scalar-2 ring at target - tick.  A failure is fatal except for
    // type 9, which keeps angle 0.
    let mut angle = 0.0f64;
    let count = history.pose_count as usize;
    if count != 0 && count <= 8 {
        if let Some(iv) =
            PoseHistory::locate_interval(&history.timestamps, count, target_ts.wrapping_sub(tick))
        {
            let lo_valid = history
                .scalar2_valid
                .get(iv.lo as usize)
                .copied()
                .unwrap_or(0)
                != 0;
            let hi_valid = history
                .scalar2_valid
                .get(iv.hi as usize)
                .copied()
                .unwrap_or(0)
                != 0;
            if lo_valid && hi_valid {
                let lo = f32::from_bits(history.scalar2.get(iv.lo as usize).copied().unwrap_or(0));
                let hi = f32::from_bits(history.scalar2.get(iv.hi as usize).copied().unwrap_or(0));
                if lo.is_finite()
                    && hi.is_finite()
                    && (lo as f64).abs() < 100_000.0
                    && (hi as f64).abs() < 100_000.0
                {
                    angle = ((hi as f64 - lo as f64) % 1.0) * iv.alpha + lo as f64;
                } else if pose_type != 9 {
                    return false;
                }
            } else if pose_type != 9 {
                return false;
            }
        } else if pose_type != 9 {
            return false;
        }
    } else if pose_type != 9 {
        return false;
    }

    if !pose.0[0..3].iter().all(|v| v.is_finite())
        || !reference_position.iter().all(|v| v.is_finite())
    {
        return false;
    }
    let mut delta = [0.0f32; 3];
    for i in 0..3 {
        delta[i] = reference_position[i] - pose.0[i];
    }
    if !Pose12::normalize3(&mut delta) {
        return false;
    }

    let fallback = if delta[1].abs() <= 0.99f32 {
        [0.0f32, 1.0, 0.0]
    } else {
        [pose.0[6], pose.0[7], pose.0[8]]
    };
    let mut axis0 = cross(fallback, delta);
    if !Pose12::normalize3(&mut axis0) {
        return false;
    }
    let mut axis1 = cross(delta, axis0);
    if !Pose12::normalize3(&mut axis1) {
        return false;
    }
    if !axis0
        .iter()
        .chain(axis1.iter())
        .chain(delta.iter())
        .all(|v| v.is_finite())
    {
        return false;
    }

    // The retail code multiplies the turn fraction by this exact double
    // (0x1007D7E0), then calls the CRT sin/cos helpers.
    let angle_rad = angle * f64::from_bits(0x4019_21FB_2C75_6DAF);
    let sin = angle_rad.sin();
    let cos = angle_rad.cos();
    let mut basis = [0.0f32; 9];
    for i in 0..3 {
        basis[i] = axis0[i];
    }
    for i in 0..3 {
        let row1 = axis1[i] as f64 * cos - delta[i] as f64 * sin;
        let row2 = delta[i] as f64 * cos + axis1[i] as f64 * sin;
        basis[3 + i] = row1 as f32;
        basis[6 + i] = row2 as f32;
    }
    if !basis.iter().all(|v| v.is_finite()) {
        return false;
    }
    pose.0[3..12].copy_from_slice(&basis);
    true
}

// ---------------------------------------------------------------------------
// Host unit tests.
// ---------------------------------------------------------------------------

#[cfg(test)]
static GLOBAL_TABLES_TEST_LOCK: Mutex<()> = Mutex::new(());

/// Shared lock for every test that touches the global vehicle tables
/// (pose_runtime reset/init tests also reset these tables).
#[cfg(test)]
pub(crate) fn test_lock() -> MutexGuard<'static, ()> {
    GLOBAL_TABLES_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::{Pose12, PoseHistory};
    use std::cell::RefCell;
    use std::collections::HashMap;

    fn identity(x: f32, y: f32, z: f32) -> Pose12 {
        Pose12([x, y, z, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    }

    fn rotation_z(angle: f32, x: f32, y: f32, z: f32) -> Pose12 {
        let (s, c) = angle.sin_cos();
        Pose12([x, y, z, c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0])
    }

    fn base_history() -> PoseHistory {
        let mut h = PoseHistory::new();
        h.object = 0x100;
        h.field4 = 0x100;
        h.field8 = 0x200;
        h.initialized = 1;
        h.ready = 1;
        h
    }

    fn write_cache_entry(
        tables: &mut VehicleTables,
        index: usize,
        active: u32,
        stamp_a: i64,
        stamp_b: i64,
    ) {
        let off = index * CACHE_1024_STRIDE;
        wr_u32(&mut tables.cache_1024, off + CACHE_1024_ACTIVE, active);
        wr_i64(&mut tables.cache_1024, off + CACHE_1024_KEY_A, stamp_a);
        wr_i64(&mut tables.cache_1024, off + CACHE_1024_KEY_B, stamp_b);
    }

    fn write_source_64(tables: &mut VehicleTables, index: usize, gate: u32, content: &[u8; 24]) {
        let off = index * SOURCE_64_STRIDE;
        let src = tables
            .source_64
            .get_mut(off..off + SOURCE_64_STRIDE)
            .unwrap();
        src[0..24].copy_from_slice(content);
        src[SOURCE_64_GATE..SOURCE_64_GATE + 4].copy_from_slice(&gate.to_le_bytes());
    }

    fn write_source_600(
        tables: &mut VehicleTables,
        index: usize,
        active: u32,
        key: u32,
        position: [f32; 3],
    ) {
        let off = index * SOURCE_600_STRIDE;
        let src = tables
            .source_600
            .get_mut(off..off + SOURCE_600_STRIDE)
            .unwrap();
        src[0..4].copy_from_slice(&active.to_le_bytes());
        for (i, v) in position.iter().enumerate() {
            src[12 + 4 * i..16 + 4 * i].copy_from_slice(&v.to_le_bytes());
        }
        src[124..128].copy_from_slice(&key.to_le_bytes());
    }

    fn set_entry_object(tables: &mut VehicleTables, index: usize, object: u32) {
        let off = index * TABLE_600_STRIDE;
        wr_u32(&mut tables.table_600, off, object);
    }

    fn table600_count(tables: &VehicleTables, index: usize) -> u32 {
        rd_u32(
            &tables.table_600,
            index * TABLE_600_STRIDE + TABLE_600_COUNT,
        )
        .unwrap_or(0)
    }

    fn table600_stamp(tables: &VehicleTables, index: usize, slot: usize) -> i64 {
        rd_i64(
            &tables.table_600,
            index * TABLE_600_STRIDE + TABLE_600_TIMESTAMPS + 8 * slot,
        )
        .unwrap_or(0)
    }

    fn table600_pos(tables: &VehicleTables, index: usize, slot: usize) -> [f32; 3] {
        let off = index * TABLE_600_STRIDE + TABLE_600_POSES + 12 * slot;
        [
            rd_f32(&tables.table_600, off).unwrap_or(f32::NAN),
            rd_f32(&tables.table_600, off + 4).unwrap_or(f32::NAN),
            rd_f32(&tables.table_600, off + 8).unwrap_or(f32::NAN),
        ]
    }

    #[test]
    fn cache_1024_stamps_update_once_and_keep_earlier_a() {
        let mut t = VehicleTables::new();
        // Active, both stamps zero: both become 100.
        write_cache_entry(&mut t, 0, 1, 0, 0);
        // Active, A=50, B=0: A is kept, B=100.
        write_cache_entry(&mut t, 1, 1, 50, 0);
        // Active, A=150, B=0: A is outside (0,100], so A=100, B=100.
        write_cache_entry(&mut t, 2, 1, 150, 0);
        // Active with B already set: untouched.
        write_cache_entry(&mut t, 3, 1, 7, 8);
        // Inactive: untouched.
        write_cache_entry(&mut t, 4, 0, 0, 0);
        update_16bf0(&mut t, 100);
        assert_eq!(rd_i64(&t.cache_1024, 32).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 48 + 32).unwrap(), 50);
        assert_eq!(rd_i64(&t.cache_1024, 48 + 40).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 96 + 32).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 96 + 40).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 144 + 32).unwrap(), 7);
        assert_eq!(rd_i64(&t.cache_1024, 144 + 40).unwrap(), 8);
        assert_eq!(rd_i64(&t.cache_1024, 192 + 40).unwrap(), 0);
        // A second tick must not rewrite entries whose B is already non-zero.
        update_16bf0(&mut t, 200);
        assert_eq!(rd_i64(&t.cache_1024, 32).unwrap(), 100);
        assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 100);
    }

    #[test]
    fn mirror_64_copies_on_change_and_clears_stamp_when_gate_zero() {
        let mut t = VehicleTables::new();
        let content = [
            1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        ];
        write_source_64(&mut t, 3, 1, &content);
        update_16bf0(&mut t, 10);
        let mo = 3 * MIRROR_64_STRIDE;
        assert_eq!(&t.mirror_64[mo..mo + 24], &content);
        assert_eq!(rd_i64(&t.mirror_64, mo + 24).unwrap(), 10);

        // Same first 20 bytes, different tail bytes 20..24: no update.
        let mut changed_tail = content;
        changed_tail[22] = 99;
        write_source_64(&mut t, 3, 1, &changed_tail);
        update_16bf0(&mut t, 20);
        assert_eq!(&t.mirror_64[mo..mo + 24], &content);
        assert_eq!(rd_i64(&t.mirror_64, mo + 24).unwrap(), 10);

        // Change inside the first 20 bytes: copy 24 bytes and refresh stamp.
        let mut changed = content;
        changed[0] = 77;
        write_source_64(&mut t, 3, 1, &changed);
        update_16bf0(&mut t, 30);
        assert_eq!(&t.mirror_64[mo..mo + 24], &changed);
        assert_eq!(rd_i64(&t.mirror_64, mo + 24).unwrap(), 30);

        // Gate cleared: only the stamp is cleared, content is retained.
        write_source_64(&mut t, 3, 0, &changed);
        update_16bf0(&mut t, 40);
        assert_eq!(&t.mirror_64[mo..mo + 24], &changed);
        assert_eq!(rd_i64(&t.mirror_64, mo + 24).unwrap(), 0);
    }

    #[test]
    fn table_600_append_overwrite_reset_and_capacity() {
        let mut t = VehicleTables::new();
        set_entry_object(&mut t, 5, 0x55);
        write_source_600(&mut t, 5, 1, 0x55, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 10);
        assert_eq!(table600_count(&t, 5), 1);
        assert_eq!(table600_stamp(&t, 5, 0), 10);
        assert_eq!(table600_pos(&t, 5, 0), [1.0, 2.0, 3.0]);

        // Same timestamp overwrites the last pose without adding a slot.
        write_source_600(&mut t, 5, 1, 0x55, [4.0, 5.0, 6.0]);
        update_16670(&mut t, 10);
        assert_eq!(table600_count(&t, 5), 1);
        assert_eq!(table600_pos(&t, 5, 0), [4.0, 5.0, 6.0]);

        // Fill the 8 slots with timestamps 20..=90.
        for (i, ts) in (20..=90).step_by(10).enumerate() {
            write_source_600(&mut t, 5, 1, 0x55, [i as f32 + 10.0, 0.0, 0.0]);
            update_16670(&mut t, ts);
        }
        assert_eq!(table600_count(&t, 5), 8);
        assert_eq!(table600_stamp(&t, 5, 7), 90);

        // Out-of-order older timestamp resets count to 0 before appending.
        write_source_600(&mut t, 5, 1, 0x55, [7.0, 7.0, 7.0]);
        update_16670(&mut t, 5);
        assert_eq!(table600_count(&t, 5), 1);
        assert_eq!(table600_stamp(&t, 5, 0), 5);
        assert_eq!(table600_pos(&t, 5, 0), [7.0, 7.0, 7.0]);

        // Refill to 8 with 5..=12, then append 13: the oldest slot shifts out.
        for ts in 6..=12 {
            write_source_600(&mut t, 5, 1, 0x55, [ts as f32, 0.0, 0.0]);
            update_16670(&mut t, ts);
        }
        assert_eq!(table600_count(&t, 5), 8);
        assert_eq!(table600_stamp(&t, 5, 0), 5);
        assert_eq!(table600_stamp(&t, 5, 7), 12);
        write_source_600(&mut t, 5, 1, 0x55, [13.0, 0.0, 0.0]);
        update_16670(&mut t, 13);
        assert_eq!(table600_count(&t, 5), 8);
        assert_eq!(table600_stamp(&t, 5, 0), 6);
        assert_eq!(table600_stamp(&t, 5, 7), 13);
        assert_eq!(table600_pos(&t, 5, 0), [6.0, 0.0, 0.0]);
        assert_eq!(table600_pos(&t, 5, 7), [13.0, 0.0, 0.0]);
    }

    #[test]
    fn table_600_zeroes_on_bad_key_nonfinite_or_inactive_source() {
        let mut t = VehicleTables::new();
        set_entry_object(&mut t, 9, 0x99);
        write_source_600(&mut t, 9, 1, 0x99, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 10);
        assert_eq!(table600_count(&t, 9), 1);

        // Key mismatch zeroes the whole entry.
        write_source_600(&mut t, 9, 1, 0x98, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 20);
        assert_eq!(table600_count(&t, 9), 0);
        assert_eq!(table600_stamp(&t, 9, 0), 0);

        // Re-add (the zeroing above also cleared the object field, so the
        // game-side writer must restore it first), then make the source
        // position NaN: zeroed again.
        set_entry_object(&mut t, 9, 0x99);
        write_source_600(&mut t, 9, 1, 0x99, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 30);
        assert_eq!(table600_count(&t, 9), 1);
        write_source_600(&mut t, 9, 1, 0x99, [f32::NAN, 2.0, 3.0]);
        update_16670(&mut t, 40);
        assert_eq!(table600_count(&t, 9), 0);

        // Inactive source zeroes it as well.
        set_entry_object(&mut t, 9, 0x99);
        write_source_600(&mut t, 9, 1, 0x99, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 50);
        assert_eq!(table600_count(&t, 9), 1);
        write_source_600(&mut t, 9, 0, 0x99, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 60);
        assert_eq!(table600_count(&t, 9), 0);
    }

    #[test]
    fn on_sim_tick_and_reset_are_gated_and_clear_state() {
        // Serialize against any other global-table test (none currently, but
        // keep the static safe if more are added).
        let _guard = GLOBAL_TABLES_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        reset();
        {
            let mut t = lock_tables();
            write_cache_entry(&mut t, 0, 1, 0, 0);
            let content = [9u8; 24];
            write_source_64(&mut t, 0, 1, &content);
            set_entry_object(&mut t, 0, 0x42);
            write_source_600(&mut t, 0, 1, 0x42, [1.0, 2.0, 3.0]);
        }
        on_sim_tick(0, true, true, 1000);
        assert_eq!(rd_i64(&lock_tables().cache_1024, 40).unwrap(), 0);
        on_sim_tick(100, false, true, 1000);
        assert_eq!(rd_i64(&lock_tables().cache_1024, 40).unwrap(), 0);
        // 0x10016670 requires the independent tire-spray gate.
        on_sim_tick(100, true, false, 1000);
        {
            let t = lock_tables();
            assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 100);
            assert_eq!(rd_i64(&t.mirror_64, 24).unwrap(), 100);
            assert_eq!(table600_count(&t, 0), 0);
        }
        on_sim_tick(200, true, true, 1000);
        {
            let t = lock_tables();
            assert_eq!(table600_count(&t, 0), 1);
            assert_eq!(table600_stamp(&t, 0, 0), 200);
        }
        reset();
        {
            let t = lock_tables();
            assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 0);
            assert_eq!(rd_i64(&t.mirror_64, 24).unwrap(), 0);
            assert_eq!(table600_count(&t, 0), 0);
        }
    }

    #[test]
    fn tire_spray_table_600_va_helpers_and_sampling() {
        assert_eq!(table_600_index_for_va(0x87_F76C), Some(0));
        assert_eq!(table_600_index_for_va(0x87_F76C + 0x80), Some(1));
        assert_eq!(table_600_index_for_va(0x87_F76C + 0x12_B80), Some(599));
        assert_eq!(table_600_index_for_va(0x87_F76C + 4), None);
        assert_eq!(table_600_index_for_va(0x87_F76C + 0x12_C00), None);
        assert_eq!(table_600_index_for_va(0x87_F76B), None);

        let _guard = GLOBAL_TABLES_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        reset();
        {
            let mut t = lock_tables();
            let off = 0usize;
            wr_u32(&mut t.table_600, off, 0x77);
            wr_u32(&mut t.table_600, off + TABLE_600_COUNT, 2);
            wr_i64(&mut t.table_600, off + TABLE_600_START, 10);
            wr_i64(&mut t.table_600, off + TABLE_600_TIMESTAMPS, 10);
            wr_i64(&mut t.table_600, off + TABLE_600_TIMESTAMPS + 8, 20);
            for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
                wr_f32(&mut t.table_600, off + TABLE_600_POSES + 4 * i, *v);
            }
            for (i, v) in [5.0f32, 6.0, 7.0].iter().enumerate() {
                wr_f32(&mut t.table_600, off + TABLE_600_POSES + 12 + 4 * i, *v);
            }
        }
        assert_eq!(table_600_sample(0, 15), Some([3.0, 4.0, 5.0]));
        assert!(clear_table_600_by_va(0x87_F76C));
        assert_eq!(table_600_entry(0).unwrap()[0..4], [0, 0, 0, 0]);
        assert!(table_600_sample(0, 15).is_none());
        assert!(reset_table_600_by_va(0x87_F76C, 0xABCD));
        let entry = table_600_entry(0).unwrap();
        assert_eq!(u32::from_le_bytes(entry[0..4].try_into().unwrap()), 0xABCD);
        assert_eq!(
            u32::from_le_bytes(
                entry[TABLE_600_COUNT..TABLE_600_COUNT + 4]
                    .try_into()
                    .unwrap()
            ),
            0
        );
        reset();
    }

    fn two_pose_history() -> PoseHistory {
        let mut h = base_history();
        h.pose_count = 2;
        h.timestamps[0] = 1000;
        h.timestamps[1] = 2000;
        h.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        h.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        h.poses_b[0] = identity(0.0, 0.0, 0.0).0;
        h.poses_b[1] = identity(0.0, 0.0, 0.0).0;
        h.b_valid[0] = 1;
        h.b_valid[1] = 1;
        h
    }

    #[test]
    fn interp_11130_composes_relative_and_module_pose() {
        let history = two_pose_history();
        let mut module = base_history();
        module.pose_count = 2;
        module.timestamps[0] = 1000;
        module.timestamps[1] = 2000;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        let (pose, alpha) =
            interpolate_11130(&history, &module, 1, 1500, 100, true).expect("type 1");
        assert!((alpha - 0.5).abs() < 1e-9);
        // local = (5,0,0), module = (5,0,0) -> (10,0,0)
        assert!((pose.0[0] - 10.0).abs() < 1e-5);
        assert!(pose.0[1].abs() < 1e-5);
        assert!(pose.0[2].abs() < 1e-5);
        for i in 3..12 {
            let expected = if i == 3 || i == 7 || i == 11 {
                1.0
            } else {
                0.0
            };
            assert!((pose.0[i] - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn interp_11130_rejects_bad_basis_and_handles_type7_basis_override() {
        let mut history = two_pose_history();
        history.poses_a[1] = rotation_z(0.5, 10.0, 0.0, 0.0).0;
        let mut module = base_history();
        module.pose_count = 2;
        module.timestamps[0] = 1000;
        module.timestamps[1] = 2000;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        let (pose, alpha) =
            interpolate_11130(&history, &module, 7, 1500, 100, true).expect("type 7");
        let expected = Pose12::interpolate(
            &Pose12(history.poses_a[1]),
            &Pose12(history.poses_a[0]),
            alpha,
        );
        for i in 3..12 {
            assert!((pose.0[i] - expected.0[i]).abs() < 1e-5);
        }

        // Non-orthonormal B basis fails the 0.002 dot-product check.
        let mut bad = two_pose_history();
        bad.poses_b[1] = Pose12([0.0, 0.0, 0.0, 1.01, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).0;
        assert!(interpolate_11130(&bad, &module, 1, 1500, 100, true).is_none());
    }

    #[test]
    fn interp_10790_main_ring_and_v2_overlay() {
        let mut history = two_pose_history();
        let mut module = base_history();
        module.pose_count = 2;
        module.timestamps[0] = 1000;
        module.timestamps[1] = 2000;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(20.0, 0.0, 0.0).0;
        let (pose, alpha) =
            interpolate_10790(&history, &module, 4, 1500, 1000, true).expect("type 4");
        assert!((alpha - 0.5).abs() < 1e-9);
        // The output is the history pose at the module interval endpoints
        // (0 and 10), interpolated with the module alpha (0.5).
        assert!((pose.0[0] - 5.0).abs() < 1e-5);

        // Non-linear history: module main interval [1000, 2000] gives
        // history poses 0 and 100 -> 50; V2 [1200, 2000] gives history
        // positions 100 and 100 -> 100.
        history.pose_count = 3;
        history.timestamps[0] = 1000;
        history.timestamps[1] = 1200;
        history.timestamps[2] = 2000;
        history.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        history.poses_a[1] = identity(100.0, 0.0, 0.0).0;
        history.poses_a[2] = identity(100.0, 0.0, 0.0).0;
        module.pose_count = 2;
        module.timestamps[0] = 1000;
        module.timestamps[1] = 2000;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(100.0, 0.0, 0.0).0;
        module.v2_count = 2;
        module.t2[0] = 1200;
        module.t2[1] = 2000;
        module.v2[0] = [0.0, 0.0, 0.0];
        module.v2[1] = [0.0, 0.0, 0.0];
        let (pose, _) = interpolate_10790(&history, &module, 6, 1500, 1000, true).expect("type 6");
        assert!((pose.0[0] - 100.0).abs() < 1e-4);
        // Disable V2: falls back to the module main-ring pose (history
        // poses 0..100 at 1500, module alpha 0.5 -> 50).
        module.v2_count = 1;
        let (pose, _) =
            interpolate_10790(&history, &module, 6, 1500, 1000, true).expect("type 6 no V2");
        assert!((pose.0[0] - 50.0).abs() < 1e-4);
    }

    #[test]
    fn interp_10790_target_tolerance_and_bounds() {
        let history = two_pose_history();
        let mut module = base_history();
        module.pose_count = 2;
        module.timestamps[0] = 1000;
        module.timestamps[1] = 2000;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(20.0, 0.0, 0.0).0;
        // target past module last (2000): history last (2000) - 2000 = 0 <= freq/32.
        assert!(interpolate_10790(&history, &module, 4, 2500, 1000, true).is_some());
        // History last behind module last by more than freq/32: reject.
        let mut stale = two_pose_history();
        stale.timestamps[1] = 1900;
        assert!(interpolate_10790(&stale, &module, 4, 2500, 1000, true).is_none());
        // Target before module first timestamp: reject.
        assert!(interpolate_10790(&history, &module, 4, 999, 1000, true).is_none());
    }

    #[test]
    fn extrapolate_10e00_adds_module_delta() {
        let mut history = base_history();
        history.pose_count = 1;
        history.timestamps[0] = 1000;
        history.b_valid[0] = 1;
        history.poses_b[0] = identity(5.0, 0.0, 0.0).0;
        let mut module = base_history();
        module.object = history.field4;
        module.pose_count = 2;
        module.timestamps[0] = 500;
        module.timestamps[1] = 1500;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        let mut pose = identity(1.0, 2.0, 3.0);
        // target 900: module sample = 4, first sample = poses_b[0] = 5.
        assert!(extrapolate_10e00(
            &history, &module, 4, 900, &mut pose, true
        ));
        assert!((pose.0[0] - 0.0).abs() < 1e-5);
        assert!((pose.0[1] - 2.0).abs() < 1e-5);
        assert!((pose.0[2] - 3.0).abs() < 1e-5);
        // target >= history first timestamp: no extrapolation.
        let mut pose2 = identity(1.0, 2.0, 3.0);
        assert!(!extrapolate_10e00(
            &history, &module, 4, 1000, &mut pose2, true
        ));
        // Wrong type / disabled gate.
        assert!(!extrapolate_10e00(
            &history, &module, 2, 900, &mut pose2, true
        ));
        assert!(!extrapolate_10e00(
            &history, &module, 4, 900, &mut pose2, false
        ));
    }

    #[test]
    fn orientation_12640_builds_expected_basis() {
        let mut history = base_history();
        history.pose_count = 2;
        history.timestamps[0] = 1000;
        history.timestamps[1] = 2000;
        history.scalar2[0] = 0.0f32.to_bits();
        history.scalar2[1] = 0.25f32.to_bits();
        history.scalar2_valid[0] = 1;
        history.scalar2_valid[1] = 1;
        let mut module = base_history();
        module.object = history.field8;
        module.pose_count = 2;
        module.timestamps[0] = 500;
        module.timestamps[1] = 1500;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        let mut pose = identity(0.0, 0.0, 0.0);
        // tick = 100 (freq=6400, not vehicle-local? tick_interval: if
        // vehicle_local_interpolation=true and gameplay_mode_2=false ->
        // 6400/32 = 200; use frequency=3200 -> tick=100).
        assert!(reconstruct_orientation_12640(
            &history,
            Some(&module),
            3,
            1500,
            &mut pose,
            3200,
            true,
            false
        ));
        // module query at 1400 -> 9; delta = (1,0,0); angle turns = 0.25 *
        // alpha(0.4) = 0.1.
        let angle = 0.1f64 * f64::from_bits(0x4019_21FB_2C75_6DAF);
        let (s, c) = (angle.sin(), angle.cos());
        let expected = [0.0, 0.0, -1.0, -s, c, 0.0, c, s, 0.0];
        for i in 0..9 {
            assert!(
                (pose.0[3 + i] as f64 - expected[i]).abs() < 1e-5,
                "basis[{i}] = {} expected {}",
                pose.0[3 + i],
                expected[i]
            );
        }
        // Position untouched.
        assert_eq!(pose.0[0..3], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn orientation_12640_vertical_fallback_type23_and_failures() {
        let mut history = base_history();
        history.pose_count = 2;
        history.timestamps[0] = 1000;
        history.timestamps[1] = 2000;
        history.scalar2[0] = 0.0f32.to_bits();
        history.scalar2[1] = 0.0f32.to_bits();
        history.scalar2_valid[0] = 1;
        history.scalar2_valid[1] = 1;

        // Type 23: reference position comes from effective_pos; vertical
        // delta forces the pose row-1 fallback.
        history.effective_pos = [0.0, 5.0, 0.0];
        history.effective_pos_valid = 1;
        let mut pose = identity(0.0, 0.0, 0.0);
        // Make the fallback row (basis row 1) = (1,0,0) so it is not
        // parallel to the vertical delta.
        pose.0[6] = 1.0;
        pose.0[7] = 0.0;
        pose.0[8] = 0.0;
        assert!(reconstruct_orientation_12640(
            &history, None, 23, 1500, &mut pose, 3200, true, false
        ));
        // delta = (0,1,0), fallback = (1,0,0), angle 0:
        // row0 = (0,0,1), row1 = (1,0,0), row2 = (0,1,0).
        assert!(pose.0[3].abs() < 1e-5);
        assert!(pose.0[4].abs() < 1e-5);
        assert!((pose.0[5] - 1.0).abs() < 1e-5);
        assert!((pose.0[6] - 1.0).abs() < 1e-5);
        assert!(pose.0[9].abs() < 1e-5);
        assert!((pose.0[10] - 1.0).abs() < 1e-5);

        // Missing effective_pos_valid for type 23 fails.
        let mut pose2 = identity(0.0, 0.0, 0.0);
        history.effective_pos_valid = 0;
        assert!(!reconstruct_orientation_12640(
            &history, None, 23, 1500, &mut pose2, 3200, true, false
        ));

        // Type 9 with no scalar-2 data uses angle 0 and still succeeds.
        history.effective_pos_valid = 0;
        history.pose_count = 0;
        let mut module = base_history();
        module.object = history.field8;
        module.pose_count = 2;
        module.timestamps[0] = 500;
        module.timestamps[1] = 1500;
        module.poses_a[0] = identity(0.0, 0.0, 0.0).0;
        module.poses_a[1] = identity(10.0, 0.0, 0.0).0;
        let mut pose3 = identity(0.0, 0.0, 0.0);
        assert!(reconstruct_orientation_12640(
            &history,
            Some(&module),
            9,
            1500,
            &mut pose3,
            3200,
            true,
            false
        ));
        // delta = +x, angle 0: row1 = (0,1,0).
        assert!(pose3.0[6].abs() < 1e-5);
        assert!((pose3.0[7] - 1.0).abs() < 1e-5);

        // Type 3 with no scalar-2 data fails.
        let mut pose4 = identity(0.0, 0.0, 0.0);
        assert!(!reconstruct_orientation_12640(
            &history,
            Some(&module),
            3,
            1500,
            &mut pose4,
            3200,
            true,
            false
        ));

        // Non-finite input position fails cleanly.
        history.pose_count = 2;
        history.timestamps[0] = 1000;
        history.timestamps[1] = 2000;
        history.scalar2_valid[0] = 1;
        history.scalar2_valid[1] = 1;
        let mut bad = identity(f32::NAN, 0.0, 0.0);
        assert!(!reconstruct_orientation_12640(
            &history,
            Some(&module),
            3,
            1500,
            &mut bad,
            3200,
            true,
            false
        ));
    }

    #[test]
    fn orientation_12640_vertical_fallback_parallel_fails() {
        let mut history = base_history();
        history.pose_count = 2;
        history.timestamps[0] = 1000;
        history.timestamps[1] = 2000;
        history.scalar2[0] = 0.0f32.to_bits();
        history.scalar2[1] = 0.0f32.to_bits();
        history.scalar2_valid[0] = 1;
        history.scalar2_valid[1] = 1;
        history.effective_pos = [0.0, 5.0, 0.0];
        history.effective_pos_valid = 1;
        // Identity fallback row is (0,1,0), parallel to the vertical delta.
        let mut pose = identity(0.0, 0.0, 0.0);
        assert!(!reconstruct_orientation_12640(
            &history, None, 23, 1500, &mut pose, 3200, true, false
        ));
        // Identity basis must be untouched after a failed rebuild.
        assert_eq!(pose.0[3..12], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn transform_153a0_identity_and_inverse_rotation() {
        let a1 = identity(1.0, 2.0, 3.0);
        let a2 = identity(4.0, 5.0, 6.0);
        let out = transform_153a0(&a1, &a2).expect("identity transform");
        // inv(I) * I = I; a2.pos - a1.pos * I = (3,3,3).
        assert_eq!(out.0[0..3], [3.0, 3.0, 3.0]);
        assert_eq!(out.0[3..12], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);

        let rotated = rotation_z(0.7, 1.0, 2.0, 3.0);
        let out = transform_153a0(&rotated, &identity(4.0, 5.0, 6.0)).expect("rotation");
        // out_basis * rotated.basis must be identity.
        let ob = basis_of(&out);
        let rb = basis_of(&rotated);
        for r in 0..3 {
            for c in 0..3 {
                let dot = ob[r][0] * rb[0][c] + ob[r][1] * rb[1][c] + ob[r][2] * rb[2][c];
                let expected = if r == c { 1.0 } else { 0.0 };
                assert!((dot - expected).abs() < 1e-4, "r={r} c={c} dot={dot}");
            }
        }
        // Singular a1 basis is rejected.
        let mut singular = identity(0.0, 0.0, 0.0);
        singular.0[3] = 0.0;
        singular.0[4] = 0.0;
        singular.0[5] = 0.0;
        assert!(transform_153a0(&singular, &identity(0.0, 0.0, 0.0)).is_none());
    }

    #[test]
    fn transform_15900_uses_snapshot_source_module_and_matrix() {
        use crate::pose_vehicle::snapshot_offsets as so;
        let mut snapshot = [0u8; so::SIZE];
        for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            snapshot[so::SOURCE_POSE + 4 * i..so::SOURCE_POSE + 4 * i + 4]
                .copy_from_slice(&v.to_le_bytes());
        }
        for (i, v) in [10.0f32, 20.0, 30.0].iter().enumerate() {
            snapshot[so::MODULE_POSE + 4 * i..so::MODULE_POSE + 4 * i + 4]
                .copy_from_slice(&v.to_le_bytes());
        }
        // M = identity at TRANSFORM_POSE + 12.
        let ident = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        for (i, v) in ident.iter().enumerate() {
            snapshot[so::TRANSFORM_POSE + 12 + 4 * i..so::TRANSFORM_POSE + 16 + 4 * i]
                .copy_from_slice(&v.to_le_bytes());
        }
        let matrix = [0.0f32, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let out = transform_15900(&matrix, [4.0, 5.0, 6.0], &snapshot).expect("transform");
        assert_eq!(out.0[0..3], [13.0, 23.0, 33.0]);
        assert_eq!(out.0[3..12], [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        let mut bad = snapshot;
        bad[so::MODULE_POSE] = f32::NAN.to_le_bytes()[0];
        bad[so::MODULE_POSE + 1] = f32::NAN.to_le_bytes()[1];
        bad[so::MODULE_POSE + 2] = f32::NAN.to_le_bytes()[2];
        bad[so::MODULE_POSE + 3] = f32::NAN.to_le_bytes()[3];
        assert!(transform_15900(&matrix, [4.0, 5.0, 6.0], &bad).is_none());
    }

    #[test]
    fn rebase_shifts_mirror_cache_and_history_stamps() {
        let mut t = VehicleTables::new();
        let mut content = [0u8; 24];
        content[0] = 1;
        write_source_64(&mut t, 1, 1, &content);
        update_16bf0(&mut t, 500_000);
        write_cache_entry(&mut t, 0, 0x100, 100, 200);
        set_entry_object(&mut t, 0, 0x200);
        write_source_600(&mut t, 0, 1, 0x200, [1.0, 2.0, 3.0]);
        update_16670(&mut t, 400);
        assert!(on_rebase_locked(
            &mut t,
            1_000_000,
            1_000_000,
            Some(500_000)
        ));
        // delta = 1_000_000 - 500_000 - 31_250 = 468_750.
        assert_eq!(rd_i64(&t.mirror_64, 32 + 24).unwrap(), 500_000 + 468_750);
        assert_eq!(rd_i64(&t.cache_1024, 32).unwrap(), 100 + 468_750);
        assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 200 + 468_750);
        let eo = 0;
        assert_eq!(
            rd_i64(&t.table_600, eo + TABLE_600_START).unwrap(),
            400 + 468_750
        );
        assert_eq!(
            rd_i64(&t.table_600, eo + TABLE_600_TIMESTAMPS).unwrap(),
            400 + 468_750
        );
        assert!(!on_rebase_locked(&mut t, 1_000_000, 1_000_000, None));
    }

    #[test]
    fn cache_insert_and_16f20_scan() {
        let mut t = VehicleTables::new();
        // Mirror stamp for index 2.
        wr_i64(
            &mut t.mirror_64,
            2 * MIRROR_64_STRIDE + MIRROR_64_STAMP,
            200,
        );
        let mut payload = [0u8; 24];
        for (i, v) in payload.iter_mut().enumerate() {
            *v = i as u8 + 1;
        }
        assert!(insert_cache_entry_locked(&mut t, 0x1000, 2, &payload));
        assert_eq!(rd_u32(&t.cache_1024, 0).unwrap(), 0x1000);
        assert_eq!(rd_u32(&t.cache_1024, 4).unwrap(), 2);
        assert_eq!(&t.cache_1024[8..32], &payload);
        assert_eq!(rd_i64(&t.cache_1024, 32).unwrap(), 200);
        assert_eq!(rd_i64(&t.cache_1024, 40).unwrap(), 0);
        // Set A/B manually so 0x10016F20 interpolates at alpha 0.5.
        wr_i64(&mut t.cache_1024, 32, 100);
        wr_i64(&mut t.cache_1024, 40, 200);
        let memory: RefCell<HashMap<usize, Vec<u8>>> = RefCell::new(HashMap::new());
        {
            let mut mem = memory.borrow_mut();
            // Key at 0x1000 + 24*2 + 20 = 0x1044.
            mem.insert(0x1044, (1..=20).collect());
            // Non-overlapping 12-byte rows: row 0 B at 0x867574, row 1 B at
            // 0x867568, row 0 A at 0x867580, row 1 A at 0x86758c.
            let mut row = [0u8; 12];
            for (i, v) in [0.0f32, 0.0, 0.0].iter().enumerate() {
                row[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
            mem.insert(0x867_574, row.to_vec());
            for (i, v) in [20.0f32, 30.0, 40.0].iter().enumerate() {
                row[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
            mem.insert(0x867_568, row.to_vec());
            for (i, v) in [10.0f32, 20.0, 30.0].iter().enumerate() {
                row[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
            mem.insert(0x867_580, row.to_vec());
            for (i, v) in [40.0f32, 50.0, 60.0].iter().enumerate() {
                row[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
            mem.insert(0x867_58c, row.to_vec());
        }
        let read_game = |va: usize, buf: &mut [u8]| -> bool {
            let mem = memory.borrow();
            for (base, data) in mem.iter() {
                if va >= *base && va + buf.len() <= *base + data.len() {
                    let start = va - *base;
                    buf.copy_from_slice(&data[start..start + buf.len()]);
                    return true;
                }
            }
            false
        };
        let write_game = |va: usize, data: &[u8]| -> bool {
            memory.borrow_mut().insert(va, data.to_vec());
            true
        };
        cache_scan_16f20_locked(&mut t, 0x1000, 3, 150, read_game, write_game);
        let mem = memory.borrow();
        let written = mem.get(&0x867_580).unwrap();
        let vals: Vec<f32> = written
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        assert_eq!(vals, vec![5.0, 10.0, 15.0, 30.0, 40.0, 50.0]);
        drop(mem);
        // Expired entry (B <= timestamp) is cleared.
        cache_scan_16f20_locked(&mut t, 0x1000, 3, 250, read_game, write_game);
        assert_eq!(rd_u32(&t.cache_1024, 0).unwrap(), 0);
    }
}
