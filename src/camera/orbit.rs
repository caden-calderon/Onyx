use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct CameraFrame {
    pub view_proj: [[f32; 4]; 4],
    pub position: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct OrbitCamera {
    target: Vec3,
    radius: f32,
    yaw: f32,
    pitch: f32,
    fovy_radians: f32,
    z_near: f32,
    z_far: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            radius: 17.5,
            yaw: 0.72,
            pitch: 0.55,
            fovy_radians: 45.0_f32.to_radians(),
            z_near: 0.05,
            z_far: 200.0,
        }
    }
}

impl OrbitCamera {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn orbit_pixels(&mut self, delta_x: f32, delta_y: f32) {
        const ORBIT_SPEED: f32 = 0.006;
        self.yaw -= delta_x * ORBIT_SPEED;
        self.pitch = (self.pitch + delta_y * ORBIT_SPEED).clamp(-1.35, 1.35);
    }

    pub fn pan_pixels(&mut self, delta_x: f32, delta_y: f32) {
        let (_, right, up) = self.eye_basis();
        let world_per_pixel = self.radius * 0.00125;
        self.target += (-right * delta_x + up * delta_y) * world_per_pixel;
    }

    pub fn zoom_scroll(&mut self, scroll_units: f32) {
        let scale = (-scroll_units * 0.08).exp();
        self.radius = (self.radius * scale).clamp(2.5, 80.0);
    }

    pub fn frame(&self, aspect_ratio: f32) -> CameraFrame {
        let (eye, right, up) = self.eye_basis();

        let view = Mat4::look_at_rh(eye, self.target, up);
        let projection =
            Mat4::perspective_rh(self.fovy_radians, aspect_ratio, self.z_near, self.z_far);
        let view_proj = projection * view;

        CameraFrame {
            view_proj: view_proj.to_cols_array_2d(),
            position: [eye.x, eye.y, eye.z, 1.0],
            right: [right.x, right.y, right.z, 0.0],
            up: [up.x, up.y, up.z, 0.0],
        }
    }

    fn eye_basis(&self) -> (Vec3, Vec3, Vec3) {
        let pitch = self.pitch.clamp(-1.45, 1.45);
        let eye = self.target
            + Vec3::new(
                self.radius * pitch.cos() * self.yaw.sin(),
                self.radius * pitch.sin(),
                self.radius * pitch.cos() * self.yaw.cos(),
            );

        let forward = (self.target - eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward).normalize();

        (eye, right, up)
    }
}
