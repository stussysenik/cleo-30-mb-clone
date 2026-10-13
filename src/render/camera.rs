/// 3D camera for viewing the garment.
///
/// Orbit camera: rotates around a target point, zoomable.
/// Simple and intuitive for fashion viewing.

use glam::{Mat4, Vec3};

pub struct Camera3D {
    /// Point the camera looks at.
    pub target: Vec3,
    /// Distance from target.
    pub distance: f32,
    /// Horizontal rotation (radians).
    pub yaw: f32,
    /// Vertical rotation (radians).
    pub pitch: f32,
    /// Field of view (radians).
    pub fov: f32,
    /// Aspect ratio.
    pub aspect: f32,
    /// Near clip plane.
    pub near: f32,
    /// Far clip plane.
    pub far: f32,
}

impl Camera3D {
    pub fn new() -> Self {
        Self {
            target: Vec3::new(0.0, 0.0, 0.0),
            distance: 8.0,
            yaw: 0.0,
            pitch: 0.3,
            fov: 45f32.to_radians(),
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 100.0,
        }
    }

    /// Get the camera position in world space.
    pub fn position(&self) -> Vec3 {
        Vec3::new(
            self.target.x + self.distance * self.pitch.cos() * self.yaw.cos(),
            self.target.y + self.distance * self.pitch.sin(),
            self.target.z + self.distance * self.pitch.cos() * self.yaw.sin(),
        )
    }

    /// Get the view matrix.
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.position(), self.target, Vec3::Y)
    }

    /// Get the projection matrix.
    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov, self.aspect, self.near, self.far)
    }

    /// Combined view-projection matrix.
    pub fn view_projection(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    /// Orbit the camera by the given delta angles.
    pub fn orbit(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw += delta_yaw;
        self.pitch = (self.pitch + delta_pitch).clamp(-1.5, 1.5);
    }

    /// Zoom by changing distance.
    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance * (1.0 + delta * 0.1)).clamp(2.0, 30.0);
    }
}
