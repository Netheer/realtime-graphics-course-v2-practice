struct VertexIn {
    @builtin(vertex_index) vertexIndex: u32,
    @location(0) position: vec3f,
    @location(1) size: f32,
    @location(2) rotation: f32,
    @location(3) age: f32,
    @location(4) lifetime: f32,
}

struct VertexOut {
    @builtin(position) position: vec4f,
    @location(0) texcoord: vec2f,
    @location(1) fade: f32,
}

struct Camera {
    viewProjection: mat4x4f,
    position: vec3f,
}

const UP = vec3f(0.0, 1.0, 0.0);
const RIGHT = vec3f(1.0, 0.0, 0.0);

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var particleTexture: texture_2d<f32>;
@group(0) @binding(2) var particleSampler: sampler;
@group(0) @binding(3) var particlePalette: texture_1d<f32>;

const QUAD_VERTICES = array<vec2f, 6>(
    vec2f(-1.0, -1.0),
    vec2f( 1.0, -1.0),
    vec2f(-1.0,  1.0),
    vec2f(-1.0,  1.0),
    vec2f( 1.0, -1.0),
    vec2f( 1.0,  1.0),
);

@vertex
fn vertexMain(in: VertexIn) -> VertexOut {
    let normal = normalize(camera.position - in.position);

    var right = cross(normal, UP);
    if length(right) < 0.001 {
        right = cross(normal, RIGHT);
    }

    right = normalize(right);
    let up = normalize(cross(right, normal));

    let vertex = QUAD_VERTICES[in.vertexIndex];

    let c = cos(in.rotation);
    let s = sin(in.rotation);

    let rotated = vec2f(vertex.x * c - vertex.y * s, vertex.x * s + vertex.y * c);

    let position = in.position + in.size * (rotated.x * right + rotated.y * up);

    var fade = 0.0;
    if (in.age >= 0.0 && in.lifetime > 0.0) {
        fade = clamp(1.0 - in.age / in.lifetime, 0.0, 1.0);
    }

    return VertexOut(
        camera.viewProjection * vec4f(position, 1.0),
        vertex * 0.5 + vec2f(0.5),
        fade
    );
}

@fragment
fn fragmentMain(in: VertexOut) -> @location(0) vec4f {
    let mask = textureSample(particleTexture, particleSampler, in.texcoord).r;

    let alpha = clamp(mask * in.fade, 0.0, 1.0);

    let paletteColor = textureSample(particlePalette, particleSampler, alpha).rgb;

    return vec4f(paletteColor, alpha);
}
