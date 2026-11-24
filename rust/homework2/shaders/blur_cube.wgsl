struct CubeBlurParameters {
    direction: vec2f,
    radius: i32,
    sigma: f32,
    face: u32,
    padding: u32,
}

var<immediate> blur: CubeBlurParameters;

@group(0) @binding(0) var source_moments: texture_cube<f32>;
@group(0) @binding(1) var source_sampler: sampler;

struct BlurVertexOut{
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f
}

fn face_direction(face: u32, uv: vec2f) -> vec3f {
    let q = uv * 2.0 - vec2f(1.0);

    if (face == 0) {
        return vec3f(1.0, -q.y, -q.x);
    } else if (face == 1) {
        return vec3f(-1.0, -q.y, q.x);
    } else if (face == 2) {
        return vec3f(q.x, 1.0, q.y);
    } else if (face == 3) {
        return vec3f(q.x, -1.0, -q.y);
    } else if (face == 4) {
        return vec3f(q.x, -q.y, 1.0);
    } else {
        return vec3f(-q.x, -q.y, -1.0);
    }
}

@fragment
fn CubeBlurFragment(input: BlurVertexOut) -> @location(0) vec2f {
    var moments_sum = vec2f(0.0);
        var weight_sum = 0.0;

        for (var i: i32 = -blur.radius; i <= blur.radius; i += 1) {
            let offset = f32(i);
            let weight = exp(-(offset * offset) / (2.0 * blur.sigma * blur.sigma));
            let coords = input.uv + blur.direction * offset;
            let direction = face_direction(blur.face, coords);
            let moments = textureSampleLevel(
                source_moments, source_sampler, direction, 0.0
            ).rg;

            moments_sum = moments_sum + moments * weight;
            weight_sum = weight_sum + weight;
        }

        return moments_sum / weight_sum;
}