use wgpu::util::DeviceExt;

use crate::particles::particle::ParticleGpu;

pub struct ParticleBuffers {
    buffers: [wgpu::Buffer; 2],
    current: usize,
    particle_count: u32,
}

impl ParticleBuffers {
    pub fn new(device: &wgpu::Device, particles: &[ParticleGpu]) -> Self {
        let usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC;

        let buffer_a = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particle storage A"),
            contents: bytemuck::cast_slice(particles),
            usage,
        });
        let buffer_b = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particle storage B"),
            contents: bytemuck::cast_slice(particles),
            usage,
        });

        Self {
            buffers: [buffer_a, buffer_b],
            current: 0,
            particle_count: particles.len() as u32,
        }
    }

    pub fn current_index(&self) -> usize {
        self.current
    }

    pub fn next_index(&self) -> usize {
        1 - self.current
    }

    pub fn buffer(&self, index: usize) -> &wgpu::Buffer {
        &self.buffers[index]
    }

    pub fn particle_count(&self) -> u32 {
        self.particle_count
    }

    pub fn swap(&mut self) {
        self.current = self.next_index();
    }
}
