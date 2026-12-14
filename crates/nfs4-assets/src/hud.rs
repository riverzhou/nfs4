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
        // Each sheet holds two dial faces in 64 px cells; the dial circle is ~57 px
        // across and centred at (31.5, 29.5) in its cell. The cell backdrop is an
        // opaque plate, so key everything outside the circle to keep the scene.
        let mut keyed = img.clone();
        let (w, h) = (img.width as i32, img.height as i32);
        if w > 0 && h > 0 && keyed.rgba.len() >= (w * h * 4) as usize {
            for half in 0..2 {
                let cx = half as f32 * 64.0 + 31.5;
                let cy = 29.5f32;
                for y in 0..h {
                    for x in 0..w {
                        // Each cell only keys its own half, otherwise the second pass
                        // wipes the first cell's disc (this bug hid the whole face).
                        if (x < 64) != (half == 0) {
                            continue;
                        }
                        let dx = (x as f32 + 0.5) - cx;
                        let dy = (y as f32 + 0.5) - cy;
                        let i = ((y * w + x) * 4) as usize;
                        if (dx * dx + dy * dy).sqrt() > 29.5 {
                            keyed.rgba[i + 3] = 0;
                            continue;
                        }
                        // Key the dark face away too: only the bright ticks, numerals
                        // and red zone survive, so the face colour comes from our own
                        // plate instead of being double-darkened by the art.
                        let lum = 0.299 * keyed.rgba[i] as f32
                            + 0.587 * keyed.rgba[i + 1] as f32
                            + 0.114 * keyed.rgba[i + 2] as f32;
                        if lum < 60.0 {
                            keyed.rgba[i + 3] = 0;
                        }
                    }
                }
            }
        }
        if name == "400L" || name == "400H" {
            let opaque = keyed.rgba.chunks(4).filter(|c| c[3] > 128).count();
            log::info!(
                "dial art {name}: {}x{} opaque_px={} of {}",
                keyed.width,
                keyed.height,
                opaque,
                keyed.rgba.len() / 4
            );
        }
        out.insert(name, keyed);
    }
    Ok(out)
}
