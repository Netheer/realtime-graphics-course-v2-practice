use std::path::Path;
use glam::{Mat3, Mat4, Vec3};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

struct PrimitiveData {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    material_index: Option<usize>
}

pub(crate) struct Mesh {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) index_count: u32,
    pub(crate) material_index: Option<usize>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MaterialUniforms {
    base_color_factor: [f32; 4],
    metallic: f32,
    roughness: f32,
    padding: [f32; 2]
}

pub(crate) struct Material {
    pub(crate) bind_group: wgpu::BindGroup
}

pub(crate) struct Scene {
    pub(crate) meshes: Vec<Mesh>,
    pub(crate) materials: Vec<Material>,
    pub(crate) default_material: Material
}

impl Mesh {
    fn from_primitive(device: &wgpu::Device, data: PrimitiveData) -> Self {
        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&data.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&data.indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: data.indices.len() as u32,
            material_index: data.material_index
        }
    }
}

impl Scene {
    pub(crate) fn load(device: &wgpu::Device, queue: &wgpu::Queue, path: &Path, material_layout: &wgpu::BindGroupLayout) -> Self {
        let (document, buffers, images) = gltf::import(path)
            .unwrap_or_else(|err| panic!("Не удалось открыть {}: {err}", path.display()));

        let mut albedo_images = vec![None; images.len()];

        for material in document.materials() {
            let pbr = material.pbr_metallic_roughness();

            if let Some(info) = pbr.base_color_texture() {
                let image_index = info.texture().source().index();

                if albedo_images[image_index].is_none() {
                    albedo_images[image_index] = Some(crate::texture::upload_albedo(
                        device,
                        queue,
                        &images[image_index],
                    ));
                }
            }
        }

        let white_image = gltf::image::Data {
            pixels: vec![255, 255, 255, 255],
            format: gltf::image::Format::R8G8B8A8,
            width: 1,
            height: 1,
        };

        let white_albedo = crate::texture::upload_albedo(device, queue, &white_image);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let mut materials = Vec::new();

        for material in document.materials() {
            let pbr = material.pbr_metallic_roughness();

            let albedo = match pbr.base_color_texture() {
                Some(info) => {
                    let index = info.texture().source().index();
                    albedo_images[index].as_ref().unwrap()
                }
                None => &white_albedo
            };

            let uniforms = MaterialUniforms {
                base_color_factor: pbr.base_color_factor(),
                metallic: pbr.metallic_factor(),
                roughness: pbr.roughness_factor(),
                padding: [0.0; 2],
            };

            materials.push(Material::new(device, material_layout, albedo, &sampler, uniforms));
        }

        let default_uniforms = MaterialUniforms {
            base_color_factor: [1.0; 4],
            metallic: 1.0,
            roughness: 1.0,
            padding: [0.0; 2],
        };

        let default_material = Material::new(device, material_layout, &white_albedo, &sampler, default_uniforms);

        let geometry = load_geometry(&document, &buffers);
        let mut meshes = Vec::with_capacity(geometry.len());

        for data in geometry {
            meshes.push(Mesh::from_primitive(device, data));
        }

        Self { meshes, materials, default_material }
    }
}

impl Material {
    pub(crate) fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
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
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }
            ],
        })
    }

    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        albedo: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        uniforms: MaterialUniforms,
    ) -> Self {
        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(albedo),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: buffer.as_entire_binding(),
                }
            ],
        });

        Self { bind_group }
    }
}
fn read_primitive(
    primitive: &gltf::Primitive<'_>,
    buffers: &[gltf::buffer::Data],
) -> PrimitiveData {
    let reader = primitive.reader(|buffer| {
        Some(buffers[buffer.index()].0.as_slice())
    });

    let positions: Vec<_> = reader.read_positions().unwrap().collect();
    let normals = reader.read_normals().unwrap();

    let pbr = primitive.material().pbr_metallic_roughness();
    let uvs: Vec<[f32; 2]> = match pbr.base_color_texture() {
        Some(texture_info) => reader
            .read_tex_coords(texture_info.tex_coord())
            .unwrap()
            .into_f32()
            .collect(),
        None => vec![[0.0, 0.0]; positions.len()],
    };

    let vertices: Vec<Vertex> = positions
        .into_iter()
        .zip(normals)
        .zip(uvs)
        .map(|((position, normal), uv)| Vertex {
            position,
            normal,
            uv,
        })
        .collect();

    let indices = match reader.read_indices() {
        Some(values) => values.into_u32().collect(),
        None => (0..vertices.len() as u32).collect(),
    };

    PrimitiveData {
        vertices,
        indices,
        material_index: primitive.material().index(),
    }
}

fn visit_node<'a>(
    node: gltf::Node<'a>,
    parent_world: Mat4,
    visit: &mut impl FnMut(Mat4, gltf::Primitive<'a>),
) {
    let local = Mat4::from_cols_array_2d(&node.transform().matrix());
    let world = parent_world * local;

    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            visit(world, primitive);
        }
    }

    for child in node.children() {
        visit_node(child, world, visit);
    }
}

fn bake_transform(data: &mut PrimitiveData, world: Mat4) {
    let linear = Mat3::from_mat4(world);
    let normal_matrix = linear.inverse().transpose();

    for vertex in &mut data.vertices {
        let position = Vec3::from_array(vertex.position);
        vertex.position = world.transform_point3(position).to_array();

        let normal = Vec3::from_array(vertex.normal);
        vertex.normal = (normal_matrix * normal).normalize_or_zero().to_array();
    }

    if linear.determinant() < 0.0 {
        for triangle in data.indices.chunks_exact_mut(3) {
            triangle.swap(1, 2);
        }
    }
}

fn load_geometry(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> Vec<PrimitiveData> {
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .unwrap();

    let mut geometry = Vec::new();

    for root in scene.nodes() {
        visit_node(root, Mat4::IDENTITY, &mut |world, primitive| {
            let mut data = read_primitive(&primitive, buffers);
            bake_transform(&mut data, world);
            geometry.push(data);
        });
    }

    geometry
}

pub(crate) fn load_reflection_meshes(
    device: &wgpu::Device,
    path: &Path
) -> Vec<Mesh> {
    let (document, buffers, _) = gltf::import(path)
        .unwrap();

    let mut geometry = load_geometry(&document, &buffers);

    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);

    for primitive in &geometry {
        for vertex in &primitive.vertices {
            let position = Vec3::from_array(vertex.position);
            min = min.min(position);
            max = max.max(position);
        }
    }

    let center = (min + max) * 0.5;
    let mut meshes = Vec::with_capacity(geometry.len());

    for mut primitive in geometry.drain(..) {
        for vertex in &mut primitive.vertices {
            vertex.position = (Vec3::from_array(vertex.position) - center).to_array();
        }

        meshes.push(Mesh::from_primitive(device, primitive));
    }

    meshes
}
