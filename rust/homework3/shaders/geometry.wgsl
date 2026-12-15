struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>
}

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>
}

struct CameraUniforms {
    view_projection: mat4x4<f32>
}

struct MaterialUniforms {
    base_color_factor: vec4<f32>,
    metallic: f32,
    roughness: f32,
    padding: vec2<f32>
}

struct GBufferOut {
    @location(0) albedo: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) material_parameters: vec4<f32>
}

@group(0) @binding(0) var<uniform> camera: CameraUniforms;

@group(1) @binding(0) var albedo_texture: texture_2d<f32>;
@group(1) @binding(1) var albedo_sampler: sampler;
@group(1) @binding(2) var<uniform> material: MaterialUniforms;

@vertex
fn VertexMain(in: VertexIn) -> VertexOut {
    var out: VertexOut;

    out.clip_position = camera.view_projection * vec4<f32>(in.position, 1.0);
    out.world_normal = in.normal;
    out.uv = in.uv;
    return out;
}

@fragment
fn FragmentMain(in: VertexOut) -> GBufferOut {
    let texel = textureSample(albedo_texture, albedo_sampler, in.uv);
    let albedo = texel * material.base_color_factor;

    let normal = normalize(in.world_normal);

    var out: GBufferOut;
    out.albedo = vec4<f32>(albedo.rgb, 1.0);
    out.normal = vec4<f32>(normal * 0.5 + vec3<f32>(0.5), 1.0);
    out.material_parameters = vec4<f32>(material.metallic, material.roughness, 0.0, 1.0);
    return out;
}