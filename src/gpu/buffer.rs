use crate::camera::orbit::CameraFrame;

pub struct FrameUniformBuffer {
    buffer: wgpu::Buffer,
}

impl FrameUniformBuffer {
    pub fn new(device: &wgpu::Device) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame uniforms"),
            size: std::mem::size_of::<FrameUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self { buffer }
    }

    pub fn update(&self, queue: &wgpu::Queue, uniforms: &FrameUniforms) {
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(uniforms));
    }

    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }
}

/// Per-frame data shared by render and future compute passes.
///
/// The layout intentionally uses `mat4x4` plus `vec4`-sized arrays so Rust and
/// WGSL agree on alignment without `vec3` padding surprises.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FrameUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub camera_right: [f32; 4],
    pub camera_up: [f32; 4],
    pub time_dt: [f32; 4],
    pub mouse: [f32; 4],
    pub viewport: [f32; 4],
    pub render_params: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct FrameUniformParams {
    pub camera: CameraFrame,
    pub time_seconds: f32,
    pub dt_seconds: f32,
    pub particle_count: u32,
    pub field_count: u32,
    pub mouse: [f32; 4],
    pub viewport: [f32; 4],
    pub render_params: [f32; 4],
}

impl FrameUniforms {
    pub fn new(params: FrameUniformParams) -> Self {
        Self {
            view_proj: params.camera.view_proj,
            camera_pos: params.camera.position,
            camera_right: params.camera.right,
            camera_up: params.camera.up,
            time_dt: [
                params.time_seconds,
                params.dt_seconds,
                params.particle_count as f32,
                params.field_count as f32,
            ],
            mouse: params.mouse,
            viewport: params.viewport,
            render_params: params.render_params,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FrameUniforms;

    #[test]
    fn frame_uniforms_have_expected_layout_size() {
        assert_eq!(std::mem::size_of::<FrameUniforms>(), 176);
        assert_eq!(std::mem::align_of::<FrameUniforms>(), 4);
    }
}
