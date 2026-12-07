struct CameraUniforms {
    viewProjection: mat4x4f,
    position: vec3f,
}

struct VolumeUniforms {
    bboxMin: vec3f,
    bboxMax: vec3f,
    lightDirection: vec3f,
    lightIntensity: vec3f,
}

struct VertexIn {
    @location(0) position: vec3f,
}

struct VertexOut {
    @builtin(position) clipPosition: vec4f,
    @location(0) position: vec3f,
}

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
@group(0) @binding(1) var<uniform> volume: VolumeUniforms;
@group(0) @binding(2) var cloudTexture: texture_3d<f32>;
@group(0) @binding(3) var cloudSampler: sampler;
@group(0) @binding(4) var noiseTexture: texture_2d<f32>;

@vertex
fn vertexMain(in: VertexIn) -> VertexOut {
    let position = volume.bboxMin + in.position * (volume.bboxMax - volume.bboxMin);
    return VertexOut(
        camera.viewProjection * vec4f(position, 1.0),
        position
    );
}

fn min3(value: vec3f) -> f32 {
    return min(value.x, min(value.y, value.z));
}

fn max3(value: vec3f) -> f32 {
    return max(value.x, max(value.y, value.z));
}

fn intersectBBox(origin: vec3f, direction: vec3f) -> vec2f {
    let t0 = (volume.bboxMin - origin) / direction;
    let t1 = (volume.bboxMax - origin) / direction;

    let tmin = min(t0, t1);
    let tmax = max(t0, t1);

    return vec2f(max3(tmin), min3(tmax));
}

const PI = 3.141592653589793;

fn density(p: vec3f) -> f32 {
    let inbox_coords = (p - volume.bboxMin) / (volume.bboxMax - volume.bboxMin);
    let density = textureSampleLevel(cloudTexture, cloudSampler, inbox_coords, 0.0).r;
    return density;
}

fn lightOpticalDepth(p: vec3f, extinction: vec3f) -> vec3f {
    let bounds = intersectBBox(p, volume.lightDirection);
    let tExit = bounds.y;
    var opticalDepth = vec3f(0.0);
    let dt = tExit / 16.0;
    for (var i = 0; i < 16; i += 1) {
        let t = (f32(i) + 0.5) * dt;
        let global_t = p + t * volume.lightDirection;
        opticalDepth += extinction * density(global_t) * dt;
    }

    return opticalDepth;
}

@fragment
fn fragmentMain(in: VertexOut) -> @location(0) vec4f {
    let direction = normalize(in.position - camera.position);
    let bounds = intersectBBox(camera.position, direction);
    const absorption = vec3f(1.0);
    const scattering = vec3f(3.0, 9.0, 12.0);
    let extinction = absorption + scattering;

    let tEnter = max(bounds.x, 0.0);
    let tExit = bounds.y;
    let dt = (tExit - tEnter) / 64.0;
    var opticalDepth = vec3f(0.0);
    var scatteredLight = vec3f(0.0);

    let pixel = vec2u(in.clipPosition.xy);
    let noiseCoord = pixel % textureDimensions(noiseTexture, 0);
    let jitter = textureLoad(noiseTexture, vec2i(noiseCoord), 0).r;

    for (var i = 0; i < 64; i += 1) {
        let t = tEnter + (f32(i) + jitter) * dt;
        let global_t = camera.position + t * direction;
        let rho = density(global_t);
        opticalDepth += extinction * rho * dt;
        let lightDepth = lightOpticalDepth(global_t, extinction);
        scatteredLight += volume.lightIntensity * exp(-lightDepth) * exp(-opticalDepth) * rho * scattering * dt / (4.0 * PI);
    }

    return vec4f(scatteredLight + vec3f(0.6, 0.8, 1.0) * exp(-opticalDepth), 1.0);
}
