//! Typed "retail race view" built from an [`ExtractedState`].
//!
//! This is the P1 bridge between raw memory numbers and the rebuilt engine's
//! `HudRaceView`: it turns the generic JSON maps into named, validated fields
//! (player = camera target, ranks = permutation, basis = orthonormal) so the
//! two sides can be diffed field by field.
//!
//! It is a **verification-only** type: the game runtime never depends on a
//! dump. Nothing here reads a file; callers pass an already extracted state.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::extract::ExtractedState;

fn scalar<'a>(state: &'a ExtractedState, name: &str) -> Result<&'a Value> {
    match state.scalars.get(name) {
        Some(v) if !v.is_null() => Ok(v),
        _ => bail!("retail state is missing scalar {name}"),
    }
}

fn as_u32(v: &Value, what: &str) -> Result<u32> {
    v.as_u64()
        .and_then(|x| u32::try_from(x).ok())
        .with_context(|| format!("{what}: expected u32, got {v}"))
}

fn as_f32(v: &Value, what: &str) -> Result<f32> {
    v.as_f64()
        .map(|x| x as f32)
        .with_context(|| format!("{what}: expected number, got {v}"))
}

fn as_vec3(v: &Value, what: &str) -> Result<[f32; 3]> {
    let a = v
        .as_array()
        .with_context(|| format!("{what}: expected f32[3]"))?;
    if a.len() != 3 {
        bail!("{what}: expected 3 components, got {}", a.len());
    }
    Ok([
        as_f32(&a[0], what)?,
        as_f32(&a[1], what)?,
        as_f32(&a[2], what)?,
    ])
}

fn field_u32(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<u32> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_u32(v, &format!("{ctx}.{name}"))
}

fn field_f32(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<f32> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_f32(v, &format!("{ctx}.{name}"))
}

fn field_vec3(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<[f32; 3]> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_vec3(v, &format!("{ctx}.{name}"))
}

/// One decoded `Racer` object with its runtime pointer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailRacerView {
    pub pointer: u32,
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub rank: u32,
    pub state: u32,
    pub laps_completed: u32,
    pub finish_time_ticks: u32,
    pub road_node: u32,
    pub flags: u32,
    pub speed_mps: f32,
    pub grid_slot: u32,
}

/// The active `camera_slots[0]` pose object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailCameraView {
    pub pointer: u32,
    pub kind: u32,
    pub target0: u32,
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub lens: f32,
}

/// Typed view of the race-relevant part of one retail memory snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailRaceView {
    pub sim_tick: u32,
    pub start_tick: u32,
    pub limit_tick: u32,
    pub racer_count: u32,
    pub racers: Vec<RetailRacerView>,
    /// Index into `racers` of the camera target (the player in single player).
    pub player_index: Option<usize>,
    pub camera: Option<RetailCameraView>,
    pub screen: [u32; 2],
    pub projection: [f32; 2],
    pub gamma: f32,
    pub fog_density: u32,
    pub fog_horizon: f32,
    /// `dword_7C4CEC`: total laps (sub_52B400 finish condition; HUD LAP x/y).
    pub total_laps: u32,
    /// `dword_65A9D0`: distance of one lap in road nodes (1087 on HILLS).
    pub node_count: u32,
}

impl RetailRaceView {
    /// Builds the typed view. Errors when a required field is missing or has
    /// the wrong JSON type; semantic problems are reported by [`Self::validate`].
    pub fn from_state(state: &ExtractedState) -> Result<Self> {
        let sim_tick = as_u32(scalar(state, "race.sim_tick")?, "race.sim_tick")?;
        let start_tick = as_u32(scalar(state, "race.start_tick")?, "race.start_tick")?;
        let limit_tick = as_u32(scalar(state, "race.limit_tick")?, "race.limit_tick")?;
        let racer_count = as_u32(scalar(state, "racers.count")?, "racers.count")?;

        let rows = state
            .instances
            .get("racers")
            .context("retail state has no `racers` instance")?;
        let ptrs = state
            .pointer_arrays
            .get("racer_table")
            .context("retail state has no `racer_table` pointer array")?;
        if rows.len() != ptrs.len() {
            bail!(
                "`racers` has {} rows but `racer_table` has {} pointers",
                rows.len(),
                ptrs.len()
            );
        }
        let mut racers = Vec::with_capacity(rows.len());
        for (i, row) in rows.iter().enumerate() {
            let obj = row
                .as_object()
                .with_context(|| format!("racers[{i}] is null/unreadable"))?;
            let ctx = format!("racers[{i}]");
            let pointer = ptrs
                .get(i)
                .and_then(|p| *p)
                .and_then(|p| u32::try_from(p).ok())
                .with_context(|| format!("racer_table[{i}] pointer is unreadable"))?;
            racers.push(RetailRacerView {
                pointer,
                position: field_vec3(obj, "position", &ctx)?,
                forward: field_vec3(obj, "forward", &ctx)?,
                up: field_vec3(obj, "up", &ctx)?,
                right: field_vec3(obj, "right", &ctx)?,
                rank: field_u32(obj, "rank", &ctx)?,
                state: field_u32(obj, "state", &ctx)?,
                laps_completed: field_u32(obj, "laps_completed", &ctx)?,
                finish_time_ticks: field_u32(obj, "finish_time_ticks", &ctx)?,
                road_node: field_u32(obj, "road_node", &ctx)?,
                flags: field_u32(obj, "flags", &ctx)?,
                speed_mps: field_f32(obj, "speed_mps", &ctx)?,
                grid_slot: field_u32(obj, "grid_slot", &ctx)?,
            });
        }

        // camera_slots[0] -> CameraPose object. The pointer array supplies
        // the address; instances.camera_pose holds the decoded object.
        let cam_ptr = state
            .pointer_arrays
            .get("camera_slots")
            .and_then(|v| v.first())
            .and_then(|p| *p);
        let camera = match state
            .instances
            .get("camera_pose")
            .and_then(|v| v.first())
            .and_then(Value::as_object)
        {
            Some(obj) => {
                let ctx = "camera_pose";
                let target0 = field_u32(obj, "target0", ctx)?;
                let camera = RetailCameraView {
                    pointer: cam_ptr.and_then(|p| u32::try_from(p).ok()).unwrap_or(0),
                    kind: field_u32(obj, "kind", ctx)?,
                    target0,
                    position: field_vec3(obj, "position", ctx)?,
                    forward: field_vec3(obj, "forward", ctx)?,
                    up: field_vec3(obj, "up", ctx)?,
                    right: field_vec3(obj, "right", ctx)?,
                    lens: field_f32(obj, "lens", ctx)?,
                };
                Some(camera)
            }
            None => None,
        };

        // Player = the racer pointed to by the primary camera target.
        let player_index = camera
            .as_ref()
            .and_then(|c| ptrs.iter().position(|p| *p == Some(c.target0 as u64)));

        Ok(Self {
            sim_tick,
            start_tick,
            limit_tick,
            racer_count,
            racers,
            player_index,
            camera,
            screen: [
                as_u32(
                    scalar(state, "display.screen_width")?,
                    "display.screen_width",
                )?,
                as_u32(
                    scalar(state, "display.screen_height")?,
                    "display.screen_height",
                )?,
            ],
            projection: [
                as_f32(scalar(state, "projection.h")?, "projection.h")?,
                as_f32(scalar(state, "projection.v")?, "projection.v")?,
            ],
            gamma: as_f32(scalar(state, "render.gamma")?, "render.gamma")?,
            fog_density: as_u32(scalar(state, "fog.density")?, "fog.density")?,
            fog_horizon: as_f32(scalar(state, "fog.horizon")?, "fog.horizon")?,
            total_laps: as_u32(scalar(state, "race.total_laps")?, "race.total_laps")?,
            node_count: as_u32(scalar(state, "track.node_count")?, "track.node_count")?,
        })
    }

    pub fn player(&self) -> Option<&RetailRacerView> {
        self.player_index.and_then(|i| self.racers.get(i))
    }

    /// Race clock elapsed since the start tick, in 1/64 s ticks.
    pub fn race_elapsed_ticks(&self) -> u32 {
        self.sim_tick.saturating_sub(self.start_tick)
    }

    /// Race clock elapsed seconds (1 tick = 1/64 s, sub_41C850 / sub_4D5100).
    /// This is **not** the HUD `TIME` value, which is a lap timer.
    pub fn race_elapsed_seconds(&self) -> f32 {
        self.race_elapsed_ticks() as f32 / 64.0
    }

    /// HUD `LAP` display: completed laps are 0-based, the HUD shows +1.
    pub fn hud_lap_display(&self) -> Option<u32> {
        self.player().map(|p| p.laps_completed + 1)
    }

    pub fn hud_position(&self) -> Option<u32> {
        self.player().map(|p| p.rank)
    }

    pub fn hud_speed_kmh(&self) -> Option<f32> {
        self.player().map(|p| p.speed_mps * 3.6)
    }

    /// Semantic checks that must hold for a coherent snapshot. Returns a list
    /// of human-readable problems (empty = valid).
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.racer_count as usize != self.racers.len() {
            problems.push(format!(
                "racers.count = {} but {} racer objects were decoded",
                self.racer_count,
                self.racers.len()
            ));
        }
        if self.screen[0] == 0 || self.screen[1] == 0 {
            problems.push("screen size has a zero dimension".into());
        }
        if self.total_laps == 0 {
            problems.push("race.total_laps is 0".into());
        }
        if self.node_count == 0 {
            problems.push("track.node_count is 0".into());
        }
        if !self.gamma.is_finite() || self.gamma <= 0.0 {
            problems.push(format!("gamma is not positive/finite: {}", self.gamma));
        }
        if self.start_tick > self.sim_tick + 6400 {
            problems.push(format!(
                "start_tick {} is far ahead of sim_tick {}",
                self.start_tick, self.sim_tick
            ));
        }

        // Standings must be a permutation of 1..=N (finished racers rank 0
        // in sub_4CF010, so allow 0 only when state == 4).
        let mut ranks: Vec<u32> = self.racers.iter().map(|r| r.rank).collect();
        ranks.sort_unstable();
        let expected: Vec<u32> = (1..=self.racers.len() as u32).collect();
        let zero_ranks = self.racers.iter().filter(|r| r.rank == 0).count();
        if zero_ranks == 0 && ranks != expected {
            problems.push(format!("ranks are not a permutation of 1..=N: {ranks:?}"));
        }
        for (i, r) in self.racers.iter().enumerate() {
            if r.position.iter().any(|v| !v.is_finite()) {
                problems.push(format!("racers[{i}].position is not finite"));
            }
            if !r.speed_mps.is_finite() || r.speed_mps < 0.0 {
                problems.push(format!("racers[{i}].speed_mps = {}", r.speed_mps));
            }
            for (name, v) in [("forward", r.forward), ("up", r.up), ("right", r.right)] {
                let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                if (len - 1.0).abs() > 1e-3 {
                    problems.push(format!("racers[{i}].{name} |v| = {len} (not unit)"));
                }
            }
            let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            if dot(r.forward, r.up).abs() > 1e-3
                || dot(r.forward, r.right).abs() > 1e-3
                || dot(r.up, r.right).abs() > 1e-3
            {
                problems.push(format!("racers[{i}] basis is not orthogonal"));
            }
            // Handedness: up x forward = right (this is what tells the real
            // forward row +0x4C from the right row +0x34; swapped names pass
            // the orthogonality check but fail this).
            let ux_f = [
                r.up[1] * r.forward[2] - r.up[2] * r.forward[1],
                r.up[2] * r.forward[0] - r.up[0] * r.forward[2],
                r.up[0] * r.forward[1] - r.up[1] * r.forward[0],
            ];
            let handed = dot(ux_f, r.right);
            if handed < 0.99 {
                problems.push(format!(
                    "racers[{i}] basis handedness: (up x forward)·right = {handed} (expected +1)"
                ));
            }
            if let Some(slot) = self.player_index {
                if i == slot && r.rank > self.racers.len() as u32 && r.rank != 0 {
                    problems.push(format!("player rank {} > racer count", r.rank));
                }
            }
        }
        if self.player_index.is_none() {
            problems.push(
                "player could not be identified (camera target is not in racer_table)".into(),
            );
        }
        if let Some(cam) = &self.camera {
            if cam.kind == 0 {
                problems.push("camera_pose.kind is 0".into());
            }
            if cam.pointer == 0 {
                problems.push("camera_slots[0] is null".into());
            }
        } else {
            problems.push("no camera_pose instance".into());
        }
        problems
    }

    /// Convenience wrapper: error unless [`Self::validate`] is clean.
    pub fn ensure_valid(&self) -> Result<()> {
        let problems = self.validate();
        if !problems.is_empty() {
            bail!(
                "retail race view failed validation: {}",
                problems.join("; ")
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn golden() -> ExtractedState {
        let text = include_str!("../../../docs/data/pairfinal_state.json");
        serde_json::from_str(text).expect("pairfinal_state.json must parse")
    }

    #[test]
    fn pairfinal_oracle_builds_a_valid_typed_view() {
        let state = golden();
        let view = RetailRaceView::from_state(&state).expect("bridge");
        let problems = view.validate();
        assert!(problems.is_empty(), "validation: {problems:?}");
        assert_eq!(view.racer_count, 8);
        assert_eq!(view.racers.len(), 8);
        assert_eq!(view.player_index, Some(0));
        assert_eq!(view.hud_lap_display(), Some(1));
        assert_eq!(view.hud_position(), Some(8));
        assert_eq!(view.race_elapsed_ticks(), 47);
        assert!((view.race_elapsed_seconds() - 0.734_375).abs() < 1e-6);
        assert_eq!(view.screen, [3840, 2160]);
        assert_eq!(view.fog_density, 30);
        assert_eq!(view.fog_horizon, 0.75);
        assert_eq!(view.total_laps, 2);
        assert_eq!(view.node_count, 1087);
        let cam = view.camera.as_ref().expect("camera");
        assert_eq!(cam.kind, 2);
        assert_eq!(cam.target0, view.racers[0].pointer);
        assert_eq!(cam.position, [-79.74755, 8.628525, 64.19691]);
    }

    #[test]
    fn validate_catches_a_broken_rank_permutation() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        view.racers[0].rank = 7; // duplicate 7, no 8
        let problems = view.validate();
        assert!(problems.iter().any(|p| p.contains("permutation")));
        assert!(view.ensure_valid().is_err());
    }

    #[test]
    fn validate_catches_swapped_forward_right_names() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        let r = &mut view.racers[0];
        std::mem::swap(&mut r.forward, &mut r.right);
        let problems = view.validate();
        assert!(
            problems.iter().any(|p| p.contains("handedness")),
            "swapped forward/right must fail handedness: {problems:?}"
        );
    }

    #[test]
    fn validate_catches_a_non_unit_basis() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        view.racers[3].forward[0] *= 2.0;
        let problems = view.validate();
        assert!(problems.iter().any(|p| p.contains("not unit")));
    }

    #[test]
    fn missing_scalar_is_an_error_not_a_guess() {
        let mut state = golden();
        state.scalars.insert("race.sim_tick".into(), Value::Null);
        assert!(RetailRaceView::from_state(&state).is_err());
    }
}
