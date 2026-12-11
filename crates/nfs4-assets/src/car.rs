//! Car asset loading: `CAR.VIV` → `car.fce` mesh + `carNN.tga` texture pages.
//!
//! NFS4 car physics is `carp.txt`, the body mesh is `car.fce` and the body
//! texture is an uncompressed 256×256 TGA. Multi-trim cars ship `car1.fce`…
//! and `carNN.tga`; the FCE triangle's `texture_page` selects the page.

use std::collections::BTreeMap;

use nfs4_vfs::GameData;

use crate::fce::{self, Fce};
use crate::tga::{self, TgaImage};
use crate::AssetError;

#[derive(Debug, Clone)]
pub struct Car {
    pub name: String,
    pub fce: Fce,
    /// Texture pages keyed by the `texture_page` index used by FCE triangles.
    pub textures: BTreeMap<u32, TgaImage>,
    /// Raw `carp.txt` performance/description text, when present.
    pub carp: Option<String>,
}

impl Car {
    pub fn triangle_count(&self) -> usize {
        self.fce.triangles.len()
    }
}

/// Load car `name` (e.g. `B911`) from `DATA/CARS/<name>/CAR.VIV`.
pub fn load(game: &GameData, name: &str) -> Result<Car, AssetError> {
    let viv = game.open_viv(&format!("DATA/CARS/{name}/CAR.VIV"))?;

    let fce_bytes = viv
        .read_member("car.fce")
        .map_err(|_| AssetError::BadValue("CAR.VIV has no car.fce"))?;
    let fce = fce::parse(&fce_bytes)?;

    let mut textures = BTreeMap::new();
    for entry in viv.entries() {
        let lower = entry.name.to_ascii_lowercase();
        if !lower.starts_with("car") || !lower.ends_with(".tga") {
            continue;
        }
        // car00.tga -> page 0, car01.tga -> page 1, ...
        let page: u32 = lower
            .trim_start_matches("car")
            .trim_end_matches(".tga")
            .parse()
            .unwrap_or(0);
        match tga::parse(viv.entry_bytes(entry)) {
            Ok(img) => {
                textures.insert(page, img);
            }
            Err(e) => log::warn!("{name}: skipping {}: {e}", entry.name),
        }
    }
    if textures.is_empty() {
        return Err(AssetError::BadValue("CAR.VIV has no carNN.tga"));
    }

    let carp = viv
        .read_member("carp.txt")
        .ok()
        .map(|b| String::from_utf8_lossy(&b).replace("\r\n", "\n"));

    log::info!(
        "car {name}: {} triangles, {} vertices, {} texture page(s), {} parts",
        fce.triangles.len(),
        fce.vertices.len(),
        textures.len(),
        fce.parts.len()
    );

    Ok(Car {
        name: name.to_string(),
        fce,
        textures,
        carp,
    })
}

/// Parse a `carp.txt` value (text format: a description line ending in `(N)`
/// followed by the value line).
pub fn carp_value<'a>(carp: &'a str, id: u32) -> Option<&'a str> {
    let mut lines = carp.lines();
    while let Some(line) = lines.next() {
        let marker = format!("({id})");
        if line.trim_end().ends_with(&marker) {
            return lines.next().map(str::trim);
        }
    }
    None
}
