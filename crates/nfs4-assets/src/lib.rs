//! Parsers for the original *Need for Speed 4: High Stakes* assets.
//!
//! Every parser here is derived from, and validated against, the retail data
//! (`E:\NFS4`). See `docs/ASSET_FORMATS.md` for the byte layouts and the
//! verification evidence.
//!
//! * [`qfs`] / [`viv`] live in `nfs4-vfs` and are re-exported for convenience.
//! * [`fsh`] — `SHPI` texture archives (track/car/HUD textures).
//! * [`frd`] — `TR.FRD` track geometry (blocks, virtual road, props).
//! * [`track`] — high-level `TR0.QFS` + `TR.FRD` track loader.
//! * [`fce`], [`audio`] — cars and sounds (later milestones).

pub mod audio;
pub mod car;
pub mod fce;
pub mod ffn;
pub mod frd;
pub mod fsh;
pub mod hud;
pub mod ini;
pub mod ltb;
pub mod menulists;
pub mod microtalk;
pub mod mnu;
pub mod pos;
pub mod savedata;
pub mod text;
pub mod tga;
pub mod track;

pub use nfs4_vfs::{decompress_qfs, is_qfs};

/// Errors produced while decoding game assets.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("vfs error: {0}")]
    Vfs(#[from] nfs4_vfs::VfsError),
    #[error("truncated asset")]
    Truncated,
    #[error("bad magic (expected {0})")]
    BadMagic(&'static str),
    #[error("implausible value: {0}")]
    BadValue(&'static str),
    #[error("unsupported asset feature: {0}")]
    Unsupported(&'static str),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}
