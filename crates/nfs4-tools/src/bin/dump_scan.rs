//! General-purpose scanner over a retail memory dump.
//!
//! Dumps come from `tools/research/retail_snap.py`: one flat blob plus a
//! `*.ranges.json` sidecar mapping virtual addresses to blob offsets. Python is far
//! too slow for a 178 MB image, so every scan lives here.
//!
//! ```text
//! dump_scan near-spline <dump> <spline.json> [--max-dist 4] [--height 8]
//! dump_scan value <dump> <f32|u32|i32> <value> [--tol 0.001] [--limit 200]
//! ```
//!
//! `near-spline` reports every float triple within `--max-dist` metres of a
//! polyline (the track centreline written by `NFS4_SPLINE_BOUNDS=1`) whose height
//! is within `--height` metres of the road there.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

struct Region {
    start: u64,
    end: u64,
    offset: usize,
}

fn load_ranges(dump: &Path) -> Vec<Region> {
    let side = PathBuf::from(format!("{}.ranges.json", dump.display()));
    let text = std::fs::read_to_string(&side).unwrap_or_else(|e| panic!("{}: {e}", side.display()));
    let mut out = Vec::new();
    let mut nums: Vec<u64> = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            nums.push(cur.parse().unwrap_or(0));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        nums.push(cur.parse().unwrap_or(0));
    }
    for chunk in nums.chunks(3) {
        if let [start, end, offset] = chunk {
            out.push(Region {
                start: *start,
                end: *end,
                offset: *offset as usize,
            });
        }
    }
    out
}

fn floats_of(blob: &[u8], r: &Region) -> Vec<f32> {
    let len = (r.end - r.start) as usize;
    let mut out = Vec::with_capacity(len / 4);
    for i in (0..len.saturating_sub(3)).step_by(4) {
        out.push(f32::from_le_bytes([
            blob[r.offset + i],
            blob[r.offset + i + 1],
            blob[r.offset + i + 2],
            blob[r.offset + i + 3],
        ]));
    }
    out
}

fn parse_spline(path: &Path) -> Vec<[f32; 3]> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut out = Vec::new();
    for chunk in text.trim_matches(['[', ']']).split("],[") {
        let clean = chunk.trim_matches(['[', ']']);
        let mut it = clean.split(',');
        if let (Some(a), Some(b), Some(c)) = (it.next(), it.next(), it.next()) {
            if let (Ok(x), Ok(y), Ok(z)) = (a.parse(), b.parse(), c.parse()) {
                out.push([x, y, z]);
            }
        }
    }
    out
}

struct Grid {
    cell: f32,
    map: HashMap<(i32, i32), Vec<[f32; 3]>>,
}

impl Grid {
    fn new(points: &[[f32; 3]], cell: f32) -> Self {
        let mut map: HashMap<(i32, i32), Vec<[f32; 3]>> = HashMap::new();
        for p in points {
            let key = ((p[0] / cell).floor() as i32, (p[2] / cell).floor() as i32);
            map.entry(key).or_default().push(*p);
        }
        Self { cell, map }
    }

    fn nearest(&self, x: f32, z: f32, max_dist: f32) -> Option<(f32, [f32; 3])> {
        let reach = (max_dist / self.cell).ceil() as i32 + 1;
        let (cx, cz) = (
            (x / self.cell).floor() as i32,
            (z / self.cell).floor() as i32,
        );
        let mut best: Option<(f32, [f32; 3])> = None;
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                if let Some(list) = self.map.get(&(cx + dx, cz + dz)) {
                    for p in list {
                        let d = ((p[0] - x).powi(2) + (p[2] - z).powi(2)).sqrt();
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, *p));
                        }
                    }
                }
            }
        }
        best.filter(|(d, _)| *d <= max_dist)
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.len() < 2 {
        eprintln!("usage: dump_scan <near-spline|value> <dump> ...");
        std::process::exit(2);
    }
    let cmd = argv[0].as_str();
    let dump = PathBuf::from(&argv[1]);
    let blob = std::fs::read(&dump).unwrap_or_else(|e| panic!("{}: {e}", dump.display()));
    let regions = load_ranges(&dump);

    match cmd {
        "near-spline" => {
            let spline = PathBuf::from(&argv[2]);
            let mut max_dist = 4.0f32;
            let mut height = 8.0f32;
            let mut i = 3;
            while i + 1 < argv.len() {
                match argv[i].as_str() {
                    "--max-dist" => max_dist = argv[i + 1].parse().unwrap(),
                    "--height" => height = argv[i + 1].parse().unwrap(),
                    other => panic!("unknown flag {other}"),
                }
                i += 2;
            }
            let points = parse_spline(&spline);
            eprintln!("spline points {}", points.len());
            let grid = Grid::new(&points, 8.0);
            let mut seen: HashSet<(i32, i32, i32)> = HashSet::new();
            let mut total = 0usize;
            for r in &regions {
                let v = floats_of(&blob, r);
                for i in 0..v.len().saturating_sub(2) {
                    let (x, y, z) = (v[i], v[i + 1], v[i + 2]);
                    if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                        continue;
                    }
                    if let Some((d, p)) = grid.nearest(x, z, max_dist) {
                        let dy = y - p[1];
                        if dy.abs() <= height {
                            total += 1;
                            let key = (
                                (x / 3.0).round() as i32,
                                (z / 3.0).round() as i32,
                                (dy / 2.0).round() as i32,
                            );
                            if seen.insert(key) {
                                println!(
                                    "0x{:08X} ({x:9.2},{y:8.2},{z:9.2}) dist {d:5.2} height {dy:+5.2}",
                                    r.start + (i as u64) * 4
                                );
                            }
                        }
                    }
                }
            }
            eprintln!("{total} raw hits, {} distinct", seen.len());
        }
        "value" => {
            let kind = argv[2].as_str();
            let target: f64 = argv[3].parse().unwrap();
            let mut tol = 0.001f32;
            let mut limit = 200usize;
            let mut i = 4;
            while i + 1 < argv.len() {
                match argv[i].as_str() {
                    "--tol" => tol = argv[i + 1].parse().unwrap(),
                    "--limit" => limit = argv[i + 1].parse().unwrap(),
                    other => panic!("unknown flag {other}"),
                }
                i += 2;
            }
            let mut shown = 0usize;
            for r in &regions {
                let v = floats_of(&blob, r);
                for (i, &f) in v.iter().enumerate() {
                    let hit = match kind {
                        "f32" => (f as f64 - target).abs() <= tol as f64,
                        "u32" => f.to_bits() as f64 == target,
                        "i32" => f.to_bits() as i32 as f64 == target,
                        other => panic!("unknown type {other}"),
                    };
                    if hit {
                        println!("0x{:08X} = {f}", r.start + (i as u64) * 4);
                        shown += 1;
                        if shown >= limit {
                            eprintln!("{shown} matches");
                            return;
                        }
                    }
                }
            }
            eprintln!("{shown} matches");
        }
        "camera-frame" => {
            // A camera/entity frame: a float triple followed by three orthonormal
            // vectors. This is structural rather than geometric, so it finds the
            // real transforms regardless of where the track runs.
            let spline = PathBuf::from(&argv[2]);
            let mut max_dist = 12.0f32;
            let mut i = 3;
            while i + 1 < argv.len() {
                match argv[i].as_str() {
                    "--max-dist" => max_dist = argv[i + 1].parse().unwrap(),
                    other => panic!("unknown flag {other}"),
                }
                i += 2;
            }
            let points = parse_spline(&spline);
            let grid = Grid::new(&points, 8.0);
            let mut shown = 0usize;
            for r in &regions {
                let v = floats_of(&blob, r);
                for i in 0..v.len().saturating_sub(11) {
                    let (x, y, z) = (v[i], v[i + 1], v[i + 2]);
                    if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                        continue;
                    }
                    if grid.nearest(x, z, max_dist).is_none() {
                        continue;
                    }
                    let a = [v[i + 3], v[i + 4], v[i + 5]];
                    let b = [v[i + 6], v[i + 7], v[i + 8]];
                    let c = [v[i + 9], v[i + 10], v[i + 11]];
                    if !(a.iter().chain(&b).chain(&c)).all(|f| f.is_finite()) {
                        continue;
                    }
                    let norm = |q: [f32; 3]| (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
                    let dot = |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
                    let unit = |q: [f32; 3]| (0.97..1.03).contains(&norm(q));
                    if unit(a)
                        && unit(b)
                        && unit(c)
                        && dot(a, b).abs() < 0.05
                        && dot(a, c).abs() < 0.05
                        && dot(b, c).abs() < 0.05
                    {
                        println!(
                            "0x{:08X} pos ({x:9.2},{y:8.2},{z:9.2}) fwd ({:+.3},{:+.3},{:+.3}) up ({:+.3},{:+.3},{:+.3})",
                            r.start + (i as u64) * 4, a[0], a[1], a[2], b[0], b[1], b[2]
                        );
                        shown += 1;
                        if shown > 60 {
                            return;
                        }
                    }
                }
            }
            eprintln!("{shown} frames");
        }
        "view-matrix" => {
            // 4x4 view matrices: orthonormal 3x3 with the translation near the road.
            let spline = PathBuf::from(&argv[2]);
            let mut max_dist = 20.0f32;
            let mut i = 3;
            while i + 1 < argv.len() {
                match argv[i].as_str() {
                    "--max-dist" => max_dist = argv[i + 1].parse().unwrap(),
                    other => panic!("unknown flag {other}"),
                }
                i += 2;
            }
            let points = parse_spline(&spline);
            let grid = Grid::new(&points, 16.0);
            let mut shown = 0usize;
            for r in &regions {
                let v = floats_of(&blob, r);
                for i in 0..v.len().saturating_sub(15) {
                    let m = &v[i..i + 16];
                    if !m.iter().all(|f| f.is_finite()) {
                        continue;
                    }
                    // accept both row-major and column-major layouts
                    for major in [0usize, 1usize] {
                        let at = |row: usize, col: usize| {
                            if major == 0 {
                                m[row * 4 + col]
                            } else {
                                m[col * 4 + row]
                            }
                        };
                        let t = [at(0, 3), at(1, 3), at(2, 3)];
                        if grid.nearest(t[0], t[2], max_dist).is_none() {
                            continue;
                        }
                        let col = |c: usize| [at(0, c), at(1, c), at(2, c)];
                        let (c0, c1, c2) = (col(0), col(1), col(2));
                        let norm = |q: [f32; 3]| (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
                        let dot =
                            |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
                        let unit = |q: [f32; 3]| (0.95..1.05).contains(&norm(q));
                        if unit(c0)
                            && unit(c1)
                            && unit(c2)
                            && dot(c0, c1).abs() < 0.06
                            && dot(c0, c2).abs() < 0.06
                            && dot(c1, c2).abs() < 0.06
                        {
                            println!(
                                "0x{:08X} {} t=({:9.2},{:8.2},{:9.2}) c0=({:+.3},{:+.3},{:+.3})",
                                r.start + (i as u64) * 4,
                                if major == 0 { "row" } else { "col" },
                                t[0],
                                t[1],
                                t[2],
                                c0[0],
                                c0[1],
                                c0[2]
                            );
                            shown += 1;
                            break;
                        }
                    }
                    if shown > 80 {
                        return;
                    }
                }
            }
            eprintln!("{shown} view matrices");
        }
        "cam-yaw" => {
            // Position on the road followed within a few floats by a yaw in
            // [-pi,pi], a pitch in [-1.6,1.6] and a field of view in degrees.
            let spline = PathBuf::from(&argv[2]);
            let mut max_dist = 6.0f32;
            let mut window = 8usize;
            let mut i = 3;
            while i + 1 < argv.len() {
                match argv[i].as_str() {
                    "--max-dist" => max_dist = argv[i + 1].parse().unwrap(),
                    "--window" => window = argv[i + 1].parse().unwrap(),
                    other => panic!("unknown flag {other}"),
                }
                i += 2;
            }
            let points = parse_spline(&spline);
            let grid = Grid::new(&points, 8.0);
            let mut shown = 0usize;
            for r in &regions {
                let v = floats_of(&blob, r);
                for i in 0..v.len().saturating_sub(window + 3) {
                    let (x, y, z) = (v[i], v[i + 1], v[i + 2]);
                    if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                        continue;
                    }
                    if x.abs() < 30.0 && z.abs() < 30.0 {
                        continue;
                    }
                    if grid.nearest(x, z, max_dist).is_none() {
                        continue;
                    }
                    let look = &v[i + 3..i + 3 + window];
                    let yawish = look.iter().any(|f| f.is_finite() && f.abs() <= 3.15);
                    let pitchish = look.iter().any(|f| f.is_finite() && f.abs() <= 1.6);
                    let fovish = look
                        .iter()
                        .any(|f| f.is_finite() && (30.0..110.0).contains(f));
                    if yawish && pitchish && fovish {
                        print!(
                            "0x{:08X} pos ({x:9.2},{y:8.2},{z:9.2}) next:",
                            r.start + (i as u64) * 4
                        );
                        for f in look {
                            print!(" {f:.3}");
                        }
                        println!();
                        shown += 1;
                        if shown > 40 {
                            return;
                        }
                    }
                }
            }
            eprintln!("{shown} candidates");
        }
        other => panic!("unknown subcommand {other}"),
    }
}
