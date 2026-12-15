
pub(crate) struct GBuffer {
    pub(crate) size: wgpu::Extent3d,
    pub(crate) albedo: wgpu::TextureView,
    pub(crate) normal: wgpu::TextureView,
    pub(crate) material: wgpu::TextureView,
    pub(crate) depth: wgpu::TextureView,
}

impl GBuffer {
    pub(crate) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let albedo = create_target(device, size, wgpu::TextureFormat::Rgba8Unorm);
        let normal = create_target(device, size, wgpu::TextureFormat::Rgba8Unorm);
        let material = create_target(device, size, wgpu::TextureFormat::Rgba8Unorm);
        let depth = create_target(device, size, wgpu::TextureFormat::Depth24Plus);

        Self { size, albedo, normal, material, depth }
    }

    pub(crate) fn create_lighting_bind_group(&self, device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::BindGroup {
        let entries = [
            (0, &self.albedo),
            (1, &self.normal),
            (2, &self.material),
            (3, &self.depth)
        ].map(|(binding, view)| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::TextureView(view),
        });

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &entries,
        })
    }

    pub(crate) fn create_lighting_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let color = wgpu::TextureSampleType::Float { filterable: false };

        let entries = [
            (0, color),
            (1, color),
            (2, color),
            (3, wgpu::TextureSampleType::Depth)
        ].map(|(binding, sample_type)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });

        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &entries,
        })
    }
}

fn create_target(device: &wgpu::Device, size: wgpu::Extent3d, format: wgpu::TextureFormat) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });

    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

pub(crate) fn create_hdr_target(device: &wgpu::Device, size: wgpu::Extent3d) -> wgpu::TextureView {
    create_target(device, size, wgpu::TextureFormat::Rgba16Float)
}

pub(crate) fn create_environment_cube(
    device: &wgpu::Device,
    side: u32
) -> (wgpu::TextureView, [wgpu::TextureView; 6]) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 6,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });

    let cube_view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        array_layer_count: Some(6),
        ..Default::default()
    });

    let face_views = std::array::from_fn(|layer| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_array_layer: layer as u32,
            array_layer_count: Some(1),
            ..Default::default()
        })
    });

    (cube_view, face_views)
}

