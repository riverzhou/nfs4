//! GPU THRASH backend for the retail driver.
//!
//! The retail driver is a Vulkan renderer (see `docs/VULKANA_SOURCE_REPORT.md`).
//! This module routes the THRASH API to the ash-based GPU renderer in
//! `nfs4-gfx` instead of the old CPU shadow rasterizer.  The swapchain is the
//! game's window client area; the engine canvas (video mode) is mapped into it
//! with a centered aspect-fit viewport, so 4:3 menus are pillarboxed and 16:9
//! race modes fill the window.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use nfs4_gfx::{Rvx, Texture, ThrashDriver};

#[derive(Clone, Copy)]
struct TexInfo {
    tex: Texture,
    width: u32,
    height: u32,
    format: u32,
}

struct Gpu {
    driver: ThrashDriver,
    hwnd: isize,
    mode_w: u32,
    mode_h: u32,
    sx: f32,
    sy: f32,
    frame_active: bool,
    material: u32,
    textures: HashMap<u32, TexInfo>,
    next_handle: u32,
    current_handle: u32,
    cursor_tex: Option<Texture>,
}

thread_local! {
    static GPU: RefCell<Option<Gpu>> = const { RefCell::new(None) };
    static MODE: Cell<(u32, u32)> = const { Cell::new((640, 480)) };
    static GPU_FAILED: Cell<bool> = const { Cell::new(false) };
}

pub fn set_mode(width: u32, height: u32) {
    MODE.with(|m| m.set((width, height)));
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.update_layout();
        }
    });
}

pub fn is_active() -> bool {
    GPU.with(|g| g.borrow().is_some())
}

fn fit(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (u32, u32, u32, u32) {
    let sa = src_w as f32 / src_h as f32;
    let da = dst_w as f32 / dst_h as f32;
    if sa > da {
        let dw = dst_w;
        let dh = (dst_w as f32 / sa).round().max(1.0) as u32;
        (0, (dst_h.saturating_sub(dh)) / 2, dw, dh)
    } else {
        let dh = dst_h;
        let dw = (dst_h as f32 * sa).round().max(1.0) as u32;
        ((dst_w.saturating_sub(dw)) / 2, 0, dw, dh)
    }
}

fn layout(
    driver: &ThrashDriver,
    mode_w: u32,
    mode_h: u32,
) -> (u32, u32, u32, u32, f32, f32) {
    let (dw, dh) = driver.extent();
    let (x, y, w, h) = fit(mode_w.max(1), mode_h.max(1), dw.max(1), dh.max(1));
    (
        x,
        y,
        w,
        h,
        w as f32 / mode_w.max(1) as f32,
        h as f32 / mode_h.max(1) as f32,
    )
}

fn ensure() -> bool {
    if GPU.with(|g| g.borrow().is_some()) {
        return true;
    }
    if GPU_FAILED.with(|f| f.get()) {
        return false;
    }
    let Some(hwnd) = crate::win32::game_hwnd() else {
        return false;
    };
    let Some((cw, ch)) = crate::win32::client_size() else {
        return false;
    };
    let (mode_w, mode_h) = MODE.with(|m| m.get());
    match ThrashDriver::new_win32(hwnd, cw, ch) {
        Ok(driver) => {
            let (x, y, w, h, sx, sy) = layout(&driver, mode_w, mode_h);
            let mut gpu = Gpu {
                driver,
                hwnd,
                mode_w,
                mode_h,
                sx,
                sy,
                frame_active: false,
                material: 0,
                textures: HashMap::new(),
                next_handle: 4096,
                current_handle: 0,
                cursor_tex: None,
            };
            gpu.driver.set_logical_rect(x, y, w, h);
            gpu.driver.set_clear_color(0);
            crate::win32::enable_alt_tab(hwnd);
            crate::log_line(format!(
                "gpu: Vulkan renderer ready hwnd={hwnd:#x} surface={cw}x{ch} mode={mode_w}x{mode_h} viewport={x},{y} {w}x{h}"
            ));
            GPU.with(|g| *g.borrow_mut() = Some(gpu));
            true
        }
        Err(e) => {
            GPU_FAILED.with(|f| f.set(true));
            crate::log_line(format!("gpu: renderer creation failed: {e:#}"));
            false
        }
    }
}

impl Gpu {
    fn update_layout(&mut self) {
        let (mode_w, mode_h) = MODE.with(|m| m.get());
        self.mode_w = mode_w;
        self.mode_h = mode_h;
        let (x, y, w, h, sx, sy) = layout(&self.driver, mode_w, mode_h);
        self.sx = sx;
        self.sy = sy;
        self.driver.set_logical_rect(x, y, w, h);
        let (sw, sh) = self.driver.extent();
        crate::log_line(format!(
            "gpu: layout mode={mode_w}x{mode_h} surface={sw}x{sh} viewport={x},{y} {w}x{h} sx={sx:.4} sy={sy:.4}"
        ));
    }

    fn ensure_frame(&mut self) {
        if self.frame_active {
            return;
        }
        self.driver.set_clear_color(self.material);
        self.driver.clear_window();
        match self.driver.begin_frame() {
            Ok(true) => self.frame_active = true,
            Ok(false) => {}
            Err(e) => crate::log_line(format!("gpu: begin_frame failed: {e:#}")),
        }
    }

    fn scaled(&self, verts: &[Rvx]) -> Vec<Rvx> {
        verts
            .iter()
            .map(|v| Rvx {
                x: v.x * self.sx,
                y: v.y * self.sy,
                ..*v
            })
            .collect()
    }

    fn draw_mesh(&mut self, verts: &[Rvx], indices: &[u32]) {
        if verts.is_empty() || indices.is_empty() {
            return;
        }
        self.ensure_frame();
        if !self.frame_active {
            return;
        }
        let scaled = self.scaled(verts);
        if let Err(e) = self.driver.draw_mesh(&scaled, indices, [1.0; 4]) {
            crate::log_line(format!("gpu: draw failed: {e:#}"));
        }
    }

    fn set_texture_handle(&mut self, handle: u32) {
        self.current_handle = handle;
        let tex = self.textures.get(&handle).map(|t| t.tex);
        self.driver.set_texture(tex);
    }

    fn talloc(&mut self, w: u32, h: u32, fmt: u32) -> u32 {
        match self.driver.alloc_texture_empty(w.max(1), h.max(1)) {
            Ok(tex) => {
                let handle = self.next_handle;
                self.next_handle += 1;
                self.textures.insert(
                    handle,
                    TexInfo {
                        tex,
                        width: w.max(1),
                        height: h.max(1),
                        format: fmt,
                    },
                );
                handle
            }
            Err(e) => {
                crate::log_line(format!("gpu: talloc failed: {e:#}"));
                0
            }
        }
    }

    fn tupdate(&mut self, handle: u32, pixels: usize, palette: usize) {
        let Some(info) = self.textures.get(&handle).cloned() else {
            return;
        };
        if pixels == 0 {
            return;
        }
        let rgba = decode_texture(
            info.format,
            info.width,
            info.height,
            pixels as *const u8,
            palette as *const u32,
        );
        if let Err(e) = self
            .driver
            .update_texture(info.tex, info.width, info.height, &rgba)
        {
            crate::log_line(format!("gpu: tupdate failed: {e:#}"));
        }
    }

    fn ensure_cursor_texture(&mut self) -> Option<Texture> {
        if let Some(t) = self.cursor_tex {
            return Some(t);
        }
        const CURSOR: [&[u8]; 16] = [
            b"X..........",
            b"XX.........",
            b"X#X........",
            b"X##X.......",
            b"X###X......",
            b"X####X.....",
            b"X#####X....",
            b"X######X...",
            b"X#######X..",
            b"X########X.",
            b"X#####XXXXX",
            b"X##X#X.....",
            b"X#X.X#X....",
            b"XX..X#X....",
            b"X....X#X...",
            b".....XX....",
        ];
        let mut rgba = [0u8; 16 * 16 * 4];
        for (y, row) in CURSOR.iter().enumerate() {
            for (x, ch) in row.iter().enumerate() {
                let o = (y * 16 + x) * 4;
                match ch {
                    b'X' => {
                        rgba[o] = 40;
                        rgba[o + 1] = 95;
                        rgba[o + 2] = 135;
                        rgba[o + 3] = 255;
                    }
                    b'#' => {
                        rgba[o] = 195;
                        rgba[o + 1] = 235;
                        rgba[o + 2] = 255;
                        rgba[o + 3] = 255;
                    }
                    _ => {}
                }
            }
        }
        let tex = self.driver.alloc_texture_empty(16, 16).ok()?;
        self.driver.update_texture(tex, 16, 16, &rgba).ok()?;
        self.cursor_tex = Some(tex);
        Some(tex)
    }

    fn draw_software_cursor(&mut self) {
        if self.mode_w > 1024 || self.mode_h > 768 {
            return;
        }
        let Some((cx, cy)) = crate::win32::cursor_client_pos() else {
            return;
        };
        let Some((sw, sh)) = crate::win32::client_size() else {
            return;
        };
        if cx < 0 || cy < 0 || cx >= sw as i32 || cy >= sh as i32 {
            return;
        }
        let Some(tex) = self.ensure_cursor_texture() else {
            return;
        };
        if !self.frame_active {
            return;
        }
        let (vx, vy, vw, vh, _, _) = layout(&self.driver, self.mode_w, self.mode_h);
        self.driver.set_logical_rect(0, 0, sw.max(1), sh.max(1));
        self.driver.set_state(2, 0);
        self.driver.set_state(4, 0);
        self.driver.set_state(10, 2);
        self.driver.set_texture(Some(tex));
        let x = cx as f32;
        let y = cy as f32;
        let s = 32.0f32.max(sw as f32 / 60.0);
        let verts = [
            Rvx { x, y, z: 0.0, rhw: 1.0, color: 0xffff_ffff, specular: 0xffff_ffff, u: 0.0, v: 0.0 },
            Rvx { x: x + s, y, z: 0.0, rhw: 1.0, color: 0xffff_ffff, specular: 0xffff_ffff, u: 1.0, v: 0.0 },
            Rvx { x: x + s, y: y + s, z: 0.0, rhw: 1.0, color: 0xffff_ffff, specular: 0xffff_ffff, u: 1.0, v: 1.0 },
            Rvx { x, y: y + s, z: 0.0, rhw: 1.0, color: 0xffff_ffff, specular: 0xffff_ffff, u: 0.0, v: 1.0 },
        ];
        let _ = self.driver.draw_mesh(&verts, &[0, 1, 2, 0, 2, 3], [1.0; 4]);
        self.driver.set_texture(None);
        self.driver.set_logical_rect(vx, vy, vw, vh);
    }

    fn clear(&mut self) {
        self.update_layout();
        self.ensure_frame();
    }

    fn present(&mut self) {
        if !self.frame_active {
            return;
        }
        self.draw_software_cursor();
        if let Err(e) = self.driver.end_frame() {
            crate::log_line(format!("gpu: end_frame failed: {e:#}"));
        }
        self.frame_active = false;
    }
}

fn read_vertices(ptr: usize, count: usize) -> Vec<Rvx> {
    if ptr == 0 || count == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const Rvx, count).to_vec() }
}

fn read_indices(ptr: usize, count: usize) -> Vec<u32> {
    if ptr == 0 || count == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(ptr as *const u32, count).to_vec() }
}

fn indices_for_indexed(ptr: usize, count: usize, verts: usize) -> Option<(Vec<Rvx>, Vec<u32>)> {
    let idx = read_indices(ptr, count);
    if idx.is_empty() {
        return None;
    }
    let max = idx.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return None;
    }
    Some((read_vertices(verts, max + 1), idx))
}

pub fn window(_index: u32) -> u32 {
    ensure();
    1
}

pub fn clearwindow() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.clear();
        }
    });
    true
}

pub fn pageflip() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.present();
        }
    });
    true
}

pub fn set_videomode(w: u32, h: u32) {
    set_mode(w, h);
    if !is_active() {
        ensure();
    }
}

pub fn setstate(key: u32, value: u32) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            if key == 3 {
                gpu.material = value;
                gpu.driver.set_clear_color(value);
            }
            if key == 1 {
                gpu.set_texture_handle(value);
            }
            gpu.driver.set_state(key, value);
        }
    });
    true
}

pub fn getstate(key: u32) -> Option<u32> {
    if !is_active() {
        return None;
    }
    GPU.with(|g| g.borrow().as_ref().map(|gpu| gpu.driver.get_state(key)))
}

pub fn settexture(handle: u32) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.set_texture_handle(handle);
        }
    });
    true
}

pub fn talloc(w: u32, h: u32, fmt: u32) -> Option<u32> {
    if !ensure() {
        return None;
    }
    GPU.with(|g| g.borrow_mut().as_mut().map(|gpu| gpu.talloc(w, h, fmt)))
}

pub fn tupdate(handle: u32, pixels: usize, palette: usize) -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.tupdate(handle, pixels, palette);
            true
        } else {
            false
        }
    })
}

pub fn treset() -> bool {
    if !ensure() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.driver.reset_textures();
            gpu.driver.set_texture(None);
            gpu.textures.clear();
            gpu.next_handle = 4096;
            gpu.current_handle = 0;
        }
    });
    true
}

pub fn tfree(handle: u32) -> bool {
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.textures.remove(&handle);
            if gpu.current_handle == handle {
                gpu.driver.set_texture(None);
                gpu.current_handle = 0;
            }
        }
    });
    true
}

pub fn draw_quad(a: usize, b: usize, c: usize, d: usize) -> bool {
    if !ensure() {
        return false;
    }
    let mut v = Vec::with_capacity(4);
    for p in [a, b, c, d] {
        let s = read_vertices(p, 1);
        if s.is_empty() {
            return false;
        }
        v.push(s[0]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &[0, 1, 2, 0, 2, 3]);
        }
    });
    true
}

pub fn draw_tri(a: usize, b: usize, c: usize) -> bool {
    if !ensure() {
        return false;
    }
    let mut v = Vec::with_capacity(3);
    for p in [a, b, c] {
        let s = read_vertices(p, 1);
        if s.is_empty() {
            return false;
        }
        v.push(s[0]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &[0, 1, 2]);
        }
    });
    true
}

pub fn draw_trimesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let Some((v, idx)) = indices_for_indexed(indices, count as usize * 3, verts) else {
        return false;
    };
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_quadmesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let raw = read_indices(indices, count as usize * 4);
    if raw.is_empty() {
        return false;
    }
    let max = raw.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return false;
    }
    let v = read_vertices(verts, max + 1);
    let mut tri = Vec::with_capacity(count as usize * 6);
    for q in raw.chunks_exact(4) {
        tri.extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &tri);
        }
    });
    true
}

pub fn draw_trifan(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    let mut idx = Vec::with_capacity(count as usize * 3);
    for i in 1..=count {
        idx.extend_from_slice(&[0, i, i + 1]);
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_tristrip(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    let mut idx = Vec::with_capacity(count as usize * 3);
    for i in 0..count {
        if i % 2 == 0 {
            idx.extend_from_slice(&[i, i + 1, i + 2]);
        } else {
            idx.extend_from_slice(&[i, i + 2, i + 1]);
        }
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.draw_mesh(&v, &idx);
        }
    });
    true
}

pub fn draw_line(a: usize, b: usize) -> bool {
    if !ensure() {
        return false;
    }
    let va = read_vertices(a, 1);
    let vb = read_vertices(b, 1);
    if va.is_empty() || vb.is_empty() {
        return false;
    }
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                let _ = gpu.driver.draw_line(
                    va[0].x,
                    va[0].y,
                    vb[0].x,
                    vb[0].y,
                    1.0,
                    va[0].color,
                    [1.0; 4],
                );
            }
        }
    });
    true
}

pub fn draw_linestrip(count: u32, verts: usize) -> bool {
    if !ensure() {
        return false;
    }
    let v = read_vertices(verts, count as usize + 2);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                for i in 0..count as usize {
                    if i + 1 < v.len() {
                        let _ = gpu.driver.draw_line(
                            v[i].x,
                            v[i].y,
                            v[i + 1].x,
                            v[i + 1].y,
                            1.0,
                            v[i].color,
                            [1.0; 4],
                        );
                    }
                }
            }
        }
    });
    true
}

pub fn draw_linemesh(count: u32, verts: usize, indices: usize) -> bool {
    if !ensure() {
        return false;
    }
    let raw = read_indices(indices, count as usize * 2);
    if raw.is_empty() {
        return false;
    }
    let max = raw.iter().copied().max().unwrap_or(0) as usize;
    if max >= 1_000_000 {
        return false;
    }
    let v = read_vertices(verts, max + 1);
    GPU.with(|g| {
        if let Some(gpu) = g.borrow_mut().as_mut() {
            gpu.ensure_frame();
            if gpu.frame_active {
                for pair in raw.chunks_exact(2) {
                    let a = pair[0] as usize;
                    let b = pair[1] as usize;
                    if a < v.len() && b < v.len() {
                        let _ = gpu.driver.draw_line(
                            v[a].x,
                            v[a].y,
                            v[b].x,
                            v[b].y,
                            1.0,
                            v[a].color,
                            [1.0; 4],
                        );
                    }
                }
            }
        }
    });
    true
}

// ---------------------------------------------------------------- textures

fn rd16(p: *const u8, i: usize) -> u16 {
    unsafe { u16::from_le_bytes([*p.add(i * 2), *p.add(i * 2 + 1)]) }
}

fn expand5(x: u16) -> u8 {
    ((x as u32 * 255 + 15) / 31) as u8
}

fn expand6(x: u16) -> u8 {
    ((x as u32 * 255 + 31) / 63) as u8
}

fn expand4(x: u16) -> u8 {
    (x as u8) * 17
}

fn decode_texture(fmt: u32, w: u32, h: u32, pixels: *const u8, palette: *const u32) -> Vec<u8> {
    let n = w as usize * h as usize;
    let mut out = vec![0u8; n * 4];
    match fmt {
        2 => {
            for i in 0..n {
                let idx = unsafe { *pixels.add(i) } as usize;
                let c = if palette.is_null() {
                    0xFF00_0000 | (idx as u32) * 0x0001_0101
                } else {
                    unsafe { *palette.add(idx) }
                };
                out[i * 4] = ((c >> 16) & 0xFF) as u8;
                out[i * 4 + 1] = ((c >> 8) & 0xFF) as u8;
                out[i * 4 + 2] = (c & 0xFF) as u8;
                out[i * 4 + 3] = ((c >> 24) & 0xFF) as u8;
            }
        }
        3 | 4 | 7 | 11 => {
            for i in 0..n {
                let v = rd16(pixels, i);
                let (r, g, b, a) = match fmt {
                    3 => {
                        let (r, g, b) = ((v >> 10) & 31, (v >> 5) & 31, v & 31);
                        let a = if v & 0x8000 != 0 { 255 } else { 0 };
                        (expand5(r), expand5(g), expand5(b), a)
                    }
                    4 => {
                        let (r, g, b) = ((v >> 11) & 31, (v >> 5) & 63, v & 31);
                        (expand5(r), expand6(g), expand5(b), 255)
                    }
                    7 => {
                        // Retail upload path for format 7 replicates the high
                        // nibble into alpha (A4R4G4B4); the 32x32 menu glow
                        // strip is an alpha mask.
                        let a = (v >> 12) & 15;
                        let (r, g, b) = ((v >> 8) & 15, (v >> 4) & 15, v & 15);
                        (expand4(r), expand4(g), expand4(b), expand4(a))
                    }
                    _ => {
                        let a = if v & 0x8000 != 0 { 255 } else { 0 };
                        let (r, g, b) = ((v >> 10) & 31, (v >> 5) & 31, v & 31);
                        (expand5(r), expand5(g), expand5(b), a)
                    }
                };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = a;
            }
        }
        5 => {
            for i in 0..n {
                let b = unsafe { *pixels.add(i * 3) };
                let g = unsafe { *pixels.add(i * 3 + 1) };
                let r = unsafe { *pixels.add(i * 3 + 2) };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = 255;
            }
        }
        6 => {
            for i in 0..n {
                let b = unsafe { *pixels.add(i * 4) };
                let g = unsafe { *pixels.add(i * 4 + 1) };
                let r = unsafe { *pixels.add(i * 4 + 2) };
                let a = unsafe { *pixels.add(i * 4 + 3) };
                out[i * 4] = r;
                out[i * 4 + 1] = g;
                out[i * 4 + 2] = b;
                out[i * 4 + 3] = a;
            }
        }
        8 => {
            for i in 0..n {
                let v = unsafe { *pixels.add(i) };
                let a = (v >> 4) * 17;
                let l = (v & 15) * 17;
                out[i * 4] = l;
                out[i * 4 + 1] = l;
                out[i * 4 + 2] = l;
                out[i * 4 + 3] = a;
            }
        }
        _ => {
            for i in 0..n {
                out[i * 4 + 3] = 255;
            }
        }
    }
    out
}
