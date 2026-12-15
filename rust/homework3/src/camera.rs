use glam::{Mat4, Vec3};

pub struct Camera {
    pub position: glam::Vec3,
    pub horizontal_angle: f32,
    pub vertical_angle: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub speed: f32
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let x = self.horizontal_angle.sin() * self.vertical_angle.cos();
        let y = self.vertical_angle.sin();
        let z = -self.horizontal_angle.cos() * self.vertical_angle.cos();

        Vec3::new(x, y, z)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_to_rh(self.position, self.forward(), Vec3::Y)
    }

    pub fn projection(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(self.fov_y, aspect, self.near, self.far)
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * self.view()
    }

    pub fn update(&mut self, app: &wgpu_app::WgpuState, dt: f32) {
        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize();
        let mut movement = Vec3::ZERO;

        if app.keydown.contains(&wgpu_app::KeyCode::KeyW) {
            movement += forward;
        }
        if app.keydown.contains(&wgpu_app::KeyCode::KeyS) {
            movement -= forward;
        }
        if app.keydown.contains(&wgpu_app::KeyCode::KeyD) {
            movement += right;
        }
        if app.keydown.contains(&wgpu_app::KeyCode::KeyA) {
            movement -= right;
        }
        if app.keydown.contains(&wgpu_app::KeyCode::ShiftLeft) {
            movement += Vec3::Y;
        }
        if app.keydown.contains(&wgpu_app::KeyCode::ControlLeft) {
            movement -= Vec3::Y;
        }

        self.position += movement.normalize_or_zero() * self.speed * dt;
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        const SENSIVITY: f32 = 0.002;

        self.horizontal_angle += dx * SENSIVITY;
        self.vertical_angle -= dy * SENSIVITY;

        self.vertical_angle = self.vertical_angle.clamp(-1.55, 1.55);
    }

    pub fn frustum_corners(&self, aspect: f32) -> [Vec3; 8] {
        let inverse = self.view_projection(aspect).inverse();

        let corners = [
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(1.0, -1.0, 1.0),
            Vec3::new(-1.0, 1.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0)
        ].map(|corner| {
            let world = inverse * corner.extend(1.0);
            world.truncate() / world.w
        });

        corners
    }
}