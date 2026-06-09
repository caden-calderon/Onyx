use std::f32::consts::{FRAC_PI_2, PI};

use crate::fields::field_gpu::{FieldGpu, RippleField, WaveField};

#[derive(Clone, Debug)]
pub struct SceneControls {
    pub paused: bool,
    pub time_scale: f32,
    pub render: RenderControls,
    pub waves: [WaveControls; 2],
    pub ripple: RippleControls,
}

impl Default for SceneControls {
    fn default() -> Self {
        Self {
            paused: false,
            time_scale: 1.0,
            render: RenderControls::default(),
            waves: [
                WaveControls {
                    name: "Long swell",
                    enabled: true,
                    angle: 0.18,
                    amplitude: 0.35,
                    frequency: 1.4,
                    speed: 0.8,
                    phase: 0.0,
                },
                WaveControls {
                    name: "Cross wave",
                    enabled: true,
                    angle: FRAC_PI_2 + 0.25,
                    amplitude: 0.18,
                    frequency: 2.1,
                    speed: 1.3,
                    phase: 1.7,
                },
            ],
            ripple: RippleControls::default(),
        }
    }
}

impl SceneControls {
    pub fn compile_fields(&self) -> Vec<FieldGpu> {
        let mut fields = Vec::with_capacity(3);

        for wave in &self.waves {
            if wave.enabled {
                fields.push(wave.compile());
            }
        }

        if self.ripple.enabled {
            fields.push(self.ripple.compile());
        }

        fields
    }
}

#[derive(Clone, Debug)]
pub struct RenderControls {
    pub particle_size: f32,
    pub emission_gain: f32,
    pub halo_gain: f32,
}

impl Default for RenderControls {
    fn default() -> Self {
        Self {
            particle_size: 0.035,
            emission_gain: 1.0,
            halo_gain: 1.0,
        }
    }
}

impl RenderControls {
    pub fn uniform(&self) -> [f32; 4] {
        [self.particle_size, self.emission_gain, self.halo_gain, 0.0]
    }
}

#[derive(Clone, Debug)]
pub struct WaveControls {
    pub name: &'static str,
    pub enabled: bool,
    pub angle: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub speed: f32,
    pub phase: f32,
}

impl WaveControls {
    pub const ANGLE_RANGE: std::ops::RangeInclusive<f32> = -PI..=PI;

    fn compile(&self) -> FieldGpu {
        WaveField {
            direction: [self.angle.cos(), self.angle.sin()],
            amplitude: self.amplitude,
            frequency: self.frequency,
            speed: self.speed,
            phase: self.phase,
        }
        .compile()
    }
}

#[derive(Clone, Debug)]
pub struct RippleControls {
    pub enabled: bool,
    pub center: [f32; 2],
    pub amplitude: f32,
    pub frequency: f32,
    pub speed: f32,
    pub phase: f32,
    pub falloff: f32,
}

impl Default for RippleControls {
    fn default() -> Self {
        Self {
            enabled: true,
            center: [0.0, 0.0],
            amplitude: 0.16,
            frequency: 4.2,
            speed: 1.7,
            phase: 0.4,
            falloff: 0.14,
        }
    }
}

impl RippleControls {
    fn compile(&self) -> FieldGpu {
        RippleField {
            center: self.center,
            amplitude: self.amplitude,
            frequency: self.frequency,
            speed: self.speed,
            phase: self.phase,
            falloff: self.falloff,
        }
        .compile()
    }
}
