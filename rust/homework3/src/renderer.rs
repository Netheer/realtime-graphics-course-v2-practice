use std::f32::consts::FRAC_PI_2;
use glam::{Mat4, Vec3};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use log::trace;
use wgpu_app::WgpuState;
use crate::camera::Camera;
use crate::light::{create_light_pipeline, LightSphere, LightInstance, create_light_bulb_pipeline, generate_lights};
use crate::reflection::Reflection;
use crate::scene::Scene;
use crate::targets::{create_hdr_target, GBuffer, create_environment_cube};

const CUBEMAP_SIDE: u32 = 256;
const REFLECTION_CENTER: Vec3 = Vec3::new(0.0, 4.0, 3.0);
const REFLECTION_SCALE: f32 = 0.6;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniforms {
    view_projection: [[f32; 4]; 4],
    inverse_view_projection: [[f32; 4]; 4],
    world_position: [f32; 4]
}

impl CameraUniforms {
    fn new(camera: &Camera, aspect: f32) -> Self {
        Self::from_view_projection(
            camera.view_projection(aspect),
            camera.position
        )
    }

    fn from_view_projection(view_projection: Mat4, position: Vec3) -> Self {
        Self {
            view_projection: view_projection.to_cols_array_2d(),
            inverse_view_projection: view_projection.inverse().to_cols_array_2d(),
            world_position: position.extend(1.0).to_array()
        }
    }
}

pub(crate) struct Renderer {
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    view_targets: ViewTargets,
    hdr_view: wgpu::TextureView,
    screen_layout: wgpu::BindGroupLayout,
    output_bind_group: wgpu::BindGroup,
    output_pipeline: wgpu::RenderPipeline,
    ambient_pipeline: wgpu::RenderPipeline,
    light_sphere: LightSphere,
    light_pipeline: wgpu::RenderPipeline,
    light_bulb_pipeline: wgpu::RenderPipeline,
    light_instance_buffer: wgpu::Buffer,
    light_count: u32,
    lighting_gbuffer_layout: wgpu::BindGroupLayout,
    reflection: Reflection,
}

struct ViewTargets {
    gbuffer: GBuffer,
    ambient_bind_group: wgpu::BindGroup,
    lighting_bind_group: wgpu::BindGroup,
}

impl ViewTargets {
    fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        screen_layout: &wgpu::BindGroupLayout,
        lighting_gbuffer_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let gbuffer = GBuffer::new(device, width, height);

        let ambient_bind_group = create_screen_bind_group(device, screen_layout, &gbuffer.albedo);
        let lighting_bind_group = gbuffer.create_lighting_bind_group(device, lighting_gbuffer_layout);

        Self { gbuffer, ambient_bind_group, lighting_bind_group }
    }
}

impl Renderer {
    pub(crate) fn new(app: &WgpuState, camera: &Camera, material_layout: &wgpu::BindGroupLayout, scene: &Scene) -> Self {
        let aspect = app.width() as f32 / app.height() as f32;
        let camera_uniforms = CameraUniforms::new(&camera, aspect);

        let camera_buffer = app.device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&camera_uniforms),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout = app.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }
            ],
        });

        let camera_bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &camera_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                }
            ],
        });

        let pipeline = create_pipeline(&app.device, &camera_bind_group_layout, material_layout);

        let lighting_gbuffer_layout = GBuffer::create_lighting_layout(&app.device);

        let screen_layout = app.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                }
            ],
        });

        let screen_shader = app.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../shaders/screen.wgsl").into(),
            )
        });

        let view_targets = ViewTargets::new(
            &app.device,
            app.width(),
            app.height(),
            &screen_layout,
            &lighting_gbuffer_layout,
        );

        let hdr_view = create_hdr_target(&app.device, view_targets.gbuffer.size);

        let output_bind_group = create_screen_bind_group(
            &app.device,
            &screen_layout,
            &hdr_view,
        );

        let ambient_pipeline = create_screen_pipeline(
            &app.device,
            &screen_shader,
            &screen_layout,
            "AmbientMain",
            wgpu::TextureFormat::Rgba16Float
        );

        let output_pipeline = create_screen_pipeline(
            &app.device,
            &screen_shader,
            &screen_layout,
            "OutputMain",
            app.surface_format()
        );

        let light_sphere = LightSphere::new(&app.device);

        let light_pipeline = create_light_pipeline(
            &app.device,
            &camera_bind_group_layout,
            &lighting_gbuffer_layout
        );

        let light_bulb_pipeline = create_light_bulb_pipeline(&app.device, &camera_bind_group_layout);

        let lights = generate_lights(100,
        [-7.5, 1.0, -7.5],
        [7.5, 8.0, 7.5]);

        let light_instance_buffer = app.device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&lights),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let light_count = lights.len() as u32;

        let (reflection_cube_view, face_views) = create_environment_cube(&app.device, CUBEMAP_SIDE);

        let reflection_model_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bunny_smooth.gltf");

        let reflection = Reflection::new(
            &app.device,
            &camera_bind_group_layout,
            &reflection_cube_view,
            REFLECTION_CENTER,
            REFLECTION_SCALE,
            &reflection_model_path
        );

        let renderer = Self {
            camera_buffer,
            camera_bind_group,
            pipeline,
            view_targets,
            hdr_view,
            screen_layout,
            output_bind_group,
            output_pipeline,
            ambient_pipeline,
            light_sphere,
            light_pipeline,
            light_bulb_pipeline,
            light_instance_buffer,
            light_count,
            lighting_gbuffer_layout,
            reflection
        };

        renderer.capture_environment(app, scene, &camera_bind_group_layout, face_views, camera.near, camera.far);

        renderer
    }

    pub(crate) fn render(&mut self, app: &mut WgpuState, camera: &Camera, scene: &Scene) {
        let Some(surface_texture) = app.begin_frame() else {
            return;
        };

        let width = surface_texture.texture.width();
        let height = surface_texture.texture.height();

        if self.view_targets.gbuffer.size.width != width || self.view_targets.gbuffer.size.height != height {
            self.view_targets = ViewTargets::new(
                &app.device,
                width,
                height,
                &self.screen_layout,
                &self.lighting_gbuffer_layout
            );

            self.hdr_view = create_hdr_target(&app.device, self.view_targets.gbuffer.size);

            self.output_bind_group = create_screen_bind_group(
                &app.device,
                &self.screen_layout,
                &self.hdr_view,
            );
        }

        let aspect = width as f32 / height as f32;
        let camera_uniforms = CameraUniforms::new(&camera, aspect);
        app.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&camera_uniforms));

        let mut encoder = app.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        self.encode_lit_view(
            &mut encoder,
            scene,
            &self.camera_bind_group,
            &self.view_targets,
            &self.hdr_view,
        );

        {
            let reflection_attachments = [Some(wgpu::RenderPassColorAttachment {
                view: &self.hdr_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })];

            let reflection_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &reflection_attachments,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.view_targets.gbuffer.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            };

            let mut pass = encoder.begin_render_pass(&reflection_settings);
            pass.set_pipeline(&self.reflection.pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &self.reflection.bind_group, &[]);
            for mesh in &self.reflection.meshes {
                pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }

        let target_view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());

        {
            let output_attachments = [Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })];

            let output_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &output_attachments,
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            };

            let mut output_pass = encoder.begin_render_pass(&output_settings);
            output_pass.set_pipeline(&self.output_pipeline);
            output_pass.set_bind_group(0, &self.output_bind_group, &[]);
            output_pass.draw(0..3, 0..1);
        }

        let command_buffer = encoder.finish();

        app.queue.submit([command_buffer]);
        app.queue.present(surface_texture);
    }

    fn encode_lit_view(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &Scene,
        camera_bind_group: &wgpu::BindGroup,
        targets: &ViewTargets,
        hdr_target: &wgpu::TextureView,
    ) {
        let gbuffer = &targets.gbuffer;

        {
            let geometry_attachments = [&gbuffer.albedo, &gbuffer.normal, &gbuffer.material]
                .map(|view| {
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                });

            let geometry_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &geometry_attachments,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &gbuffer.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            };

            let mut render_pass = encoder.begin_render_pass(&geometry_settings);

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, camera_bind_group, &[]);

            for mesh in &scene.meshes {
                render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

                let material = match mesh.material_index {
                    Some(index) => &scene.materials[index],
                    None => &scene.default_material
                };
                render_pass.set_bind_group(1, &material.bind_group, &[]);

                render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }

        {
            let ambient_attachments = [Some(wgpu::RenderPassColorAttachment {
                view: hdr_target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })];

            let ambient_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &ambient_attachments,
                ..Default::default()
            };

            let mut ambient_pass = encoder.begin_render_pass(&ambient_settings);
            ambient_pass.set_pipeline(&self.ambient_pipeline);
            ambient_pass.set_bind_group(0, &targets.ambient_bind_group, &[]);
            ambient_pass.draw(0..3, 0..1);
        }

        let light_attachments = [Some(wgpu::RenderPassColorAttachment {
            view: hdr_target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })];

        {
            let light_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &light_attachments,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &gbuffer.depth,
                    depth_ops: None,
                    stencil_ops: None,
                }),
                ..Default::default()
            };

            let mut light_pass = encoder.begin_render_pass(&light_settings);
            light_pass.set_pipeline(&self.light_pipeline);
            light_pass.set_bind_group(0, camera_bind_group, &[]);
            light_pass.set_bind_group(1, &targets.lighting_bind_group, &[]);

            light_pass.set_vertex_buffer(0, self.light_sphere.vertex_buffer.slice(..));
            light_pass.set_vertex_buffer(1, self.light_instance_buffer.slice(..));
            light_pass.set_index_buffer(
                self.light_sphere.index_buffer.slice(..),
                wgpu::IndexFormat::Uint32,
            );

            light_pass.draw_indexed(0..self.light_sphere.index_count, 0, 0..self.light_count);
        }

        {
            let bulb_settings = wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &light_attachments,
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &gbuffer.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            };

            let mut bulb_pass = encoder.begin_render_pass(&bulb_settings);
            bulb_pass.set_pipeline(&self.light_bulb_pipeline);
            bulb_pass.set_bind_group(0, camera_bind_group, &[]);

            bulb_pass.set_vertex_buffer(0, self.light_sphere.vertex_buffer.slice(..));
            bulb_pass.set_vertex_buffer(1, self.light_instance_buffer.slice(..));
            bulb_pass.set_index_buffer(
                self.light_sphere.index_buffer.slice(..), wgpu::IndexFormat::Uint32,
            );

            bulb_pass.draw_indexed(0..self.light_sphere.index_count, 0, 0..self.light_count);
        }
    }

    fn capture_environment(
        &self,
        app: &WgpuState,
        scene: &Scene,
        camera_layout: &wgpu::BindGroupLayout,
        face_views: [wgpu::TextureView; 6],
        near: f32,
        far: f32,
    ) {
        let targets = ViewTargets::new(
            &app.device,
            CUBEMAP_SIDE,
            CUBEMAP_SIDE,
            &self.screen_layout,
            &self.lighting_gbuffer_layout
        );

        let projection = Mat4::perspective_rh(FRAC_PI_2, 1.0, near, far);

        let face_cameras = [
            (Vec3::X, Vec3::Y),
            (-Vec3::X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (-Vec3::Y, -Vec3::Z),
            (-Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::Y),
        ];

        let mut encoder = app.device.create_command_encoder(&Default::default());

        for ((direction, up), face_view) in face_cameras.into_iter().zip(face_views) {
            let view = Mat4::look_to_rh(REFLECTION_CENTER, direction, up);
            let uniforms = CameraUniforms::from_view_projection(projection * view, REFLECTION_CENTER);

            let camera_buffer = app.device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents: bytemuck::bytes_of(&uniforms),
                usage: wgpu::BufferUsages::UNIFORM,
            });

            let camera_bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: camera_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                }],
            });

            self.encode_lit_view(
                &mut encoder,
                scene,
                &camera_bind_group,
                &targets,
                &face_view
            );
        }

        app.queue.submit(Some(encoder.finish()));
    }
}

pub(crate) fn create_pipeline(
    device: &wgpu::Device,
    camera_layout: &wgpu::BindGroupLayout,
    material_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            include_str!("../shaders/geometry.wgsl").into()
        ),
    });

    let attributes = [
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 12,
            shader_location: 1,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 24,
            shader_location: 2,
        }
    ];

    let vertex_buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: 32,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &attributes,
    })];

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(camera_layout), Some(material_layout)],
        immediate_size: 0,
    });

    let target = wgpu::ColorTargetState {
        format: wgpu::TextureFormat::Rgba8Unorm,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    };

    let color_targets = [Some(target.clone()), Some(target.clone()), Some(target)];

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("VertexMain"),
            compilation_options: Default::default(),
            buffers: &vertex_buffers,
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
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
            targets: &color_targets,
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn create_screen_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source_view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(source_view),
            }
        ],
    })
}

fn create_screen_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    screen_layout: &wgpu::BindGroupLayout,
    fragment_entry: &str,
    target_format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(screen_layout)],
        immediate_size: 0,
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("VertexMain"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(fragment_entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: target_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}