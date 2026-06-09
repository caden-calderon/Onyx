#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub enum FieldKind {
    Wave = 0,
    GerstnerWave = 1,
    Ripple = 2,
    Vortex = 3,
    Attractor = 4,
    GravityWell = 5,
    CurlNoise = 6,
    Noise = 7,
}

/// Fixed GPU field descriptor.
///
/// The descriptor is intentionally concrete: CPU-side field definitions compile
/// into this POD layout, then WGSL can switch on `kind_flags.x`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FieldGpu {
    pub kind_flags: [u32; 4],
    pub p0: [f32; 4],
    pub p1: [f32; 4],
    pub p2: [f32; 4],
    pub p3: [f32; 4],
}

impl FieldGpu {
    pub const fn disabled() -> Self {
        Self {
            kind_flags: [0, 0, 0, 0],
            p0: [0.0; 4],
            p1: [0.0; 4],
            p2: [0.0; 4],
            p3: [0.0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WaveField {
    pub direction: [f32; 2],
    pub amplitude: f32,
    pub frequency: f32,
    pub speed: f32,
    pub phase: f32,
}

impl WaveField {
    pub fn compile(self) -> FieldGpu {
        FieldGpu {
            kind_flags: [FieldKind::Wave as u32, 0, 1, 0],
            p0: [
                self.direction[0],
                self.direction[1],
                self.amplitude,
                self.frequency,
            ],
            p1: [self.speed, self.phase, 0.0, 0.0],
            p2: [0.0; 4],
            p3: [0.0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RippleField {
    pub center: [f32; 2],
    pub amplitude: f32,
    pub frequency: f32,
    pub speed: f32,
    pub phase: f32,
    pub falloff: f32,
}

impl RippleField {
    pub fn compile(self) -> FieldGpu {
        FieldGpu {
            kind_flags: [FieldKind::Ripple as u32, 0, 1, 0],
            p0: [
                self.center[0],
                self.center[1],
                self.amplitude,
                self.frequency,
            ],
            p1: [self.speed, self.phase, self.falloff, 0.0],
            p2: [0.0; 4],
            p3: [0.0; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FieldGpu;

    #[test]
    fn field_gpu_has_expected_layout_size() {
        assert_eq!(std::mem::size_of::<FieldGpu>(), 80);
        assert_eq!(std::mem::align_of::<FieldGpu>(), 4);
    }
}
