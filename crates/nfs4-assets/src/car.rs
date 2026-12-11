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
pub fn carp_value(carp: &str, id: u32) -> Option<&str> {
    let mut lines = carp.lines();
    while let Some(line) = lines.next() {
        let marker = format!("({id})");
        if line.trim_end().ends_with(&marker) {
            return lines.next().map(str::trim);
        }
    }
    None
}

/// Performance data parsed from `carp.txt`.
#[derive(Debug, Clone, Default)]
pub struct CarSpec {
    pub mass: f32,
    pub gears: u32,
    /// rpm = speed_mps * velocity_to_rpm[gear]
    pub velocity_to_rpm: Vec<f32>,
    /// gear ratios (index matches the game's gear numbering).
    pub ratios: Vec<f32>,
    pub efficiency: Vec<f32>,
    /// torque values at 500 rpm increments.
    pub torque: Vec<f32>,
    pub final_gear: f32,
    pub max_velocity: f32,
    pub max_brake: f32,
}

fn numbers(value: &str) -> Vec<f32> {
    value
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter_map(|p| p.trim().parse::<f32>().ok())
        .collect()
}

impl CarSpec {
    pub fn from_carp(carp: &str) -> Self {
        let get = |id: u32| carp_value(carp, id).map(str::to_string);
        let mut spec = CarSpec {
            mass: get(2)
                .and_then(|v| numbers(&v).first().copied())
                .unwrap_or(1200.0),
            ..CarSpec::default()
        };
        spec.gears = get(3)
            .and_then(|v| numbers(&v).first().copied())
            .unwrap_or(8.0) as u32;
        spec.velocity_to_rpm = get(7).map(|v| numbers(&v)).unwrap_or_default();
        spec.ratios = get(8).map(|v| numbers(&v)).unwrap_or_default();
        spec.efficiency = get(9).map(|v| numbers(&v)).unwrap_or_default();
        spec.torque = get(10).map(|v| numbers(&v)).unwrap_or_default();
        spec.final_gear = get(11)
            .and_then(|v| numbers(&v).first().copied())
            .unwrap_or(3.4);
        spec.max_velocity = get(14)
            .and_then(|v| numbers(&v).first().copied())
            .unwrap_or(80.0);
        spec.max_brake = get(18)
            .and_then(|v| numbers(&v).first().copied())
            .unwrap_or(9.0);
        spec
    }

    pub fn rpm_for_speed(&self, speed_mps: f32, gear: usize) -> f32 {
        let k = self.velocity_to_rpm.get(gear).copied().unwrap_or(150.0);
        (speed_mps * k).clamp(700.0, 9000.0)
    }

    pub fn torque_at(&self, rpm: f32) -> f32 {
        if self.torque.is_empty() {
            return 300.0;
        }
        let idx = (rpm / 500.0).clamp(0.0, (self.torque.len() - 1) as f32);
        let i = idx.floor() as usize;
        let t = idx - i as f32;
        let a = self.torque[i];
        let b = *self.torque.get(i + 1).unwrap_or(&a);
        a + (b - a) * t
    }

    pub fn ratio(&self, gear: usize) -> f32 {
        self.ratios.get(gear).copied().unwrap_or(1.0)
    }

    pub fn efficiency_at(&self, gear: usize) -> f32 {
        self.efficiency
            .get(gear)
            .copied()
            .unwrap_or(0.9)
            .clamp(0.1, 1.0)
    }

    /// Forward gear range: the game numbers reverse=0, neutral=1, first=2.
    pub fn first_gear(&self) -> usize {
        2
    }

    pub fn last_gear(&self) -> usize {
        (self.gears.max(3) as usize)
            .saturating_sub(1)
            .max(self.first_gear())
    }
}
