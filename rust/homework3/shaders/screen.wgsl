@group(0) @binding(0) var source_color: texture_2d<f32>;

@vertex
fn VertexMain(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );

    return vec4<f32>(positions[index], 0.0, 1.0);
}

fn aces(color: vec3<f32>) -> vec3<f32> {
    let x = max(color, vec3<f32>(0.0));
    let numerator = x * (2.51 * x + vec3<f32>(0.03));
    let denominator = x * (2.43 * x + vec3<f32>(0.59)) + vec3<f32>(0.14);
    return clamp(numerator / denominator, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn OutputMain(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(position.xy);
    let hdr = textureLoad(source_color, pixel, 0).rgb;
    return vec4<f32>(aces(hdr), 1.0);
}

@fragment
fn AmbientMain(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(position.xy);
    let albedo = textureLoad(source_color, pixel, 0).rgb;
    let ambient_light = vec3<f32>(0.12);
    return vec4<f32>(albedo * ambient_light, 1.0);
}