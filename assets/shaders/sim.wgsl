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

struct FieldGpu {
    kind_flags: vec4<u32>,
    p0: vec4<f32>,
    p1: vec4<f32>,
    p2: vec4<f32>,
    p3: vec4<f32>,
};

struct ParticleBuffer {
    particles: array<ParticleGpu>,
};

struct FieldBuffer {
    fields: array<FieldGpu>,
};

@group(0) @binding(0)
var<storage, read> particles_in: ParticleBuffer;

@group(0) @binding(1)
var<storage, read_write> particles_out: ParticleBuffer;

@group(0) @binding(2)
var<uniform> frame: FrameUniforms;

@group(0) @binding(3)
var<storage, read> field_buffer: FieldBuffer;

const FIELD_KIND_WAVE: u32 = 0u;
const FIELD_KIND_RIPPLE: u32 = 2u;

fn safe_normalize(v: vec2<f32>) -> vec2<f32> {
    let len_sq = dot(v, v);
    if (len_sq < 0.000001) {
        return vec2<f32>(1.0, 0.0);
    }
    return v * inverseSqrt(len_sq);
}

fn sample_wave(field: FieldGpu, rest_xz: vec2<f32>, time_seconds: f32) -> vec2<f32> {
    let direction = safe_normalize(field.p0.xy);
    let amplitude = field.p0.z;
    let frequency = field.p0.w;
    let speed = field.p1.x;
    let phase_offset = field.p1.y;
    let phase = dot(direction, rest_xz) * frequency + time_seconds * speed + phase_offset;
    let height = amplitude * sin(phase);
    let energy = abs(amplitude * cos(phase));
    return vec2<f32>(height, energy);
}

fn sample_ripple(field: FieldGpu, rest_xz: vec2<f32>, time_seconds: f32) -> vec2<f32> {
    let center = field.p0.xy;
    let amplitude = field.p0.z;
    let frequency = field.p0.w;
    let speed = field.p1.x;
    let phase_offset = field.p1.y;
    let falloff = max(field.p1.z, 0.001);
    let radius = distance(rest_xz, center);
    let phase = radius * frequency - time_seconds * speed + phase_offset;
    let envelope = exp(-radius * falloff);
    let height = amplitude * sin(phase) * envelope;
    let energy = abs(amplitude * cos(phase) * envelope);
    return vec2<f32>(height, energy);
}

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let index = global_id.x;
    let particle_count = u32(frame.time_dt.z);

    if (index >= particle_count) {
        return;
    }

    var particle = particles_in.particles[index];
    let rest_xz = particle.aux.zw;
    let time_seconds = frame.time_dt.x;
    let requested_field_count = u32(frame.time_dt.w);
    let available_field_count = arrayLength(&field_buffer.fields);
    let field_count = min(requested_field_count, available_field_count);

    var height = 0.0;
    var energy = 0.0;

    for (var i = 0u; i < field_count; i = i + 1u) {
        let field = field_buffer.fields[i];
        let enabled = field.kind_flags.z != 0u;

        if (enabled && field.kind_flags.x == FIELD_KIND_WAVE) {
            let sample = sample_wave(field, rest_xz, time_seconds);
            height = height + sample.x;
            energy = energy + sample.y;
        }

        if (enabled && field.kind_flags.x == FIELD_KIND_RIPPLE) {
            let sample = sample_ripple(field, rest_xz, time_seconds);
            height = height + sample.x;
            energy = energy + sample.y;
        }
    }

    let height_tint = clamp(height * 0.85 + 0.5, 0.0, 1.0);
    let energy_tint = clamp(energy * 1.8, 0.0, 1.0);
    let trough_color = vec3<f32>(0.08, 0.36, 0.88);
    let mid_color = vec3<f32>(0.16, 0.78, 1.0);
    let crest_color = vec3<f32>(0.78, 1.0, 1.0);
    let color = mix(mix(trough_color, mid_color, height_tint), crest_color, energy_tint * 0.45);

    particle.pos_age = vec4<f32>(rest_xz.x, height, rest_xz.y, particle.pos_age.w + frame.time_dt.y);
    particle.vel_life = vec4<f32>(0.0, 0.0, 0.0, particle.vel_life.w);
    particle.color_emit = vec4<f32>(color, 0.75 + energy_tint * 0.8);
    particle.aux = vec4<f32>(particle.aux.x, energy, rest_xz.x, rest_xz.y);

    particles_out.particles[index] = particle;
}
