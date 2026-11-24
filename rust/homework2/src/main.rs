use wgpu_app::{run, AppConfig};
use crate::app::Homework;

mod app;
mod scene;
mod camera;
mod renderer;
mod texture;
mod lighting;
mod shadows;

fn main() {
    run::<Homework>(AppConfig {
        title: "Homework2",
        width: 1920,
        height: 1080,
        srgb: false,
    });
}