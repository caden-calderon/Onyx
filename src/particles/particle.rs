/// GPU-side particle state.
///
/// WGSL mirror:
///
/// ```wgsl
/// struct ParticleGpu {
///     pos_age: vec4<f32>,
///     vel_life: vec4<f32>,
///     color_emit: vec4<f32>,
///     aux: vec4<f32>,
/// };
/// ```
///
/// `aux.zw` keep the rest XZ position for the first compute wave milestone.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleGpu {
    pub pos_age: [f32; 4],
    pub vel_life: [f32; 4],
    pub color_emit: [f32; 4],
    pub aux: [f32; 4],
}

impl ParticleGpu {
    pub fn surface_point(position: [f32; 3], color: [f32; 3], emission: f32, seed: f32) -> Self {
        Self {
            pos_age: [position[0], position[1], position[2], 0.0],
            vel_life: [0.0, 0.0, 0.0, f32::INFINITY],
            color_emit: [color[0], color[1], color[2], emission],
            aux: [seed, 0.0, position[0], position[2]],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ParticleGpu;

    #[test]
    fn particle_gpu_has_expected_layout_size() {
        assert_eq!(std::mem::size_of::<ParticleGpu>(), 64);
        assert_eq!(std::mem::align_of::<ParticleGpu>(), 4);
    }
}
