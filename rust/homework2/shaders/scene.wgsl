const PI: f32 = 3.14159265;
const SHADOW_BIAS: f32 = 0.0002;
const VSM_MIN_VARIANCE: f32 = 0.000001;
const VSM_BLEEDING_THRESHOLD: f32 = 0.2;

struct FrameUniforms {
    view_projection: mat4x4f,
    camera_position: vec4f,
    ambient: vec4f,
    directional_direction: vec4f,
    direction_intensity: vec4f,
    point_position: vec4f,
    point_intensity: vec4f,
    point_attenuation: vec4f,
    directional_shadow_matrix: mat4x4f
}

struct MaterialUniforms {
    specular: vec3f,
    shininess: f32
}

@group(0) @binding(0) var<uniform> frame: FrameUniforms;

@group(1) @binding(0) var<uniform> material: MaterialUniforms;
@group(1) @binding(1) var albedo_texture: texture_2d<f32>;
@group(1) @binding(2) var mask_texture: texture_2d<f32>;
@group(1) @binding(3) var material_sampler: sampler;
@group(2) @binding(0) var directional_moments: texture_2d<f32>;
@group(2) @binding(1) var shadow_sampler: sampler;
@group(2) @binding(2) var point_moments: texture_cube<f32>;

struct VertexIn {
    @location (0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) texcoord: vec2f
}

struct VertexOut {
    @builtin(position) clip_position: vec4f,
    @location(0) world_position: vec3f,
    @location(1) normal: vec3f,
    @location(2) texcoord: vec2f
}

fn phong(
    albedo: vec3f,
    normal: vec3f,
    light_direction: vec3f,
    view_direction: vec3f,
    intensity: vec3f
) -> vec3f {
    let diffuse_factor = max(dot(normal, light_direction), 0.0);
    if diffuse_factor == 0.0 {
        return vec3f(0.0);
    }

    let reflected = reflect(-light_direction, normal);
    let specular = material.specular * (material.shininess + 2.0) / (2.0 * PI) * pow(max(dot(reflected, view_direction), 0.0), material.shininess);

    return intensity * diffuse_factor * (albedo + specular);
}

fn directional_visibility(world_position: vec3f) -> f32 {
    let clip = frame.directional_shadow_matrix * vec4f(world_position, 1.0);
    if (clip.x < -1 || clip.x > 1 || clip.y < -1 || clip.y > 1 || clip.z < 0 || clip.z > 1) {
        return 1.0;
    }

    let uv = clip.xy * vec2f(0.5, -0.5) + vec2f(0.5);
    let moments = textureSampleLevel(directional_moments, shadow_sampler, uv, 0.0).rg;

    return vsm_visibility(moments, clip.z - SHADOW_BIAS);
}

fn vsm_visibility(moments: vec2f, depth: f32) -> f32 {
    if (depth < moments.x) {
            return 1.0;
    } else {
        let variance = max(moments.y - moments.x * moments.x, VSM_MIN_VARIANCE);
        let p = variance / (variance + (depth - moments.x) * (depth - moments.x));

        return clamp((p - VSM_BLEEDING_THRESHOLD) / (1.0 - VSM_BLEEDING_THRESHOLD),
        0.0, 1.0);
    }
}

fn point_visibility(world_position: vec3f) -> f32 {
    let from_light = world_position - frame.point_position.xyz;
    let distance_to_light = length(from_light);
    let far = frame.point_position.w;

    if (distance_to_light < 0.0001 || distance_to_light >= far) {
        return 1.0;
    }
    let moments = textureSampleLevel(point_moments, shadow_sampler, from_light / distance_to_light, 0.0).rg;

    return vsm_visibility(moments, distance_to_light / far - SHADOW_BIAS);
}

@vertex
fn VertexMain(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip_position = frame.view_projection * vec4f(in.position, 1.0);
    out.world_position = in.position;
    out.normal = in.normal;
    out.texcoord = in.texcoord;
    return out;
}

@fragment
fn FragmentMain(in: VertexOut) -> @location(0) vec4f {
    let albedo = textureSample(albedo_texture, material_sampler, in.texcoord).rgb;
    let mask = textureSample(mask_texture, material_sampler, in.texcoord).r;
    if (mask < 0.5) {
        discard;
    }

    let normal = normalize(in.normal);
    let view_direction = normalize(frame.camera_position.xyz - in.world_position);

    let directional_shadow = directional_visibility(in.world_position);

    var color = albedo * frame.ambient.xyz;
    color = color +
    phong(albedo, normal, normalize(-frame.directional_direction.xyz), view_direction, frame.direction_intensity.xyz) * directional_shadow;

    let to_light = frame.point_position.xyz - in.world_position;
    let distance = length(to_light);
    let light_direction = to_light / max(distance, 0.0001);
    let attenuation = 1.0 / (frame.point_attenuation.x + frame.point_attenuation.y * distance + frame.point_attenuation.z * distance * distance);
    color = color + phong(albedo, normal, light_direction, view_direction, frame.point_intensity.xyz * attenuation) * point_visibility(in.world_position);

    return vec4f(color, 1.0);
}