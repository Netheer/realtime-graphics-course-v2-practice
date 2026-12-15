use gltf::image::Format;

pub(crate) fn upload_albedo(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &gltf::image::Data
) -> wgpu::TextureView {
    let mut expanded = Vec::new();

    let pixels: &[u8] = match image.format {
        Format::R8G8B8A8 => &image.pixels,
        Format::R8G8B8 => {
            expanded.reserve((image.width as usize) * (image.height as usize) * 4);
            for rgb in image.pixels.chunks_exact(3) {
                expanded.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            &expanded
        }
        other => panic!("Неподдерживаемый формат альбедо: {other:?}")
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * image.width),
            rows_per_image: Some(image.height),
        },
        wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        }
    );

    texture.create_view(&wgpu::TextureViewDescriptor::default())
}