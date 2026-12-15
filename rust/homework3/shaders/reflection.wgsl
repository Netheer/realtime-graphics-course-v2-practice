struct CameraUniforms {
    view_projection: mat4x4<f32>,
    inverse_view_projection: mat4x4<f32>,
    world_position: vec4<f32>
}

struct ReflectionUniforms {
    center_scale: vec4<f32>
}

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
@group(1) @binding(0) var environment: texture_cube<f32>;
@group(1) @binding(1) var environment_sampler: sampler;
@group(1) @binding(2) var<uniform> object: ReflectionUniforms;

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>
}

@vertex
fn VertexMain(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>) -> VertexOut {
    let world_position = object.center_scale.xyz + position * object.center_scale.w;

    var out: VertexOut;
    out.clip_position = camera.view_projection * vec4<f32>(world_position, 1.0);
    out.world_position = world_position;
    out.world_normal = normal;
    return out;
}


@fragment
fn FragmentMain(in: VertexOut) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let incident = normalize(in.world_position - camera.world_position.xyz);
    let reflected = reflect(incident, normal);

    let cube_direction = vec3<f32>(reflected.x, reflected.y, -reflected.z);
    let color = textureSampleLevel(environment, environment_sampler, cube_direction, 0.0);
    return vec4<f32>(color.rgb, 1.0);
}