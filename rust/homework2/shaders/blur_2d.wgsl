struct BlurParameters {
    direction: vec2f,
    radius: i32,
    sigma: f32
}

var<immediate> blur: BlurParameters;

@group(0) @binding(0) var source_moments: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

struct BlurVertexOut{
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f
}

@vertex
fn BlurVertex(@builtin(vertex_index) index: u32) -> BlurVertexOut {
    let positions = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    let p = positions[index];

    var out: BlurVertexOut;
    out.position = vec4f(p, 0.0, 1.0);
    out.uv = p * vec2f(0.5, -0.5) + vec2f(0.5);
    return out;
}

@fragment
fn BlurFragment(in: BlurVertexOut) -> @location(0) vec2f {
    var moments_sum = vec2f(0.0);
    var weight_sum = 0.0;

    for (var i: i32 = -blur.radius; i <= blur.radius; i += 1) {
        let offset = f32(i);
        let weight = exp(-(offset * offset) / (2.0 * blur.sigma * blur.sigma));
        let coords = in.uv + blur.direction * offset;
        let moments = textureSampleLevel(source_moments, source_sampler, coords, 0.0).rg;

        moments_sum = moments_sum + moments * weight;
        weight_sum = weight_sum + weight;
    }

    return moments_sum / weight_sum;
}