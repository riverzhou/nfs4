//! Race HUD: `DATA/FEART/HUD.QFS` sprites + `DATA/GAMEART/HUD*.POS` layout.
//!
//! The POS coordinates are normalised against a 320x240 design; the original
//! renderer stretches X and Y independently to the current resolution. HUD
//! sprites are small ARGB8888 frames/labels that the game composites with
//! needles and text.

use nfs4_vfs::{decompress_qfs, is_qfs, GameData};

use crate::fsh::{self, FshArchive};
use crate::pos::{self, PosLayout};
use crate::AssetError;

#[derive(Debug, Clone)]
pub struct Hud {
    pub fsh: FshArchive,
    pub layout: PosLayout,
}

pub fn load(game: &GameData, layout_name: &str) -> Result<Hud, AssetError> {
    let raw = game.read("DATA/FEART/HUD.QFS")?;
    let bytes = if is_qfs(&raw) {
        decompress_qfs(&raw)?
    } else {
        raw
    };
    let fsh = fsh::parse(&bytes)?;

    let layout_text = game
        .read(&format!("DATA/GAMEART/{layout_name}.POS"))
        .map(|b| String::from_utf8_lossy(&b).to_string())?;
    let layout = pos::parse(&layout_text)?;
    log::info!(
        "HUD: {} sprites, {} layout items ({layout_name})",
        fsh.len(),
        layout.items.len()
    );
    Ok(Hud { fsh, layout })
}

impl Hud {
    pub fn sprite(&self, name: &str) -> Option<&fsh::FshImage> {
        self.fsh
            .images
            .iter()
            .flatten()
            .find(|i| i.name.eq_ignore_ascii_case(name))
    }
}
