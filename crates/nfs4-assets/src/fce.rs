//! `FCE` car / prop meshes.
//!
//! 8248-byte header (`0x2038`), then vertex, normal and 56-byte triangle
//! tables. Vertices are `float[3]`, triangles reference *part-local* vertex
//! indices; the absolute index is `partFirstVertIndices[part] + v[i]`.
//!
//! The format is shared by car bodies (`car.fce`), dashboards (`dash.fce`) and
//! props (`GAMEART/*.FCE`). The magic differs between files, so it is not used
//! for validation.

use crate::AssetError;

pub const FCE_HEADER_SIZE: usize = 8248;
pub const FCE_TRIANGLE_SIZE: usize = 56;

#[derive(Debug, Clone, Default)]
pub struct FcePart {
    pub name: String,
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub first_triangle: u32,
    pub triangle_count: u32,
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct FceTriangle {
    pub texture_page: u32,
    /// Absolute vertex indices (already offset by the part base).
    pub v: [u32; 3],
    pub uv: [[f32; 2]; 3],
    /// Alternate UV layout (interleaved U,V per corner), kept for comparison
    /// with the documented U0,U1,U2,V0,V1,V2 packing.
    pub uv_interleaved: [[f32; 2]; 3],
    pub flags: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Fce {
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub triangles: Vec<FceTriangle>,
    pub parts: Vec<FcePart>,
    pub dummies: Vec<[f32; 3]>,
    pub texture_pages: u32,
}

fn u32_at(b: &[u8], o: usize) -> Result<u32, AssetError> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn f32_at(b: &[u8], o: usize) -> Result<f32, AssetError> {
    b.get(o..o + 4)
        .map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(AssetError::Truncated)
}

fn name_at(b: &[u8], o: usize) -> String {
    let raw = &b[o..(o + 64).min(b.len())];
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..end]).trim().to_string()
}

pub fn parse(bytes: &[u8]) -> Result<Fce, AssetError> {
    if bytes.len() < FCE_HEADER_SIZE + 64 {
        return Err(AssetError::Truncated);
    }
    let h = &bytes[..FCE_HEADER_SIZE];
    let n_triangles = u32_at(h, 8)? as usize;
    let n_vertices = u32_at(h, 12)? as usize;
    let texture_pages = u32_at(h, 16)?;
    let vert_off = u32_at(h, 20)? as usize;
    let norm_off = u32_at(h, 24)? as usize;
    let tri_off = u32_at(h, 28)? as usize;
    let n_parts = (u32_at(h, 284)? as usize).min(64);
    if n_vertices > 1_000_000 || n_triangles > 1_000_000 {
        return Err(AssetError::BadValue("FCE table sizes"));
    }
    let vertex_start = FCE_HEADER_SIZE + vert_off;
    let normal_start = FCE_HEADER_SIZE + norm_off;
    let tri_start = FCE_HEADER_SIZE + tri_off;
    if tri_start + n_triangles * FCE_TRIANGLE_SIZE > bytes.len() {
        return Err(AssetError::Truncated);
    }

    let mut vertices = Vec::with_capacity(n_vertices);
    for i in 0..n_vertices {
        let o = vertex_start + i * 12;
        vertices.push([
            f32_at(bytes, o)?,
            f32_at(bytes, o + 4)?,
            f32_at(bytes, o + 8)?,
        ]);
    }
    let mut normals = Vec::with_capacity(n_vertices);
    for i in 0..n_vertices {
        let o = normal_start + i * 12;
        normals.push([
            f32_at(bytes, o)?,
            f32_at(bytes, o + 4)?,
            f32_at(bytes, o + 8)?,
        ]);
    }

    let mut parts = Vec::with_capacity(n_parts);
    for p in 0..n_parts {
        let first_vertex = u32_at(h, 1056 + 4 * p)?;
        let vertex_count = u32_at(h, 1312 + 4 * p)?;
        let first_triangle = u32_at(h, 1568 + 4 * p)?;
        let triangle_count = u32_at(h, 1824 + 4 * p)?;
        parts.push(FcePart {
            name: name_at(h, 3624 + p * 64),
            first_vertex,
            vertex_count,
            first_triangle,
            triangle_count,
            position: [
                f32_at(h, 288 + 12 * p)?,
                f32_at(h, 292 + 12 * p)?,
                f32_at(h, 296 + 12 * p)?,
            ],
        });
    }

    let mut triangles = Vec::with_capacity(n_triangles);
    // Map each triangle to its owning part (tables are contiguous, but clamp
    // against the real triangle count).
    let mut part_of_tri = vec![0usize; n_triangles];
    for (pi, part) in parts.iter().enumerate() {
        let a = (part.first_triangle as usize).min(n_triangles);
        let b = (a + part.triangle_count as usize).min(n_triangles);
        for slot in &mut part_of_tri[a..b] {
            *slot = pi;
        }
    }
    for t in 0..n_triangles {
        let o = tri_start + t * FCE_TRIANGLE_SIZE;
        let texture_page = u32_at(bytes, o)?;
        let local = [
            u32_at(bytes, o + 4)?,
            u32_at(bytes, o + 8)?,
            u32_at(bytes, o + 12)?,
        ];
        let part = &parts[part_of_tri[t]];
        let base = part.first_vertex;
        let flags = u32_at(bytes, o + 28)?;
        let uv = [
            [f32_at(bytes, o + 32)?, f32_at(bytes, o + 44)?],
            [f32_at(bytes, o + 36)?, f32_at(bytes, o + 48)?],
            [f32_at(bytes, o + 40)?, f32_at(bytes, o + 52)?],
        ];
        let uv_interleaved = [
            [f32_at(bytes, o + 32)?, f32_at(bytes, o + 36)?],
            [f32_at(bytes, o + 40)?, f32_at(bytes, o + 44)?],
            [f32_at(bytes, o + 48)?, f32_at(bytes, o + 52)?],
        ];
        let v = [base + local[0], base + local[1], base + local[2]];
        if v.iter().any(|&i| i as usize >= vertices.len()) {
            return Err(AssetError::BadValue("FCE vertex index"));
        }
        triangles.push(FceTriangle {
            texture_page,
            v,
            uv,
            uv_interleaved,
            flags,
        });
    }

    let n_dummies = (u32_at(h, 88)? as usize).min(16);
    let mut dummies = Vec::with_capacity(n_dummies);
    for d in 0..n_dummies {
        let o = 92 + d * 12;
        dummies.push([f32_at(h, o)?, f32_at(h, o + 4)?, f32_at(h, o + 8)?]);
    }

    Ok(Fce {
        vertices,
        normals,
        triangles,
        parts,
        dummies,
        texture_pages,
    })
}
