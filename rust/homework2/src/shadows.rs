use glam::{Mat4, Vec3};
use wgpu::TextureFormat;
use wgpu::util::RenderEncoder;

pub struct DirectionalShadow {
    moments_texture: wgpu::Texture,
    moments_view: wgpu::TextureView,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    pub view_projection: Mat4,
    blur_texture: wgpu::Texture,
    blur_view: wgpu::TextureView,
}

impl DirectionalShadow {
    pub fn new(device: &wgpu::Device, resolution: u32, view_projection: Mat4) -> Self {
        let size = wgpu::Extent3d {
            width: resolution,
            height: resolution,
            depth_or_array_layers: 1,
        };

        let moments_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let moments_view = moments_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let blur_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let blur_view = blur_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            moments_texture,
            moments_view,
            depth_texture,
            depth_view,
            view_projection,
            blur_texture,
            blur_view,
        }
    }
}

pub struct PointShadow {
    moments_texture: wgpu::Texture,
    moments_view: wgpu::TextureView,
    face_views: [wgpu::TextureView; 6],
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    view_projections: [Mat4; 6],
    pub near: f32,
    pub far: f32,
    pub blur_texture: wgpu::Texture,
    pub blur_view: wgpu::TextureView,
    pub blur_face_views: [wgpu::TextureView; 6],
}

impl PointShadow {
    pub fn new(
        device: &wgpu::Device,
        resolution: u32,
        position: Vec3,
        near: f32,
        far: f32
    ) -> Self {
        let moments_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: resolution,
                height: resolution,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let moments_view = moments_texture.create_view(&wgpu::TextureViewDescriptor {
            label: None,
            format: None,
            dimension: Some(wgpu::TextureViewDimension::Cube),
            usage: None,
            aspect: Default::default(),
            base_mip_level: 0,
            mip_level_count: None,
            base_array_layer: 0,
            array_layer_count: Some(6),
        });

        let face_views: [wgpu::TextureView; 6] = std::array::from_fn(|i| {
            moments_texture.create_view(&wgpu::TextureViewDescriptor {
                label: None,
                format: None,
                dimension: Some(wgpu::TextureViewDimension::D2),
                usage: None,
                aspect: Default::default(),
                base_mip_level: 0,
                mip_level_count: None,
                base_array_layer: i as u32,
                array_layer_count: Some(1),
            })
        });

        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: resolution,
                height: resolution,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let view_projections = point_shadow_matrices(position, near, far);

        let blur_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: resolution,
                height: resolution,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let blur_view = blur_texture.create_view(&wgpu::TextureViewDescriptor {
            label: None,
            format: None,
            dimension: Some(wgpu::TextureViewDimension::Cube),
            usage: None,
            aspect: Default::default(),
            base_mip_level: 0,
            mip_level_count: None,
            base_array_layer: 0,
            array_layer_count: Some(6),
        });

        let blur_face_views: [wgpu::TextureView; 6] = std::array::from_fn(|i| {
            blur_texture.create_view(&wgpu::TextureViewDescriptor {
                label: None,
                format: None,
                dimension: Some(wgpu::TextureViewDimension::D2),
                usage: None,
                aspect: Default::default(),
                base_mip_level: 0,
                mip_level_count: None,
                base_array_layer: i as u32,
                array_layer_count: Some(1),
            })
        });

        Self {
            moments_texture,
            moments_view,
            face_views,
            depth_texture,
            depth_view,
            view_projections,
            near,
            far,
            blur_texture,
            blur_view,
            blur_face_views,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShadowParameters {
    view_projection: Mat4,
    light_position_far: glam::Vec4,
}

pub struct ShadowRenderer {
    pub directional: DirectionalShadow,
    pub directional_pipeline: wgpu::RenderPipeline,
    pub sampling_layout: wgpu::BindGroupLayout,
    pub sampling_group: wgpu::BindGroup,
    pub point: PointShadow,
    pub point_pipeline: wgpu::RenderPipeline,
    pub blur_pipeline: wgpu::RenderPipeline,
    pub directional_blur_groups: [wgpu::BindGroup; 2],
    pub cube_blur_pipeline: wgpu::RenderPipeline,
    pub point_blur_groups: [wgpu::BindGroup; 2],
}

impl ShadowRenderer {
    pub fn new(
        device: &wgpu::Device,
        material_layout: &wgpu::BindGroupLayout,
        bounds: &crate::scene::BoundingBox,
        direction: Vec3,
        resolution: u32,
        point_position: Vec3,
        point_resolution: u32
    ) -> Self {
        let light_view_projection = fit_directional_projection(&bounds, direction, &bounds.corners());

        let shadow = DirectionalShadow::new(device, resolution, light_view_projection);

        let diagonal = (bounds.max - bounds.min).length();
        let point = PointShadow::new(device, point_resolution, point_position, diagonal * 0.0001, diagonal * 2.0);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/shadow.wgsl").into()),
        });

        let directional_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[None, Some(material_layout)],
            immediate_size: size_of::<ShadowParameters>() as u32,
        });

        let directional_pipeline = create_shadow_pipeline(&device, &shader, &directional_pipeline_layout, "ShadowFragment", true);

        let point_pipeline = create_shadow_pipeline(&device, &shader, &directional_pipeline_layout, "PointShadowFragment", false);

        let sampling_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::Cube,
                    multisampled: false,
                },
                count: None,
            }],
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: Default::default(),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: Default::default(),
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        });

        let sampling_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &sampling_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&shadow.moments_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&point.moments_view),
            }],
        });

        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            }],
        });

        let directional_blur_groups = [
            &shadow.moments_view, &shadow.blur_view].map(|view| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &blur_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                }],
            })
        });

        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/blur_2d.wgsl").into()),
        });

        let blur_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&blur_layout)],
            immediate_size: size_of::<BlurParameters>() as u32,
        });

        let blur_pipeline = create_blur_pipeline(
            &device,
            &blur_shader,
            &blur_shader,
            &blur_pipeline_layout,
            "BlurFragment",
        );

        let cube_blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::Cube,
                    multisampled: false,
                },
                count: None,
            },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                }],
        });

        let point_blur_groups = [
            &point.moments_view, &point.blur_view].map(|view| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &cube_blur_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    }],
            })
        });

        let cube_blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/blur_cube.wgsl").into()),
        });

        let cube_blur_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&cube_blur_layout)],
            immediate_size: size_of::<CubeBlurParameters>() as u32,
        });

        let cube_blur_pipeline = create_blur_pipeline(
            &device,
            &blur_shader,
            &cube_blur_shader,
            &cube_blur_pipeline_layout,
            "CubeBlurFragment"
        );

        Self {
            directional: shadow,
            directional_pipeline,
            sampling_layout,
            sampling_group,
            point,
            point_pipeline,
            blur_pipeline,
            directional_blur_groups,
            cube_blur_pipeline,
            point_blur_groups,
        }
    }

    pub fn render_directional(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &crate::scene::Scene,
        direction: Vec3,
        frustum_corners: &[Vec3; 8]
    ) {
        self.directional.view_projection = fit_directional_projection(&scene.bounds, direction, frustum_corners);

        let color_attachment = wgpu::RenderPassColorAttachment {
            view: &self.directional.moments_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                store: wgpu::StoreOp::Store,
            },
        };

        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(color_attachment)],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.directional.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        render_pass.set_pipeline(&self.directional_pipeline);
        let shadow_parameters = ShadowParameters {
            view_projection: self.directional.view_projection,
            light_position_far: glam::Vec4::ZERO
        };
        render_pass.set_immediates(0, bytemuck::bytes_of(&shadow_parameters));
        for mesh in &scene.meshes {
            render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.set_bind_group(1, &scene.materials[mesh.material_index].bind_group, &[]);
            render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        }
    }

    pub fn render_point(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &crate::scene::Scene,
        position: Vec3,
    ) {
        self.point.view_projections = point_shadow_matrices(position, self.point.near, self.point.far);

        for face in 0..6 {
            let color_attachment = wgpu::RenderPassColorAttachment {
                view: &self.point.face_views[face],
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                    store: wgpu::StoreOp::Store,
                },
            };

            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.point.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.point_pipeline);

            let shadow_parameters = ShadowParameters {
                view_projection: self.point.view_projections[face],
                light_position_far: position.extend(self.point.far),
            };

            render_pass.set_immediates(0, bytemuck::bytes_of(&shadow_parameters));
            for mesh in &scene.meshes {
                render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.set_bind_group(1, &scene.materials[mesh.material_index].bind_group, &[]);
                render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }
    }

    pub fn blur_directional(&self,
    encoder: &mut wgpu::CommandEncoder,
    radius: i32,
    sigma: f32) {
        let width = self.directional.moments_texture.width() as f32;
        let height = self.directional.moments_texture.height() as f32;

        let passes = [
            (
                &self.directional.blur_view,
                &self.directional_blur_groups[0],
                [1.0 / width, 0.0],
            ),
            (
                &self.directional.moments_view,
                &self.directional_blur_groups[1],
                [0.0, 1.0 / height],
            )
        ];

        for (target, source_group, direction) in passes {
            let color_attachment = wgpu::RenderPassColorAttachment {
                view: &target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                    store: wgpu::StoreOp::Store,
                },
            };

            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.blur_pipeline);
            render_pass.set_bind_group(0, source_group, &[]);
            let blur_parameters = BlurParameters {
                direction,
                radius,
                sigma,
            };
            render_pass.set_immediates(0, bytemuck::bytes_of(&blur_parameters));
            render_pass.draw(0..3, 0..1);
        }
    }

    pub fn blur_point(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        radius: i32,
        sigma: f32,
    ) {
        let width = self.point.moments_texture.width() as f32;
        let height = self.point.moments_texture.height() as f32;

        let passes = [
            (
                &self.point.blur_face_views,
                &self.point_blur_groups[0],
                [1.0 / width, 0.0],
            ),
            (
                &self.point.face_views,
                &self.point_blur_groups[1],
                [0.0, 1.0 / height],
            )
        ];

        for (targets, source_group, direction) in passes {
            for face in 0..6 {
                let color_attachment = wgpu::RenderPassColorAttachment {
                    view: &targets[face],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                };

                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(color_attachment)],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });

                render_pass.set_pipeline(&self.cube_blur_pipeline);
                render_pass.set_bind_group(0, source_group, &[]);
                let blur_parameters = CubeBlurParameters {
                    direction,
                    radius,
                    sigma,
                    face: face as u32,
                    padding: 0,
                };
                render_pass.set_immediates(0, bytemuck::bytes_of(&blur_parameters));
                render_pass.draw(0..3, 0..1);
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BlurParameters {
    direction: [f32; 2],
    radius: i32,
    sigma: f32
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CubeBlurParameters {
    pub direction: [f32; 2],
    pub radius: i32,
    pub sigma: f32,
    pub face: u32,
    pub padding: u32,
}

pub fn fit_directional_projection(
    bounds: &crate::scene::BoundingBox,
    direction: Vec3,
    frustum_corners: &[Vec3; 8],
) -> Mat4 {
    let center = bounds.center();
    let diagonal = (bounds.max - bounds.min).length();
    let normalized_direction = direction.normalize();
    let eye = center - normalized_direction * diagonal;
    let mut up = Vec3::Y;
    if (normalized_direction.dot(Vec3::Y).abs() > 0.99) {
        up = Vec3::Z;
    }

    let light_view = Mat4::look_at_rh(eye, center, up);

    let mut minimum = Vec3::INFINITY;
    let mut maximum = Vec3::NEG_INFINITY;
    for corner in bounds.corners() {
        let point = light_view.transform_point3(corner);

        minimum = minimum.min(point);
        maximum = maximum.max(point);
    }

    let mut frustum_min = Vec3::INFINITY;
    let mut frustum_max = Vec3::NEG_INFINITY;

    for &corner in frustum_corners {
        let point = light_view.transform_point3(corner);

        frustum_min = frustum_min.min(point);
        frustum_max = frustum_max.max(point);
    }

    let intersection_min = minimum.max(frustum_min);
    let intersection_max = maximum.min(frustum_max);

    if intersection_min.cmplt(intersection_max).all() {
        minimum = intersection_min;
        maximum = intersection_max;
    }

    let margin = diagonal * 0.01;
    let projection = Mat4::orthographic_rh(minimum.x - margin, maximum.x + margin, minimum.y - margin, maximum.y + margin, -maximum.z - margin, -minimum.z + margin);

    projection * light_view
}

pub fn point_shadow_matrices(
    position: Vec3,
    near: f32, far: f32
) -> [Mat4; 6] {
    let perspective = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, near, far);
    let projection = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0)) * perspective;

    let side_views = [
        (Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_X, Vec3::NEG_Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::NEG_Y, Vec3::NEG_Z),
        (Vec3::Z, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::NEG_Y)
    ];

    side_views.map(|(direction, up)| {
        projection * Mat4::look_to_rh(position, direction, up)
    })
}

fn create_shadow_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    fragment_entry: &str,
    unclipped_death: bool
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("ShadowVertex"),
            compilation_options: Default::default(),
            buffers: &[Some(crate::scene::Vertex::layout())],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: Default::default(),
            cull_mode: None,
            unclipped_depth: unclipped_death,
            polygon_mode: Default::default(),
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: TextureFormat::Depth24Plus,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(fragment_entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: TextureFormat::Rg32Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn create_blur_pipeline(
    device: &wgpu::Device,
    vertex_shader: &wgpu::ShaderModule,
    fragment_shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    fragment_entry: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &vertex_shader,
            entry_point: Some("BlurVertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &fragment_shader,
            entry_point: Some(fragment_entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: TextureFormat::Rg32Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}