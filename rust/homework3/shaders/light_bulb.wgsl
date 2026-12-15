struct CameraUniforms {
    view_projection: mat4x4<f32>
}

@group(0) @binding(0) var<uniform> camera: CameraUniforms;

struct BulbVertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec3<f32>
}

@vertex
fn VertexMain(@location(0) unit_position: vec3<f32>, @location(1) position: vec3<f32>, @location(2) radius: f32, @location(3) color: vec4<f32>) -> BulbVertexOut {
    let world_position = position + unit_position * radius * 0.02;

    var out: BulbVertexOut;
    out.clip_position = camera.view_projection * vec4<f32>(world_position, 1.0);
    out.color = color.rgb;
    return out;
}

@fragment
fn FragmentMain(in: BulbVertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}