pub struct GPUTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

impl GPUTexture {
    pub fn load_from_file(device: &wgpu::Device, queue: &wgpu::Queue, path: &std::path::Path, format: wgpu::TextureFormat) -> Self {
        let image = image::open(path).expect("Не удалось открыть файл с текстурой").to_rgba8();

        Self::load_from_rgba(device, queue, &image, format)
    }

    fn load_from_rgba(device: &wgpu::Device, queue: &wgpu::Queue, image: &image::RgbaImage, format: wgpu::TextureFormat) -> Self {
        let width = image.width();
        let height = image.height();

        let texture = device.create_texture(&wgpu::TextureDescriptor{
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        }, image.as_raw(),
                            wgpu::TexelCopyBufferLayout {
                                offset: 0,
                                bytes_per_row: Some(4 * width),
                                rows_per_image: Some(height),
                            }, wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            }
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { texture, view }
    }

    pub fn monocolor(device: &wgpu::Device, queue: &wgpu::Queue, color: [u8; 4], format: wgpu::TextureFormat) -> Self {
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba(color));
        Self::load_from_rgba(device, queue, &image, format)
    }
}

pub fn load_cached(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    path: &std::path::Path,
    format: wgpu::TextureFormat,
    textures: &mut Vec<GPUTexture>,
    cache: &mut std::collections::HashMap<(std::path::PathBuf, wgpu::TextureFormat), usize>,
) -> usize {
    let key = (path.to_path_buf(), format);
    if let Some(&index) = cache.get(&key) {
        index
    } else {
        let texture = GPUTexture::load_from_file(device, queue, &path, format);
        let index = textures.len();

        textures.push(texture);
        cache.insert(key, index);
        index
    }
}