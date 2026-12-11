//! Listener-relative gain and pan for positional sounds.
//!
//! Deliberately simple (no reverb/occlusion yet): distance attenuation plus
//! equal-power pan from the listener's right vector. The mixer only needs the
//! resulting `(gain, pan)`, which keeps this pure and unit-testable.

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: Vec3) -> Vec3 {
    let len = dot(a, a).sqrt();
    if len <= f32::EPSILON {
        [0.0, 0.0, 0.0]
    } else {
        [a[0] / len, a[1] / len, a[2] / len]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Listener {
    pub position: Vec3,
    /// Unit forward vector.
    pub forward: Vec3,
    /// Unit right vector.
    pub right: Vec3,
}

impl Listener {
    /// `forward` and `right` are normalized by the constructor; pass the
    /// camera basis so the handedness matches the renderer.
    pub fn new(position: Vec3, forward: Vec3, right: Vec3) -> Self {
        Self {
            position,
            forward: norm(forward),
            right: norm(right),
        }
    }
}

/// Distance attenuation in `[0, 1]` (1 at/inside `near`, 0 at/beyond `far`).
pub fn distance_gain(distance: f32, near: f32, far: f32) -> f32 {
    if distance <= near {
        return 1.0;
    }
    if distance >= far || far <= near {
        return 0.0;
    }
    let t = (distance - near) / (far - near);
    (1.0 - t) * (1.0 - t)
}

/// Compute `(gain, pan)` for a source; `pan` in `[-1, 1]`.
pub fn spatial_gain_pan(listener: &Listener, source: Vec3, near: f32, far: f32) -> (f32, f32) {
    let d = sub(source, listener.position);
    let distance = dot(d, d).sqrt();
    let gain = distance_gain(distance, near, far);
    let lateral = if distance > f32::EPSILON {
        dot(norm(d), listener.right).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    (gain, lateral)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listener() -> Listener {
        Listener::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
    }

    #[test]
    fn source_at_listener_is_full_gain_centered() {
        let (g, p) = spatial_gain_pan(&listener(), [0.0, 0.0, 0.0], 1.0, 100.0);
        assert_eq!(g, 1.0);
        assert_eq!(p, 0.0);
    }

    #[test]
    fn right_source_pans_right() {
        let (g, p) = spatial_gain_pan(&listener(), [5.0, 0.0, 0.0], 1.0, 100.0);
        assert!(g > 0.0);
        assert!(p > 0.2, "pan {p}");
    }

    #[test]
    fn far_source_is_quieter() {
        let near = spatial_gain_pan(&listener(), [0.0, 0.0, 10.0], 1.0, 100.0).0;
        let far = spatial_gain_pan(&listener(), [0.0, 0.0, 80.0], 1.0, 100.0).0;
        assert!(far < near);
        assert!(far > 0.0);
    }

    #[test]
    fn beyond_far_is_silent() {
        assert_eq!(distance_gain(150.0, 1.0, 100.0), 0.0);
    }

    #[test]
    fn behind_source_does_not_pan_sideways() {
        let (_, p) = spatial_gain_pan(&listener(), [0.0, 0.0, -10.0], 1.0, 100.0);
        assert!(p.abs() < 0.01, "pan {p}");
    }
}
