use std::path::PathBuf;
use glam::Vec3;
use wgpu::util::DeviceExt;
use crate::texture::{load_cached, GPUTexture};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub texcoord: [f32; 2]
}

pub struct Mesh {
    pub name: String,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub material_index: usize
}

pub struct MaterialData {
    pub name: String,
    pub specular: [f32; 3],
    pub shininess: f32,
    pub albedo_path: Option<PathBuf>,
    pub mask_path: Option<PathBuf>
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MaterialUniforms {
    pub specular: [f32; 3],
    pub shininess: f32
}

pub struct Material {
    pub name: String,
    pub uniform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3
}

impl BoundingBox {
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn corners(&self) -> [Vec3; 8] {
        [Vec3::new(self.min.x, self.min.y, self.min.z),
        Vec3::new(self.max.x, self.min.y, self.min.z),
        Vec3::new(self.min.x, self.max.y, self.min.z),
        Vec3::new(self.min.x, self.min.y, self.max.z),
        Vec3::new(self.max.x, self.max.y, self.min.z),
        Vec3::new(self.min.x, self.max.y, self.max.z),
        Vec3::new(self.max.x, self.min.y, self.max.z),
        Vec3::new(self.max.x, self.max.y, self.max.z),]
    }
}

pub struct Scene {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<crate::texture::GPUTexture>,
    pub bounds: BoundingBox
}

impl Scene {
    pub fn load(
        device: &wgpu::Device,
        path: &std::path::Path,
        queue: &wgpu::Queue,
        material_layout: &wgpu::BindGroupLayout,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let options = tobj::LoadOptions {
            single_index: true,
            triangulate: true,
            ignore_points: true,
            ignore_lines: true,
        };

        let (models, materials) = tobj::load_obj(path, &options)?;
        let materials = materials?;
        let mut bounds = BoundingBox {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        };

        let mut meshes = Vec::with_capacity(models.len());

        for model in &models {
            let mesh = &model.mesh;

            let vertex_count = mesh.positions.len() / 3;

            if mesh.positions.len() % 3 != 0 || mesh.normals.len() != vertex_count * 3 || mesh.texcoords.len() != vertex_count * 2 {
                return Err("Неправильное число вершин, нормалей или текстурных координат в модели".into());
            }

            let mut vertices = Vec::with_capacity(vertex_count);
            for i in 0..vertex_count {
                let v = Vertex {
                    position: [mesh.positions[i * 3], mesh.positions[i * 3 + 1], mesh.positions[i * 3 + 2]],
                    normal: [mesh.normals[i * 3], mesh.normals[i * 3 + 1], mesh.normals[i * 3 + 2]],
                    texcoord: [mesh.texcoords[i * 2], 1.0 - mesh.texcoords[i * 2 + 1]],
                };

                let position = Vec3::from_array(v.position);
                bounds.min = bounds.min.min(position);
                bounds.max = bounds.max.max(position);

                vertices.push(v);
            }

            if mesh.indices.len() % 3 != 0 || mesh.indices.iter().any(|&index| index as usize >= vertex_count) {
                return Err("Неправильное число индексов у модели".into());
            }

            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
            let material_index = mesh.material_id.ok_or("У модели нет материала")?;
            if material_index >= materials.len() {
                return Err("Материала с таким id не существует".into());
            }

            let new_mesh = Mesh {
                name: model.name.clone(),
                vertex_buffer,
                index_buffer,
                index_count: model.mesh.indices.len() as u32,
                material_index
            };
            meshes.push(new_mesh);
        }

        let base_dir = path.parent().unwrap();
        let mut material_data = Vec::with_capacity(materials.len());

        for material in materials {
            let data = MaterialData {
                name: material.name,
                specular: material.specular.unwrap_or([0.0; 3]),
                shininess: material.shininess.unwrap_or(1.0),
                albedo_path: material.ambient_texture.map(|texture_path| base_dir.join(texture_path)),
                mask_path: material.dissolve_texture.map(|texture_path| base_dir.join(texture_path)),
            };
            material_data.push(data);
        }

        let mut textures = Vec::new();
        let mut texture_cache = std::collections::HashMap::new();
        let mut gpu_materials = Vec::with_capacity(material_data.len());

        textures.push(GPUTexture::monocolor(&device, &queue, [255, 255, 255, 255], wgpu::TextureFormat::Rgba8UnormSrgb));
        textures.push(GPUTexture::monocolor(&device, &queue, [255, 255, 255, 255], wgpu::TextureFormat::Rgba8Unorm));

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor{
            label: None,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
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

        for material in material_data {
            let albedo_index = if let Some(path) = &material.albedo_path {
                load_cached(&device, &queue, &path, wgpu::TextureFormat::Rgba8UnormSrgb, &mut textures, &mut texture_cache)
            } else {
                0
            };

            let mask_index = if let Some(path) = &material.mask_path {
                load_cached(&device, &queue, &path, wgpu::TextureFormat::Rgba8Unorm, &mut textures, &mut texture_cache)
            } else {
                1
            };

            gpu_materials.push(Material::new(
                &device,
                &material_layout,
                &material,
                &textures[albedo_index].view,
                &textures[mask_index].view,
                &sampler
            ));
        }

        Ok(Self {
            meshes,
            materials: gpu_materials,
            textures,
            bounds,
        })
    }
}

impl Vertex {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];

        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }
}

impl Material {
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        data: &MaterialData,
        albedo_view: &wgpu::TextureView,
        mask_view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> Self {
        let uniforms = MaterialUniforms {
            specular: data.specular,
            shininess: data.shininess,
        };

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(albedo_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(mask_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(sampler),
            }],
        });

        Material {
            name: data.name.clone(),
            uniform_buffer,
            bind_group,
        }
    }
    pub fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            }],
        })
    }
}