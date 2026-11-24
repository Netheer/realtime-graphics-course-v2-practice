struct ShadowParameters {
    view_projection: mat4x4f,
    light_position_far: vec4f
}

var <immediate> shadow: ShadowParameters;

@group(1) @binding(2) var mask_texture: texture_2d<f32>;
@group(1) @binding(3) var material_sampler: sampler;

struct ShadowVertexIn {
    @location(0) position: vec3f,
    @location(2) texcoord: vec2f
}

struct ShadowVertexOut {
    @builtin(position) clip_position: vec4f,
    @location(0) texcoord: vec2f,
    @location(1) world_position: vec3f
}

@vertex
fn ShadowVertex(in: ShadowVertexIn) -> ShadowVertexOut {
    var out: ShadowVertexOut;
    let position = shadow.view_projection * vec4f(in.position, 1.0);
    out.clip_position = position;
    out.texcoord = in.texcoord;
    out.world_position = in.position;
    return out;
}

@fragment
fn ShadowFragment(in: ShadowVertexOut) -> @location(0) vec2f {
    let visibility = textureSample(mask_texture, material_sampler, in.texcoord).r;
    if visibility < 0.5 {
        discard;
    }

    let depth = in.clip_position.z;
    return vec2f(depth, depth * depth);
}

@fragment
fn PointShadowFragment(in: ShadowVertexOut) -> @location(0) vec2f {
    let visibility = textureSample(mask_texture, material_sampler, in.texcoord).r;
    if visibility < 0.5 {
        discard;
    }

    let distance_to_light = length(in.world_position - shadow.light_position_far.xyz);
    let depth = distance_to_light / shadow.light_position_far.w;

    if (depth >= 1.0) {
        discard;
    }
    return vec2f(depth, depth * depth);
}