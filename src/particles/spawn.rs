use crate::particles::particle::ParticleGpu;

pub fn spawn_grid(width: u32, depth: u32, spacing: f32) -> Vec<ParticleGpu> {
    let mut particles = Vec::with_capacity((width * depth) as usize);
    let half_width = (width.saturating_sub(1)) as f32 * spacing * 0.5;
    let half_depth = (depth.saturating_sub(1)) as f32 * spacing * 0.5;

    for z in 0..depth {
        for x in 0..width {
            let px = x as f32 * spacing - half_width;
            let pz = z as f32 * spacing - half_depth;
            let u = normalized_axis(x, width);
            let v = normalized_axis(z, depth);
            let edge_fade = (1.0 - (u - 0.5).abs() * 1.2).min(1.0 - (v - 0.5).abs() * 1.2);

            particles.push(ParticleGpu::surface_point(
                [px, 0.0, pz],
                [0.18 + 0.32 * u, 0.65 + 0.25 * edge_fade.max(0.0), 1.0],
                0.9 + 0.35 * edge_fade.max(0.0),
                hash_to_unit_float(x + z * width),
            ));
        }
    }

    particles
}

fn normalized_axis(value: u32, count: u32) -> f32 {
    if count <= 1 {
        0.5
    } else {
        value as f32 / (count - 1) as f32
    }
}

fn hash_to_unit_float(mut value: u32) -> f32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    value as f32 / u32::MAX as f32
}
