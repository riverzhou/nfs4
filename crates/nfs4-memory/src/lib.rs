//! Read-only semantic access to retail NFS4 process-memory dumps.
//!
//! This crate is a **verification harness**, not a runtime dependency of the
//! rebuilt game: it lets tests and tools read numbers out of the retail
//! process dump (`full_dump.py` output: flat `.bin` + `.ranges.json` +
//! `.modules.json`) so the Rust implementation can be compared field by
//! field against the original.
//!
//! * [`FullDump`] resolves image-relative addresses through the module base
//!   from `*.modules.json` (ASLR safe) and maps them onto the flat dump with
//!   the regions from `*.ranges.json`.
//! * [`SymbolFile`] is the machine-readable `docs/memory_symbols.yaml`:
//!   scalars, struct layouts and pointer-array instances with evidence and
//!   confidence per entry.
//! * [`extract_state`] turns a dump into deterministic, numbers-only JSON.
//!   Unknown or unreadable entries are listed in `missing`; nothing is
//!   guessed.
//!
//! The embedded oracle is `docs/data/pairfinal_state.json` (frame 1455).
//! The schema and the evidence for every address live in
//! `docs/MEMORY_MAP.md`.

pub mod bridge;
pub mod dump;
pub mod extract;
pub mod gstate;
pub mod symbols;

pub use bridge::{RetailCameraView, RetailRaceView, RetailRacerView};
pub use dump::{FullDump, ModuleInfo, Region};
pub use extract::{extract_state, ExtractedState};
pub use symbols::SymbolFile;

/// The checked-in semantic symbol table, compiled into tools/tests so a
/// standalone binary does not depend on the current directory.
pub const DEFAULT_SYMBOLS_YAML: &str = include_str!("../../../docs/memory_symbols.yaml");

/// Parses the embedded symbol table.
pub fn default_symbols() -> anyhow::Result<SymbolFile> {
    symbols::parse_symbols(DEFAULT_SYMBOLS_YAML)
}

/// Backwards-friendly alias used by tests.
pub fn embedded_symbols() -> anyhow::Result<SymbolFile> {
    default_symbols()
}
