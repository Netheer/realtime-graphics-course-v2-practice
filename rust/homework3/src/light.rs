use std::f32::consts::{PI, TAU};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

pub(crate) struct LightSphere {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) index_count: u32
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightInstance {
    pub(crate) position: [f32; 3],
    pub(crate) radius: f32,
    pub(crate) color: [f32; 4]
}

impl LightSphere {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let stacks = 16_u32;
        let slices = 32_u32;
        let row = slices + 1;

        let mut vertices : Vec<[f32; 3]> = Vec::new();

        for stack in 0..=stacks {
            let theta = PI * stack as f32 / stacks as f32;
            let (ring_radius, y) = theta.sin_cos();
            for slice in 0..=slices {
                let phi = TAU * slice as f32 / slices as f32;
                let (sin_phi, cos_phi) = phi.sin_cos();

                vertices.push([ring_radius * cos_phi, y, ring_radius * sin_phi]);
            }
        }

        let mut indices: Vec<u32> = Vec::new();

        for stack in 0..stacks {
            for slice in 0..slices {
                let a = stack * row + slice;
                let b = a + 1;
                let c = a + row;
                let d = c + 1;

                if stack != 0 {
                    indices.extend_from_slice(&[a, b, c]);
                }

                if stack + 1 != stacks {
                    indices.extend_from_slice(&[b, d, c]);
                }
            }
        }

        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32
        }
    }
}

pub(crate) fn create_light_pipeline(
    device: &wgpu::Device,
    camera_layout: &wgpu::BindGroupLayout,
    gbuffer_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/lighting.wgsl").into()),
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(camera_layout), Some(gbuffer_layout)],
        immediate_size: 0,
    });

    let sphere_attributes = [wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 0,
    }];

    let light_attributes = [
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 0,
            shader_location: 1,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32,
            offset: 12,
            shader_location: 2,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 16,
            shader_location: 3,
        }
    ];

    let buffers = [
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<[f32; 3]>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &sphere_attributes,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<LightInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &light_attributes,
        })
    ];

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("VertexMain"),
            compilation_options: Default::default(),
            buffers: &buffers,
        },
        primitive: wgpu::PrimitiveState {
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Front),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("FragmentMain"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba16Float,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::REPLACE,
                }),
                write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN | wgpu::ColorWrites::BLUE,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

pub(crate) fn create_light_bulb_pipeline(
    device: &wgpu::Device,
    camera_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/light_bulb.wgsl").into()),
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(camera_layout)],
        immediate_size: 0,
    });

    let sphere_attributes = [wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 0,
    }];

    let bulb_attributes = [wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 1,
    }, wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32,
        offset: 12,
        shader_location: 2,
    }, wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: 16,
        shader_location: 3,
    }];

    let buffers = [
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<[f32; 3]>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &sphere_attributes,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<LightInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &bulb_attributes,
        })
    ];

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("VertexMain"),
            compilation_options: Default::default(),
            buffers: &buffers,
        },
        primitive: wgpu::PrimitiveState {
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("FragmentMain"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba16Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

pub(crate) fn generate_lights(
    count: usize,
    min: [f32; 3],
    max: [f32; 3],
) -> Vec<LightInstance> {
    let mut rng = StdRng::seed_from_u64(42);
    let mut color_rng = StdRng::seed_from_u64(67);
    let mut lights = Vec::with_capacity(count);

    for _ in 0..count {
        let position = [
            rng.random_range(min[0]..max[0]),
            rng.random_range(min[1]..max[1]),
            rng.random_range(min[2]..max[2])
        ];

        let radius = rng.random_range(1.0_f32..13.0);
        let intensity = rng.random_range(0.05_f32..5.0);
        let strong_channel: usize = color_rng.random_range(0..3);
        let mut color = [
            rng.random_range(0.5_f32..10.0) * 0.2 * intensity,
            rng.random_range(0.5_f32..10.0) * 0.2 * intensity,
            rng.random_range(0.5_f32..10.0) * 0.2 * intensity,
            1.0
        ];

        color[strong_channel] = intensity;

        lights.push(LightInstance {
            position,
            radius,
            color
        });
    }

    lights
}