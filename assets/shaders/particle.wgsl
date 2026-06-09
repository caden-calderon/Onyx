struct FrameUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    camera_right: vec4<f32>,
    camera_up: vec4<f32>,
    time_dt: vec4<f32>,
    mouse: vec4<f32>,
    viewport: vec4<f32>,
    render_params: vec4<f32>,
};

struct ParticleGpu {
    pos_age: vec4<f32>,
    vel_life: vec4<f32>,
    color_emit: vec4<f32>,
    aux: vec4<f32>,
};

struct ParticleBuffer {
    particles: array<ParticleGpu>,
};

@group(0) @binding(0)
var<uniform> frame: FrameUniforms;

@group(0) @binding(1)
var<storage, read> particle_buffer: ParticleBuffer;

struct VertexInput {
    @location(0) local_position: vec2<f32>,
    @builtin(instance_index) instance_index: u32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local_position: vec2<f32>,
    @location(1) color_emit: vec4<f32>,
    @location(2) energy_seed: vec2<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    let particle = particle_buffer.particles[input.instance_index];
    let center = particle.pos_age.xyz;
    let splat_size = frame.render_params.x;
    let world_position =
        center
        + frame.camera_right.xyz * input.local_position.x * splat_size
        + frame.camera_up.xyz * input.local_position.y * splat_size;

    var output: VertexOutput;
    output.clip_position = frame.view_proj * vec4<f32>(world_position, 1.0);
    output.local_position = input.local_position;
    output.color_emit = particle.color_emit;
    output.energy_seed = vec2<f32>(particle.aux.y, particle.aux.x);
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let r = length(input.local_position);

    if (r > 1.0) {
        discard;
    }

    let core = exp(-r * r * 12.0);
    let halo = exp(-r * r * 2.35);
    let glow = core + halo * 0.38 * frame.render_params.z;
    let seed_twinkle = 0.92 + 0.08 * sin(input.energy_seed.y * 47.0);
    let emission = input.color_emit.a * frame.render_params.y * seed_twinkle;
    let rgb = input.color_emit.rgb * glow * emission;

    return vec4<f32>(rgb, glow);
}
