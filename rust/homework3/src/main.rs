use wgpu_app::{run, AppConfig};
use crate::app::Homework;

mod app;
mod camera;
mod scene;
mod renderer;
mod texture;
mod targets;
mod light;
mod reflection;

fn main() {
    run::<Homework>(AppConfig {
        title: "Homework3",
        width: 1920,
        height: 1080,
        srgb: true,
    });
}