//! `TR.FRD` track geometry parser.
//!
//! NFS4 has no `.TRK`/`.COL` files: the whole track (road mesh, props, AI
//! virtual road, lights, sounds) is serialised into one little-endian POD dump.
//! Layout verified against 29/29 shipped files by consuming the file to the
//! exact EOF (see `docs/ASSET_FORMATS.md` §3).
//!
//! ```text
//! 0x00  header[28]
//! 0x1c  u32 nBlocksMinus1     ((numVRoad + 7) / 8) == nBlocks
//! 0x20  u32 numVRoad
//! 0x24  VRoadBlock[numVRoad]          84 B
//!       TrkBlockHeader[nBlocks]       1512 B
//!       TrkBlock[nBlocks]             vertices, shading, polygons, objects
//!       XObjChunk x2 (global)         u32 count + objects
//! ```

use crate::AssetError;

pub const VROAD_BLOCK_SIZE: usize = 84;
pub const TRACK_BLOCK_HEADER_SIZE: usize = 1512;
pub const POLYGON_SIZE: usize = 13;
pub const XOBJ_HEADER_SIZE: usize = 52;

#[derive(Debug, Clone, Copy, Default)]
pub struct VRoad {
    pub ref_pt: [f32; 3],
    pub normal: [f32; 3],
    pub forward: [f32; 3],
    pub right: [f32; 3],
    pub left_wall: f32,
    pub right_wall: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Polygon {
    /// Vertex indices, relative to the owning block/object.
    pub v: [u16; 4],
    /// Low 11 bits index the track's FSH directory; bit 11 marks lane polys.
    pub texture: u16,
    pub texflags: u16,
    pub animflags: u8,
    /// Polygon chunk index 0..10 (material/LOD group).
    pub chunk: u8,
}

impl Polygon {
    pub fn texture_index(&self) -> u32 {
        (self.texture & 0x07FF) as u32
    }

    pub fn is_lane(&self) -> bool {
        self.texture & 0x0800 != 0
    }

    /// Triangulate this (possibly degenerate quad) polygon.
    pub fn triangles(&self) -> Vec<[u16; 3]> {
        let a = self.v;
        if a[3] == a[2] || a[3] == a[0] {
            vec![[a[0], a[1], a[2]]]
        } else {
            vec![[a[0], a[1], a[2]], [a[0], a[2], a[3]]]
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub kind: u32,
    pub index: u32,
    pub position: [f32; 3],
    pub vertices: Vec<[f32; 3]>,
    pub shading: Vec<u32>,
    pub polygons: Vec<Polygon>,
}

#[derive(Debug, Clone, Default)]
pub struct Block {
    pub vertices: Vec<[f32; 3]>,
    pub shading: Vec<u32>,
    pub polygons: Vec<Polygon>,
    pub objects: Vec<Object>,
    pub centre: [f32; 3],
    pub pt_min: [f32; 3],
    pub pt_max: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct Track {
    pub vroad: Vec<VRoad>,
    pub blocks: Vec<Block>,
    pub global_objects: Vec<Object>,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    fn need(&self, n: usize) -> Result<(), AssetError> {
        if self.pos + n > self.data.len() {
            return Err(AssetError::Truncated);
        }
        Ok(())
    }

    fn u32(&mut self) -> Result<u32, AssetError> {
        self.need(4)?;
        let v = u32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    fn f32(&mut self) -> Result<f32, AssetError> {
        Ok(f32::from_bits(self.u32()?))
    }

    #[allow(dead_code)]
    fn skip(&mut self, n: usize) -> Result<(), AssetError> {
        self.need(n)?;
        self.pos += n;
        Ok(())
    }

    fn vec3(&mut self) -> Result<[f32; 3], AssetError> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Header {
    sz: [u32; 11],
    n_vertices: u32,
    n_xobj: u32,
    n_polyobj: u32,
    n_sounds: u32,
    n_lights: u32,
    nobj: [u32; 4],
    n_polygons: u32,
    centre: [f32; 3],
    pt_min: [f32; 3],
    pt_max: [f32; 3],
}

pub fn parse(data: &[u8]) -> Result<Track, AssetError> {
    if data.len() < 36 || data[0] != 0x58 || data[1] != 0x00 || data[2] != 0xEF || data[3] != 0xBE {
        return Err(AssetError::BadMagic("TR.FRD"));
    }
    let n_blocks = u32::from_le_bytes(data[28..32].try_into().unwrap()) as usize + 1;
    let num_vroad = u32::from_le_bytes(data[32..36].try_into().unwrap()) as usize;
    if n_blocks == 0 || n_blocks > 4096 || num_vroad > 65536 {
        return Err(AssetError::BadValue("FRD block counts"));
    }
    if num_vroad.div_ceil(8) != n_blocks {
        log::warn!("FRD: ((numVRoad={num_vroad}+7)/8) != nBlocks={n_blocks}; continuing anyway");
    }

    let mut r = Reader::new(data, 36);
    let mut vroad = Vec::with_capacity(num_vroad);
    for _ in 0..num_vroad {
        let ref_pt = r.vec3()?;
        let normal = r.vec3()?;
        let forward = r.vec3()?;
        let right = r.vec3()?;
        let left_wall = r.f32()?;
        let right_wall = r.f32()?;
        r.skip(8 + 20)?;
        vroad.push(VRoad {
            ref_pt,
            normal,
            forward,
            right,
            left_wall,
            right_wall,
        });
    }

    let mut headers = Vec::with_capacity(n_blocks);
    for _ in 0..n_blocks {
        let start = r.pos;
        r.need(TRACK_BLOCK_HEADER_SIZE)?;
        let mut sz = [0u32; 11];
        for s in &mut sz {
            *s = r.u32()?;
        }
        r.pos = start + 88;
        let n_vertices = r.u32()?;
        let _hi = r.u32()?;
        let _lo = r.u32()?;
        let _med = r.u32()?;
        let _dup = r.u32()?;
        let _obj_vert = r.u32()?;
        r.pos = start + 120;
        let centre = r.vec3()?;
        r.pos = start + 1380;
        let mut nobj = [0u32; 4];
        for n in &mut nobj {
            *n = r.u32()?;
            r.u32()?;
        }
        r.pos = start + 1412;
        let n_polygons = r.u32()?;
        let pt_min = r.vec3()?;
        let pt_max = r.vec3()?;
        r.pos = start + 1448;
        let n_xobj = r.u32()?;
        r.u32()?;
        let n_polyobj = r.u32()?;
        r.u32()?;
        let n_sounds = r.u32()?;
        r.u32()?;
        let n_lights = r.u32()?;
        r.u32()?;
        r.pos = start + TRACK_BLOCK_HEADER_SIZE;
        headers.push(Header {
            sz,
            n_vertices,
            n_xobj,
            n_polyobj,
            n_sounds,
            n_lights,
            nobj,
            n_polygons,
            centre,
            pt_min,
            pt_max,
        });
    }

    let mut blocks = Vec::with_capacity(n_blocks);
    for h in headers {
        if h.n_vertices as usize > 200_000
            || h.n_polygons as usize > 200_000
            || h.sz.iter().any(|&s| s > 200_000)
        {
            return Err(AssetError::BadValue("FRD block counts"));
        }
        let mut block = Block {
            centre: h.centre,
            pt_min: h.pt_min,
            pt_max: h.pt_max,
            ..Default::default()
        };
        for _ in 0..h.n_vertices {
            block.vertices.push(r.vec3()?);
        }
        for _ in 0..h.n_vertices {
            block.shading.push(r.u32()?);
        }
        // POLYVROADDATA + RefExtraObject + RefExtraObject2 + Sound + Light
        r.skip(
            h.n_polygons as usize * 24
                + (h.n_xobj + h.n_polyobj) as usize * 20
                + (h.n_sounds + h.n_lights) as usize * 16,
        )?;
        for chunk in 0..11u32 {
            for _ in 0..h.sz[chunk as usize] {
                let mut poly = read_polygon(&mut r)?;
                poly.chunk = chunk as u8;
                block.polygons.push(poly);
            }
        }
        for chunk in 0..4 {
            let n = h.nobj[chunk] as usize;
            block.objects.extend(read_object_chunk(&mut r, n)?);
        }
        blocks.push(block);
    }

    let mut global_objects = Vec::new();
    for _ in 0..2 {
        if r.pos + 4 > data.len() {
            break;
        }
        let n = r.u32()? as usize;
        if n > 4096 {
            return Err(AssetError::BadValue("FRD global object count"));
        }
        global_objects.extend(read_object_chunk(&mut r, n)?);
    }

    if r.pos != data.len() {
        log::warn!(
            "FRD: parsed {} of {} bytes ({} trailing)",
            r.pos,
            data.len(),
            data.len() - r.pos
        );
    }

    Ok(Track {
        vroad,
        blocks,
        global_objects,
    })
}

fn read_polygon(r: &mut Reader<'_>) -> Result<Polygon, AssetError> {
    r.need(POLYGON_SIZE)?;
    let b = &r.data[r.pos..r.pos + POLYGON_SIZE];
    let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let p = Polygon {
        v: [u16_at(0), u16_at(2), u16_at(4), u16_at(6)],
        texture: u16_at(8),
        texflags: u16_at(10),
        animflags: b[12],
        chunk: 0,
    };
    r.pos += POLYGON_SIZE;
    Ok(p)
}

fn read_object_chunk(r: &mut Reader<'_>, n: usize) -> Result<Vec<Object>, AssetError> {
    if n == 0 {
        return Ok(Vec::new());
    }
    let mut headers = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = r.u32()?;
        let index = r.u32()?;
        let _unknown1 = r.u32()?;
        let position = r.vec3()?;
        let _size = r.u32()?;
        let _unknown2 = r.u32()?;
        let n_vertices = r.u32()?;
        let _u3a = r.u32()?;
        let _u3b = r.u32()?;
        let n_polygons = r.u32()?;
        let _unknown4 = r.u32()?;
        if n_vertices as usize > 200_000 || n_polygons as usize > 200_000 {
            return Err(AssetError::BadValue("FRD object counts"));
        }
        headers.push((kind, index, position, n_vertices, n_polygons));
    }
    let mut objects = Vec::with_capacity(n);
    for (kind, index, position, nv, np) in headers {
        let mut obj = Object {
            kind,
            index,
            position,
            ..Default::default()
        };
        match kind {
            3 => {
                // animated: u16 unknown, u8 type, u8 id, u16 keyframes, u16 delay
                r.need(8)?;
                let nk = u16::from_le_bytes([r.data[r.pos + 4], r.data[r.pos + 5]]) as usize;
                r.skip(8 + nk * 20)?;
            }
            6 => r.skip(72)?,
            _ => {}
        }
        for _ in 0..nv {
            obj.vertices.push(r.vec3()?);
        }
        for _ in 0..nv {
            obj.shading.push(r.u32()?);
        }
        for _ in 0..np {
            obj.polygons.push(read_polygon(r)?);
        }
        objects.push(obj);
    }
    Ok(objects)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0u8; 64]).is_err());
    }

    #[test]
    fn quad_triangulation() {
        let quad = Polygon {
            v: [0, 1, 2, 3],
            ..Default::default()
        };
        assert_eq!(quad.triangles().len(), 2);
        let tri = Polygon {
            v: [0, 1, 2, 2],
            ..Default::default()
        };
        assert_eq!(tri.triangles().len(), 1);
    }
}
