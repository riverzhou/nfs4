//! Extract the checked-in semantic memory map from a retail process dump.
//!
//! ```text
//! dump_state build/rdc/pairfinal.full.bin --out docs/data/pairfinal_state.json
//! dump_state build/rdc/pairfinal.full.bin --check docs/data/pairfinal_state.json
//! dump_state --gstate build/recon/journals/race.mfs.gstate --out state.json
//! ```
//!
//! The dump is `tools/memory_recon/full_dump.py` output (`.bin` plus
//! `.ranges.json` / `.modules.json` sidecars). `--gstate` reads the small
//! frame-exact `NFS4GST1` globals blob written next to an `NFS4MEMJ`
//! snapshot by the 32-bit driver (`<snapshot>.gstate`). The symbol definitions
//! come from the embedded `docs/memory_symbols.yaml`; output is deterministic
//! numbers-only JSON (no game bytes, no strings copied from game memory).

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;

use nfs4_memory::gstate::GameStateBlob;
use nfs4_memory::{default_symbols, extract_state, ExtractedState, FullDump};

#[derive(Parser, Debug)]
#[command(
    name = "dump_state",
    about = "Extract semantic NFS4 state (numbers only) from a full process dump or NFS4GST1 blob"
)]
struct Cli {
    /// Full dump produced by tools/memory_recon/full_dump.py (flat .bin).
    dump: Option<PathBuf>,
    /// Frame-exact globals blob written by the 32-bit driver
    /// (`<snapshot>.mfs.gstate`, magic NFS4GST1).
    #[arg(long)]
    gstate: Option<PathBuf>,
    /// Write pretty JSON here instead of stdout.
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Verify against a previously generated state JSON (byte-level value equality).
    #[arg(long)]
    check: Option<PathBuf>,
    /// Compact single-line JSON instead of pretty.
    #[arg(long)]
    compact: bool,
}

fn diff_maps<T: PartialEq + serde::Serialize>(
    what: &str,
    a: &BTreeMap<String, T>,
    b: &BTreeMap<String, T>,
    out: &mut Vec<String>,
) {
    for (k, av) in a {
        match b.get(k) {
            None => out.push(format!("{what}.{k}: only in dump")),
            Some(bv) if av != bv => out.push(format!(
                "{what}.{k}: dump={} expected={}",
                serde_json::to_string(av).unwrap_or_default(),
                serde_json::to_string(bv).unwrap_or_default()
            )),
            _ => {}
        }
    }
    for k in b.keys() {
        if !a.contains_key(k) {
            out.push(format!("{what}.{k}: only in expected file"));
        }
    }
}

fn diff_state(a: &ExtractedState, b: &ExtractedState) -> Vec<String> {
    let mut out = Vec::new();
    if a.schema != b.schema {
        out.push(format!("schema: dump={} expected={}", a.schema, b.schema));
    }
    if a.module_base != b.module_base {
        out.push(format!(
            "module_base: dump={:#x} expected={:#x}",
            a.module_base, b.module_base
        ));
    }
    diff_maps("scalar", &a.scalars, &b.scalars, &mut out);
    diff_maps(
        "pointer_array",
        &a.pointer_arrays,
        &b.pointer_arrays,
        &mut out,
    );
    diff_maps("array", &a.arrays, &b.arrays, &mut out);
    diff_maps("instance", &a.instances, &b.instances, &mut out);
    if a.missing != b.missing {
        out.push(format!(
            "missing: dump={:?} expected={:?}",
            a.missing, b.missing
        ));
    }
    if a.warnings != b.warnings {
        out.push(format!(
            "warnings: dump={:?} expected={:?}",
            a.warnings, b.warnings
        ));
    }
    out
}

fn write_json(state: &ExtractedState, pretty: bool) -> Result<String> {
    let mut text = if pretty {
        serde_json::to_string_pretty(state)?
    } else {
        serde_json::to_string(state)?
    };
    text.push('\n');
    Ok(text)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let symbols = default_symbols().context("embedded docs/memory_symbols.yaml is invalid")?;
    let state = match (&cli.gstate, &cli.dump) {
        (Some(gstate), _) => {
            let blob = GameStateBlob::open(gstate)?;
            eprintln!(
                "dump_state: NFS4GST1 frame={} module_base={:#x} region={:#x}+{:#x}",
                blob.frame_index,
                blob.module_base,
                blob.region_va,
                blob.region_len()
            );
            blob.to_state(&symbols)?
        }
        (None, Some(dump)) => {
            let dump = FullDump::open(dump)
                .with_context(|| format!("opening full dump {}", dump.display()))?;
            extract_state(&dump, &symbols)?
        }
        (None, None) => bail!("provide a full-dump path or --gstate <NFS4GST1 blob>"),
    };

    if let Some(check) = &cli.check {
        let text = std::fs::read_to_string(check)
            .with_context(|| format!("reading expected state {}", check.display()))?;
        let expected: ExtractedState = serde_json::from_str(&text)
            .with_context(|| format!("parsing expected state {}", check.display()))?;
        let diffs = diff_state(&state, &expected);
        if !diffs.is_empty() {
            for d in diffs.iter().take(40) {
                eprintln!("state diff: {d}");
            }
            bail!(
                "extracted state differs from {} in {} place(s)",
                check.display(),
                diffs.len()
            );
        }
        eprintln!(
            "dump_state: OK — {} scalars, {} pointer arrays, {} arrays, {} instances match {}",
            state.scalars.len(),
            state.pointer_arrays.len(),
            state.arrays.len(),
            state.instances.len(),
            check.display()
        );
    }

    let text = write_json(&state, !cli.compact)?;
    if let Some(out) = &cli.out {
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
        }
        std::fs::write(out, &text).with_context(|| format!("writing {}", out.display()))?;
        eprintln!(
            "dump_state: wrote {} ({} bytes) — module base {:#x}, {} scalars, {} pointer arrays, {} arrays, {} instance groups, {} missing, {} warnings",
            out.display(),
            text.len(),
            state.module_base,
            state.scalars.len(),
            state.pointer_arrays.len(),
            state.arrays.len(),
            state.instances.len(),
            state.missing.len(),
            state.warnings.len()
        );
    } else {
        print!("{text}");
    }

    if !state.missing.is_empty() {
        eprintln!(
            "dump_state: {} symbol(s) unreadable: {}",
            state.missing.len(),
            state.missing.join(", ")
        );
        // A complete symbol table is the acceptance criterion; a hole means
        // the dump is not the expected snapshot (or the map is stale).
        std::process::exit(2);
    }
    Ok(())
}
