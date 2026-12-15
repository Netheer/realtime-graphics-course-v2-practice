use std::time::Instant;
use glam::Vec3;
use wgpu_app::{MouseButton, WgpuApp, WgpuState};
use crate::camera::Camera;
use crate::renderer::Renderer;
use crate::scene::Scene;

pub(crate) struct Homework {
    camera: Camera,
    last_frame: Instant,
    scene: Scene,
    renderer: Renderer
}

impl WgpuApp for Homework {
    fn new(app: &WgpuState) -> Self {
        let path = std::env::args_os().nth(1).map(std::path::PathBuf::from).expect("Путь к .glb после --");

        let material_layout = crate::scene::Material::create_layout(&app.device);
        let scene = Scene::load(&app.device, &app.queue, &path, &material_layout);
        eprintln!("Загружено примитивов: {}", scene.meshes.len());

        let camera = Camera {
            position: Vec3::ZERO,
            horizontal_angle: 0.0,
            vertical_angle: 0.0,
            fov_y: 60.0_f32.to_radians(),
            near: 0.1,
            far: 100.0,
            speed: 3.0,
        };

        let renderer = Renderer::new(app, &camera, &material_layout, &scene);

        Self {
            camera,
            last_frame: Instant::now(),
            scene,
            renderer,
        }
    }

    fn redraw(&mut self, app: &mut WgpuState) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;
        self.camera.update(app, dt);
        self.renderer.render(app, &self.camera, &self.scene);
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
}