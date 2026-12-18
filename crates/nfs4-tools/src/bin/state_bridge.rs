//! P1 state bridge: field-level diff between the **retail memory oracle**
//! (`docs/data/pairfinal_state.json`, produced by `dump_state`) and the
//! **rebuilt engine's** HUD-visible race numbers (`nfs4 --state-json`).
//!
//! ```text
//! state_bridge docs/data/pairfinal_state.json \
//!     --engine build/state_bridge/engine_grid.json
//! ```
//!
//! Only fields with a dump-backed retail counterpart are compared strictly:
//! `lap` (retail `laps_completed + 1`), `position` (retail player `rank`) and
//! `racers` (retail `racers.count`). Everything else is reported as INFO:
//! the retail HUD `TIME` is a lap clock (not the race clock we extract), the
//! best lap shown on screen comes from records and is not in the dump, and the
//! HUD speed source has not been proven to be `racer.speed_mps`.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;
use serde::Deserialize;

use nfs4_memory::{ExtractedState, RetailRaceView};

#[derive(Parser, Debug)]
#[command(
    name = "state_bridge",
    about = "Field-level diff: retail memory oracle vs rebuilt-engine HUD race numbers"
)]
struct Cli {
    /// Extracted retail state JSON (e.g. docs/data/pairfinal_state.json).
    retail: PathBuf,
    /// Engine state JSON written by `nfs4 --state-json <path>`.
    #[arg(long)]
    engine: Option<PathBuf>,
}

/// Mirror of `nfs4_engine::HudRaceView` (kept local so nfs4-tools does not
/// have to depend on the whole engine/SDL stack).
#[derive(Debug, Clone, Deserialize)]
struct EngineHudState {
    lap: u32,
    laps: u32,
    position: u32,
    racers: u32,
    time_s: f32,
    best_s: Option<f32>,
    #[allow(dead_code)]
    finished: bool,
    countdown_s: f32,
    speed_kmh: f32,
}

#[derive(Debug, Clone, PartialEq)]
enum Verdict {
    Pass,
    Fail,
    Info,
}

#[derive(Debug, Clone)]
struct Check {
    name: &'static str,
    verdict: Verdict,
    detail: String,
}

fn compare(engine: &EngineHudState, retail: &RetailRaceView) -> Vec<Check> {
    let mut out = Vec::new();
    let Some(player) = retail.player() else {
        out.push(Check {
            name: "player",
            verdict: Verdict::Fail,
            detail: "retail campaign view has no player".into(),
        });
        return out;
    };

    let retail_lap_display = player.laps_completed + 1;
    let ok = engine.lap == retail_lap_display;
    out.push(Check {
        name: "lap",
        verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        detail: format!(
            "engine.lap={} vs retail.laps_completed+1={} (completed={})",
            engine.lap, retail_lap_display, player.laps_completed
        ),
    });

    let ok = engine.position == player.rank;
    out.push(Check {
        name: "position",
        verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        detail: format!(
            "engine.position={} vs retail player rank={}",
            engine.position, player.rank
        ),
    });

    let ok = engine.racers == retail.racer_count;
    out.push(Check {
        name: "racers",
        verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        detail: format!(
            "engine.racers={} vs retail racers.count={}",
            engine.racers, retail.racer_count
        ),
    });

    let ok = engine.laps == retail.total_laps;
    out.push(Check {
        name: "laps",
        verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        detail: format!(
            "engine.laps={} vs retail race.total_laps(dword_7C4CEC)={} (node_count={})",
            engine.laps, retail.total_laps, retail.node_count
        ),
    });

    // The following are deliberately NOT strict: no dump-backed counterpart.
    out.push(Check {
        name: "time",
        verdict: Verdict::Info,
        detail: format!(
            "engine.time_s={:.3} (lap clock) vs retail race clock {:.3} s ({} ticks @64Hz); \
             HUD TIME is a lap timer, not the race clock — not comparable from this dump",
            engine.time_s,
            retail.race_elapsed_seconds(),
            retail.race_elapsed_ticks()
        ),
    });
    out.push(Check {
        name: "best",
        verdict: Verdict::Info,
        detail: format!(
            "engine.best_s={:?}; the retail dump has no best-lap field \
             (the frame-1455 screenshot shows 1:33.18 from records)",
            engine.best_s
        ),
    });
    out.push(Check {
        name: "speed",
        verdict: Verdict::Info,
        detail: format!(
            "engine.speed_kmh={:.2} vs retail player speed_mps*3.6={:.2}; \
             HUD speed source is unverified, not a strict check",
            engine.speed_kmh,
            player.speed_mps * 3.6
        ),
    });
    out.push(Check {
        name: "countdown",
        verdict: Verdict::Info,
        detail: format!(
            "engine.countdown_s={:.2}; retail dump has no countdown field \
             (no dump-backed counterpart; sim_tick/start_tick are in the state)",
            engine.countdown_s
        ),
    });
    out
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let text = std::fs::read_to_string(&cli.retail)
        .with_context(|| format!("reading retail state {}", cli.retail.display()))?;
    let state: ExtractedState = serde_json::from_str(&text)
        .with_context(|| format!("parsing retail state {}", cli.retail.display()))?;
    let retail = RetailRaceView::from_state(&state)
        .with_context(|| format!("building retail view from {}", cli.retail.display()))?;
    let problems = retail.validate();
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("retail validation: {p}");
        }
        bail!(
            "retail state failed semantic validation ({} problems)",
            problems.len()
        );
    }

    println!(
        "retail: {} racers, player #{} rank {}/{}, HUD lap display {}, race clock {:.3} s ({} / 64 Hz ticks), screen {}x{}, player speed {:.3} m/s",
        retail.racer_count,
        retail.player_index.unwrap_or(usize::MAX),
        retail.hud_position().unwrap_or(0),
        retail.racer_count,
        retail.hud_lap_display().unwrap_or(0),
        retail.race_elapsed_seconds(),
        retail.race_elapsed_ticks(),
        retail.screen[0],
        retail.screen[1],
        retail.player().map(|p| p.speed_mps).unwrap_or(0.0),
    );

    let Some(engine_path) = &cli.engine else {
        println!("no --engine state given: retail view only (semantic validation passed)");
        return Ok(());
    };
    let engine_text = std::fs::read_to_string(engine_path)
        .with_context(|| format!("reading engine state {}", engine_path.display()))?;
    let engine: EngineHudState = serde_json::from_str(&engine_text)
        .with_context(|| format!("parsing engine state {}", engine_path.display()))?;
    println!(
        "engine: lap {}/{}, position {}/{}, time {:.3} s, best {:?}, countdown {:.2} s, speed {:.2} km/h",
        engine.lap,
        engine.laps,
        engine.position,
        engine.racers,
        engine.time_s,
        engine.best_s,
        engine.countdown_s,
        engine.speed_kmh
    );

    let checks = compare(&engine, &retail);
    let mut failed = 0usize;
    for c in &checks {
        let tag = match c.verdict {
            Verdict::Pass => "PASS",
            Verdict::Fail => {
                failed += 1;
                "FAIL"
            }
            Verdict::Info => "INFO",
        };
        println!("{tag} {:<8} {}", c.name, c.detail);
    }
    if failed > 0 {
        bail!("{failed} strict HUD field(s) differ between engine and retail oracle");
    }
    println!(
        "state_bridge: OK — strict HUD fields match (lap, position, racers, laps); \
         time/best/speed/countdown are INFO-only"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn retail() -> RetailRaceView {
        let state: ExtractedState =
            serde_json::from_str(include_str!("../../../../docs/data/pairfinal_state.json"))
                .unwrap();
        RetailRaceView::from_state(&state).unwrap()
    }

    fn grid_engine() -> EngineHudState {
        EngineHudState {
            lap: 1,
            laps: 2,
            position: 8,
            racers: 8,
            time_s: 0.0,
            best_s: None,
            finished: false,
            countdown_s: 2.97,
            speed_kmh: 0.0,
        }
    }

    #[test]
    fn grid_engine_matches_the_four_dump_backed_hud_fields() {
        let checks = compare(&grid_engine(), &retail());
        let strict: Vec<_> = checks
            .iter()
            .filter(|c| c.verdict != Verdict::Info)
            .collect();
        assert_eq!(strict.len(), 4);
        assert!(strict.iter().all(|c| c.verdict == Verdict::Pass));
    }

    #[test]
    fn wrong_position_is_a_failure() {
        let mut e = grid_engine();
        e.position = 1;
        let checks = compare(&e, &retail());
        assert!(checks
            .iter()
            .any(|c| c.name == "position" && c.verdict == Verdict::Fail));
    }

    #[test]
    fn wrong_lap_and_racer_count_are_failures() {
        let mut e = grid_engine();
        e.lap = 2;
        e.racers = 7;
        let checks = compare(&e, &retail());
        assert!(checks
            .iter()
            .any(|c| c.name == "lap" && c.verdict == Verdict::Fail));
        assert!(checks
            .iter()
            .any(|c| c.name == "racers" && c.verdict == Verdict::Fail));
    }
}
