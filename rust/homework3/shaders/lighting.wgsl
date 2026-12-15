struct CameraUniforms {
    view_projection: mat4x4<f32>,
    inverse_view_projection: mat4x4<f32>,
    world_position: vec4<f32>
}

struct PointLight {
    position: vec3<f32>,
    radius: f32,
    color: vec4<f32>
}

struct LightVertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) position: vec3<f32>,
    @location(1) @interpolate(flat) radius: f32,
    @location(2) @interpolate(flat) color: vec4<f32>
}

const PI2 = 6.2831853;

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
@group(1) @binding(0) var scene_albedo: texture_2d<f32>;
@group(1) @binding(1) var scene_normal: texture_2d<f32>;
@group(1) @binding(2) var scene_material: texture_2d<f32>;
@group(1) @binding(3) var scene_depth: texture_depth_2d;

@vertex
fn VertexMain(@location(0) unit_position: vec3<f32>, @location(1) position: vec3<f32>, @location(2) radius: f32, @location(3) color: vec4<f32>) -> LightVertexOut {
    let sphere_position = position + unit_position * radius;

    var out: LightVertexOut;
    out.clip_position = camera.view_projection * vec4<f32>(sphere_position, 1.0);
    out.position = position;
    out.radius = radius;
    out.color = color;
    return out;
}

@fragment
fn FragmentMain(in: LightVertexOut) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.clip_position.xy);
    let light = PointLight(in.position, in.radius, in.color);
    let contribution = point_light_contribution(pixel, light);
    return vec4<f32>(contribution, 0.0);
}

fn reconstruct_world_position(pixel: vec2<i32>, depth: f32) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(scene_depth));
    let uv = (vec2<f32>(pixel) + vec2<f32>(0.5)) / size;

    let normalized_coords = vec3<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, depth);

    let world_h = camera.inverse_view_projection * vec4<f32>(normalized_coords, 1.0);
    return world_h.xyz / world_h.w;
}

fn point_light_contribution(pixel: vec2<i32>, light: PointLight) -> vec3<f32> {
    let depth = textureLoad(scene_depth, pixel, 0);
    if depth >= 1.0 {
        return vec3<f32>(0.0);
    }

    let surface_position = reconstruct_world_position(pixel, depth);
    let to_light = light.position - surface_position;
    let distance_squared = dot(to_light, to_light);

    if distance_squared >= light.radius * light.radius || distance_squared <= 1e-8 {
        return vec3<f32>(0.0);
    }

    let light_direction = normalize(to_light);

    let packed_normal = textureLoad(scene_normal, pixel, 0).rgb;
    let normal = normalize(packed_normal * 2.0 - vec3<f32>(1.0));

    let cos = max(dot(normal, light_direction), 0.0);
    if cos == 0.0 {
        return vec3<f32>(0.0);
    }

    let albedo = textureLoad(scene_albedo, pixel, 0).rgb;
    let parameters = textureLoad(scene_material, pixel, 0).rg;

    let metallic = parameters.r;
    let roughness = clamp(parameters.g, 0.01, 1.0);

    let to_camera = camera.world_position.xyz - surface_position;
    let view_direction = to_camera / max(length(to_camera), 0.0001);
    let reflected = reflect(-light_direction, normal);

    let power = 1.0 / (roughness * roughness) - 1.0;
    let alignment = max(dot(reflected, view_direction), 0.0);
    var highlight = 1.0;
    if power > 0.0 {
        highlight = pow(alignment, power);
    }

    let specular = metallic * (power + 2.0) / PI2 * highlight;

    let relative_distance_squared = distance_squared / (light.radius * light.radius);
    let radius_fade = max(0.0, 1.0 - relative_distance_squared * relative_distance_squared);
    let attenuation = radius_fade / (1.0 + distance_squared);

    return light.color.rgb * attenuation * cos * (albedo + vec3<f32>(specular));
}