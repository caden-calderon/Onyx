use crate::particles::particle::ParticleGpu;
use crate::particles::spawn::spawn_grid;
use crate::scene::controls::SceneControls;

const GRID_WIDTH: u32 = 128;
const GRID_DEPTH: u32 = 128;
const GRID_SPACING: f32 = 0.11;

pub struct Scene {
    particles: Vec<ParticleGpu>,
    controls: SceneControls,
}

impl Scene {
    pub fn default_particle_grid() -> Self {
        Self {
            particles: spawn_grid(GRID_WIDTH, GRID_DEPTH, GRID_SPACING),
            controls: SceneControls::default(),
        }
    }

    pub fn particles(&self) -> &[ParticleGpu] {
        &self.particles
    }

    pub fn controls(&self) -> &SceneControls {
        &self.controls
    }

    pub fn controls_mut(&mut self) -> &mut SceneControls {
        &mut self.controls
    }

    pub fn reset_controls(&mut self) {
        self.controls = SceneControls::default();
    }

    pub fn compile_fields(&self) -> Vec<crate::fields::field_gpu::FieldGpu> {
        self.controls.compile_fields()
    }

    pub fn particle_count(&self) -> u32 {
        self.particles.len() as u32
    }

    pub fn field_count(&self) -> u32 {
        self.controls.compile_fields().len() as u32
    }
}
