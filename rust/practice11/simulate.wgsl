struct SimParams {
    dt: f32,
    activeCount: u32,
    padding: vec2u
}

struct Particle {
    position: vec3f,
    size: f32,
    rotation: f32,
    age: f32,
    lifetime: f32,
    rngState: u32,
}

@group(0) @binding(0) var<uniform> params: SimParams;
@group(0) @binding(1) var<storage, read_write> particles: array<Particle>;

@compute @workgroup_size(64)
fn computeMain(@builtin(global_invocation_id) id: vec3u) {
    let index = id.x;
    if (index >= params.activeCount) {
        return;
    }

    var particle = particles[index];

    if (particle.age < 0.0) {
        particle = spawnParticle(particle.rngState);
    } else {
        particle.age += params.dt;

        if (particle.age >= particle.lifetime) {
            particle = spawnParticle(particle.rngState);
        } else {
            particle.position += vec3f(0.0, 0.5, 0.0) * params.dt;
            particle.rotation += 0.8 * params.dt;
            particle.size *= exp(-0.15 * params.dt);
        }
    }

    particles[index] = particle;
}

fn random01(state: ptr<function, u32>) -> f32 {
    var value = *state;
    value = value ^ (value << 13u);
    value = value ^ (value >> 17u);
    value = value ^ (value << 5u);
    *state = value;

    return f32(value >> 8u) / 16777216.0;
}

fn spawnParticle(oldState: u32) -> Particle {
    var state = oldState;

    let x = -2.0 + 4.0 * random01(&state);
    let y = -0.7 + 0.4 * random01(&state);
    let z = -2.0 + 4.0 * random01(&state);
    let size = 0.02 + 0.06 * random01(&state);
    let rotation = 6.28318530718 * random01(&state);
    let lifetime = 2.0 + 2.0 * random01(&state);

    return Particle(vec3f(x, y, z), size, rotation, 0.0, lifetime, state);
}
