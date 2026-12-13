//! Camera used by the viewer/engine (first person, WASD + mouse).

use glam::camera::rh::{proj::vulkan, view};
use glam::{Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 8.0),
            yaw: 0.0,
            pitch: -0.1,
            fov_y: 60f32.to_radians(),
            near: std::env::var("NFS4_NEAR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.1),
            far: std::env::var("NFS4_FAR")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8000.0),
        }
    }
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(self.yaw.sin() * cp, self.pitch.sin(), -self.yaw.cos() * cp).normalize_or_zero()
    }

    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin())
    }

    pub fn view(&self) -> Mat4 {
        view::look_at_mat4(self.position, self.position + self.forward(), Vec3::Y)
    }

    /// Vulkan-style projection (depth 0..1).
    pub fn projection(&self, aspect: f32) -> Mat4 {
        vulkan::perspective(self.fov_y, aspect, self.near, self.far)
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * self.view()
    }

    pub fn look(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.yaw += yaw_delta;
        self.pitch = (self.pitch + pitch_delta).clamp(-1.5, 1.5);
    }

    pub fn move_local(&mut self, forward: f32, right: f32, up: f32, speed: f32) {
        let f = self.forward();
        let r = self.right();
        self.position += f * forward * speed + r * right * speed + Vec3::Y * up * speed;
    }
}
