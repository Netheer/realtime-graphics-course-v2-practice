use glam::{Mat4, Vec4};
use wgpu::util::DeviceExt;
use crate::shadows::ShadowRenderer;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FrameUniforms {
    view_projection: Mat4,
    camera_position: Vec4,
    ambient: Vec4,
    directional_direction: Vec4,
    direction_intensity: Vec4,
    point_position: Vec4,
    point_intensity: Vec4,
    point_attenuation: Vec4,
    directional_shadow_matrix: Mat4,
}

impl FrameUniforms {
    pub fn new(
        camera: &crate::camera::Camera,
        lighting: &crate::lighting::Lighting,
        aspect: f32,
        directional_shadow_matrix: Mat4,
        point_far: f32
    ) -> Self {
        Self {
            view_projection: camera.view_projection(aspect),
            camera_position: camera.position.extend(1.0),
            ambient: lighting.ambient.extend(0.0),
            directional_direction: lighting.directional_direction.extend(0.0),
            direction_intensity: if lighting.directional_enabled {
                lighting.directional_intensity.extend(0.0)
            } else {
                Vec4::ZERO
            },
            point_position: lighting.point_position.extend(point_far),
            point_intensity: if lighting.point_enabled {
                lighting.point_intensity.extend(0.0)
            } else {
                Vec4::ZERO
            },
            point_attenuation: lighting.point_attenuation.extend(0.0),
            directional_shadow_matrix
        }
    }
}

pub struct Renderer {
    frame_buffer: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    frame_pipeline: wgpu::RenderPipeline,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    shadows: crate::shadows::ShadowRenderer
}

impl Renderer {
    pub fn new(app: &wgpu_app::WgpuState, camera: &crate::camera::Camera, material_layout: &wgpu::BindGroupLayout,
               lighting: &crate::lighting::Lighting, bounds: &crate::scene::BoundingBox) -> Self {
        let aspect = app.width() as f32 / app.height() as f32;

        let shadows = ShadowRenderer::new(&app.device, &material_layout, &bounds,
            lighting.directional_direction, 2048, lighting.point_position, 2048);

        let uniforms = FrameUniforms::new(camera, lighting, aspect, shadows.directional.view_projection, shadows.point.far);

        let frame_buffer = app.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let frame_layout = app.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let frame_bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buffer.as_entire_binding(),
            }],
        });

        let scene_shader_module = app.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/scene.wgsl").into()),
        });
        let frame_pipeline_layout = app.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&frame_layout), Some(material_layout), Some(&shadows.sampling_layout)],
            immediate_size: 0,
        });
        let frame_pipeline = app.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&frame_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader_module,
                entry_point: Some("VertexMain"),
                compilation_options: Default::default(),
                buffers: &[Some(crate::scene::Vertex::layout())],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: Default::default(),
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: Default::default(),
                conservative: false,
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
                module: &scene_shader_module,
                entry_point: Some("FragmentMain"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: app.surface_format(),
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let depth_texture = Self::create_depth_texture(&app.device, app.width(), app.height());
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { frame_buffer, frame_bind_group, frame_pipeline, depth_texture, depth_view, shadows }
    }

    pub fn render(&mut self, app: &mut wgpu_app::WgpuState, scene: &crate::scene::Scene, camera: &crate::camera::Camera, lighting: &crate::lighting::Lighting) {
        let Some(frame) = app.begin_frame() else {
            return;
        };

        if (self.depth_texture.width() != app.width() || self.depth_texture.height() != app.height()) {
            self.depth_texture = Self::create_depth_texture(&app.device, app.width(), app.height());
            self.depth_view = self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        }

        let target_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = app.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let aspect = app.width() as f32 / app.height() as f32;
        let frustum_corners = camera.frustum_corners(aspect);

        self.shadows.render_directional(&mut encoder, scene, lighting.directional_direction, &frustum_corners);
        self.shadows.blur_directional(&mut encoder, 32, 16.0);
        self.shadows.render_point(&mut encoder, &scene, lighting.point_position);
        self.shadows.blur_point(&mut encoder, 32, 16.0);

        let color_attachment = wgpu::RenderPassColorAttachment {
            view: &target_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        };

        let attachments = [Some(color_attachment)];
        let pass_descriptor = wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &attachments,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        };

        let frame_uniforms = FrameUniforms::new(camera, lighting, app.width() as f32 / app.height() as f32, self.shadows.directional.view_projection, self.shadows.point.far);

        app.queue.write_buffer(&self.frame_buffer, 0, bytemuck::bytes_of(&frame_uniforms));

        {
            let mut render_pass = encoder.begin_render_pass(&pass_descriptor);
            render_pass.set_pipeline(&self.frame_pipeline);
            render_pass.set_bind_group(0, &self.frame_bind_group, &[]);
            render_pass.set_bind_group(2, &self.shadows.sampling_group, &[]);
            for mesh in &scene.meshes {
                render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                let material = &scene.materials[mesh.material_index];
                render_pass.set_bind_group(1, &material.bind_group, &[]);
                render_pass.draw_indexed(0..mesh.index_count, 0, 0..1)
            }
        }

        let command_buffer = encoder.finish();
        app.queue.submit(Some(command_buffer));
        app.queue.present(frame);
    }

    fn create_depth_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    }
}
