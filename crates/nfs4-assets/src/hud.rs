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

/// Dial art from `DATA/GAMEART/HUD98.QFS`: each entry is a 128x64 sheet holding two
/// faces (white and cyan). Names are `<max_speed>{L,H,B}`: `L` = speedometer ticks,
/// `H` = tachometer with the 0..9 numbers, `B` = backing disc.
pub fn load_dial_art(
    game: &GameData,
) -> Result<std::collections::HashMap<String, fsh::FshImage>, AssetError> {
    let raw = game.read("DATA/GAMEART/HUD98.QFS")?;
    let bytes = if is_qfs(&raw) {
        decompress_qfs(&raw)?
    } else {
        raw
    };
    let parsed = fsh::parse(&bytes)?;
    let mut out = std::collections::HashMap::new();
    for img in parsed.images.iter().flatten() {
        let name = img.name.to_ascii_uppercase();
        if name.len() < 2 {
            continue;
        }
        // The dial sheets carry an opaque backdrop colour; key it out so only the
        // dial art is drawn over the scene.
        let mut keyed = img.clone();
        if keyed.rgba.len() >= 4 {
            let bg = [
                keyed.rgba[0] as i32,
                keyed.rgba[1] as i32,
                keyed.rgba[2] as i32,
            ];
            for px in keyed.rgba.chunks_mut(4) {
                let d = (px[0] as i32 - bg[0]).abs()
                    + (px[1] as i32 - bg[1]).abs()
                    + (px[2] as i32 - bg[2]).abs();
                if d <= 12 {
                    px[3] = 0;
                }
            }
        }
        out.insert(name, keyed);
    }
    Ok(out)
}
