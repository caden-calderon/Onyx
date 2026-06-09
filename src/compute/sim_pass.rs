use wgpu::util::DeviceExt;

use crate::fields::field_gpu::FieldGpu;
use crate::particles::buffers::ParticleBuffers;

// Declared here and mirrored in `assets/shaders/sim.wgsl`.
pub const DEFAULT_WORKGROUP_SIZE: u32 = 64;
pub const DEFAULT_MAX_FIELDS: usize = 16;

pub struct SimPass {
    pipeline: wgpu::ComputePipeline,
    bind_groups: [wgpu::BindGroup; 2],
    workgroup_count: u32,
    field_buffer: wgpu::Buffer,
    max_fields: usize,
}

impl SimPass {
    pub fn new(
        device: &wgpu::Device,
        frame_buffer: &wgpu::Buffer,
        particle_buffers: &ParticleBuffers,
        fields: &[FieldGpu],
    ) -> Self {
        let max_fields = DEFAULT_MAX_FIELDS.max(fields.len()).max(1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("simulation shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/shaders/sim.wgsl").into()),
        });

        let mut initial_fields = vec![FieldGpu::disabled(); max_fields];
        initial_fields[..fields.len()].copy_from_slice(fields);

        let field_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("field descriptor storage"),
            contents: bytemuck::cast_slice(&initial_fields),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("simulation bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let make_bind_group = |read_index: usize, write_index: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("simulation bind group"),
                layout: &bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: particle_buffers.buffer(read_index).as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: particle_buffers.buffer(write_index).as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: frame_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: field_buffer.as_entire_binding(),
                    },
                ],
            })
        };

        let bind_groups = [make_bind_group(0, 1), make_bind_group(1, 0)];

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("simulation pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("simulation pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("cs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });

        let workgroup_count = particle_buffers
            .particle_count()
            .div_ceil(DEFAULT_WORKGROUP_SIZE);

        Self {
            pipeline,
            bind_groups,
            workgroup_count,
            field_buffer,
            max_fields,
        }
    }

    pub fn update_fields(&self, queue: &wgpu::Queue, fields: &[FieldGpu]) {
        assert!(
            fields.len() <= self.max_fields,
            "too many fields for simulation buffer: {} > {}",
            fields.len(),
            self.max_fields
        );

        if !fields.is_empty() {
            queue.write_buffer(&self.field_buffer, 0, bytemuck::cast_slice(fields));
        }
    }

    pub fn dispatch(&self, encoder: &mut wgpu::CommandEncoder, particle_buffer_index: usize) {
        let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("simulation pass"),
            timestamp_writes: None,
        });

        compute_pass.set_pipeline(&self.pipeline);
        compute_pass.set_bind_group(0, &self.bind_groups[particle_buffer_index], &[]);
        compute_pass.dispatch_workgroups(self.workgroup_count, 1, 1);
    }
}
