use std::time::Instant;
use glam::Vec3;
use wgpu_app::{KeyCode, MouseButton, WgpuApp, WgpuState};
use crate::camera::Camera;
use crate::lighting::Lighting;
use crate::renderer::Renderer;
use crate::scene::{Material, Scene};

pub(crate) struct Homework {
    scene: Scene,
    camera: Camera,
    renderer: Renderer,
    last_frame: Instant,
    lighting: Lighting,
    light_time: f32,
    lights_paused: bool
}

impl WgpuApp for Homework {
    fn new(app: &WgpuState) -> Self {
        let path = std::env::args_os().nth(1).expect("Укажите путь к .obj");
        let material_layout = Material::create_layout(&app.device);
        let scene = Scene::load(&app.device, &std::path::PathBuf::from(path), &app.queue, &material_layout).expect("Не удалось загрузить сцену");
        let lighting = Lighting::new(&scene.bounds);
        let center = (scene.bounds.min + scene.bounds.max) * 0.5;
        let size = (scene.bounds.max - scene.bounds.min).max_element();
        let camera = Camera {
            position: center + Vec3::new(0.0, 0.0, size),
            horizontal_angle: 0.0,
            vertical_angle: 0.0,
            fov_y: 60.0_f32.to_radians(),
            near: size * 0.001,
            far: size * 5.0,
            speed: size * 0.2,
        };
        let last_frame = Instant::now();

        let renderer = Renderer::new(&app, &camera, &material_layout, &lighting, &scene.bounds);

        Self{ scene, camera, renderer, last_frame, lighting, light_time: 0.0, lights_paused: false }
    }

    fn on_mousemove(&mut self, app: &mut WgpuState, dx: f32, dy: f32) {
        if app.mousedown.contains(&wgpu_app::MouseButton::Right) {
            self.camera.rotate(dx, dy);
        }
    }

    fn on_mousedown(&mut self, app: &mut WgpuState, button: MouseButton) {
        if button == MouseButton::Right {
            app.grab_mouse(true);
        }
    }

    fn on_mouseup(&mut self, app: &mut WgpuState, button: MouseButton) {
        if button == MouseButton::Right {
            app.grab_mouse(false);
        }
    }

    fn on_keyup(&mut self, app: &mut WgpuState, key: KeyCode) {
        if key == wgpu_app::KeyCode::Space {
            self.lights_paused = !self.lights_paused;
        }

        if key == wgpu_app::KeyCode::Digit1 {
            self.lighting.directional_enabled = !self.lighting.directional_enabled;
        }

        if key == wgpu_app::KeyCode::Digit2 {
            self.lighting.point_enabled = !self.lighting.point_enabled;
        }
    }

    fn redraw(&mut self, app: &mut WgpuState) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;

        if !self.lights_paused {
            self.light_time += dt;
        }
        self.lighting.update(self.light_time, &self.scene.bounds);

        self.camera.update(app, dt);
        self.renderer.render(app, &self.scene, &self.camera, &self.lighting);
    }
}