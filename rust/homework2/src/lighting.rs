use glam::Vec3;

pub struct Lighting {
    pub ambient: Vec3,
    pub directional_direction: Vec3,
    pub directional_intensity: Vec3,
    pub point_position: Vec3,
    pub point_intensity: Vec3,
    pub point_attenuation: Vec3,
    pub directional_enabled: bool,
    pub point_enabled: bool
}

impl Lighting {
    pub fn new(bounds: &crate::scene::BoundingBox) -> Self {
        let center = (bounds.min + bounds.max) * 0.5;
        let size = bounds.max - bounds.min;
        let radius = size.max_element() * 0.2;

        let mut lighting = Self {
            ambient: Vec3::splat(0.08),
            directional_direction: Vec3::new(1.0, -1.0, 0.0).normalize(),
            directional_intensity: Vec3::new(1.2, 1.1, 1.0),
            point_position: center,
            point_intensity: Vec3::new(1.2, 1.0, 0.7),
            point_attenuation: Vec3::new(1.0, 0.0, 1.0 / (radius * radius)),
            directional_enabled: true,
            point_enabled: true,
        };

        lighting.update(0.0, bounds);
        lighting
    }

    pub fn update(&mut self, time: f32, bounds: &crate::scene::BoundingBox) {
        let center = (bounds.min + bounds.max) * 0.5;

        let directional_angle = time * 0.2;
        let direction = Vec3::new(directional_angle.cos(), -1.0, directional_angle.sin()).normalize();
        self.directional_direction = direction;

        let point_angle = time * 0.5;
        self.point_position = center + Vec3::new(center.x + 70.0 + 1250.0 * point_angle.cos(), -500.0, center.z + 535.0 * point_angle.sin());
    }
}