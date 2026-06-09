use std::error::Error;
use std::sync::Arc;
use std::time::Instant;

use tracing::{error, info};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::camera::orbit::OrbitCamera;
use crate::compute::sim_pass::SimPass;
use crate::gpu::buffer::{FrameUniformBuffer, FrameUniformParams, FrameUniforms};
use crate::gpu::context::GpuContext;
use crate::input::input_state::InputState;
use crate::particles::buffers::ParticleBuffers;
use crate::renderer::particle_pass::ParticlePass;
use crate::scene::world::Scene;
use crate::ui::overlay::{EguiOverlay, UiFrameStats};

pub fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = MathFieldApp::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}

#[derive(Default)]
struct MathFieldApp {
    state: Option<AppState>,
}

impl ApplicationHandler for MathFieldApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Math Field Engine")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_visible(true);

        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(err) => {
                error!("failed to create window: {err}");
                event_loop.exit();
                return;
            }
        };

        match pollster::block_on(AppState::new(window)) {
            Ok(state) => {
                info!("application initialized");
                self.state = Some(state);
            }
            Err(err) => {
                error!("failed to initialize application: {err}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        if window_id != state.window.id() {
            return;
        }

        let ui_consumed = state.ui.on_window_event(&state.window, &event);

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                state.gpu.resize(size);
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                state.render();
                if state.exit_after_first_frame {
                    event_loop.exit();
                } else {
                    state.window.request_redraw();
                }
            }
            event => {
                if !ui_consumed && state.input.handle_window_event(&event, &mut state.camera) {
                    event_loop.exit();
                }
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(state) = self.state.as_ref() {
            state.window.request_redraw();
        }
    }
}

struct AppState {
    window: Arc<Window>,
    gpu: GpuContext,
    scene: Scene,
    camera: OrbitCamera,
    input: InputState,
    frame_uniform_buffer: FrameUniformBuffer,
    particle_buffers: ParticleBuffers,
    sim_pass: SimPass,
    particle_pass: ParticlePass,
    ui: EguiOverlay,
    last_frame_at: Instant,
    simulation_time: f32,
    exit_after_first_frame: bool,
}

impl AppState {
    async fn new(window: Arc<Window>) -> Result<Self, Box<dyn Error>> {
        let gpu = GpuContext::new(window.clone()).await?;
        let scene = Scene::default_particle_grid();
        let camera = OrbitCamera::default();
        let input = InputState::default();
        let frame_uniform_buffer = FrameUniformBuffer::new(&gpu.device);
        let particle_buffers = ParticleBuffers::new(&gpu.device, scene.particles());
        let sim_pass = SimPass::new(
            &gpu.device,
            frame_uniform_buffer.buffer(),
            &particle_buffers,
            &scene.compile_fields(),
        );
        let particle_pass = ParticlePass::new(
            &gpu.device,
            gpu.surface_format(),
            frame_uniform_buffer.buffer(),
            &particle_buffers,
        );
        let ui = EguiOverlay::new(&window, &gpu.device, gpu.surface_format());
        let exit_after_first_frame = std::env::var_os("MFE_EXIT_AFTER_FIRST_FRAME").is_some();

        info!(
            particle_count = scene.particle_count(),
            field_count = scene.field_count(),
            "scene initialized"
        );
        if exit_after_first_frame {
            info!("MFE_EXIT_AFTER_FIRST_FRAME is set; exiting after one rendered frame");
        }

        Ok(Self {
            window,
            gpu,
            scene,
            camera,
            input,
            frame_uniform_buffer,
            particle_buffers,
            sim_pass,
            particle_pass,
            ui,
            last_frame_at: Instant::now(),
            simulation_time: 0.0,
            exit_after_first_frame,
        })
    }

    fn render(&mut self) {
        if self.gpu.is_minimized() {
            return;
        }

        let now = Instant::now();
        let dt = (now - self.last_frame_at).as_secs_f32().min(0.1);
        self.last_frame_at = now;

        let ui_stats = UiFrameStats {
            frame_time_ms: dt * 1000.0,
            fps: if dt > 0.0 { 1.0 / dt } else { 0.0 },
            particle_count: self.scene.particle_count(),
            field_count: self.scene.field_count(),
            simulation_time: self.simulation_time,
        };
        let (ui_frame, ui_actions) = self.ui.begin_frame(&self.window, &mut self.scene, ui_stats);

        if ui_actions.reset_camera {
            self.camera.reset();
        }
        if ui_actions.reset_time {
            self.simulation_time = 0.0;
        }

        if !self.scene.controls().paused {
            self.simulation_time += dt * self.scene.controls().time_scale;
        }

        let fields = self.scene.compile_fields();
        let camera_frame = self.camera.frame(self.gpu.aspect_ratio());
        let uniforms = FrameUniforms::new(FrameUniformParams {
            camera: camera_frame,
            time_seconds: self.simulation_time,
            dt_seconds: dt,
            particle_count: self.scene.particle_count(),
            field_count: fields.len() as u32,
            mouse: self.input.mouse_uniform(),
            viewport: self.gpu.viewport_uniform(),
            render_params: self.scene.controls().render.uniform(),
        });

        self.frame_uniform_buffer.update(&self.gpu.queue, &uniforms);
        self.sim_pass.update_fields(&self.gpu.queue, &fields);

        let Some(surface_texture) = self.gpu.acquire_surface_texture() else {
            return;
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("main frame encoder"),
            });

        self.sim_pass
            .dispatch(&mut encoder, self.particle_buffers.current_index());
        self.particle_buffers.swap();
        self.particle_pass
            .render(&mut encoder, &view, self.particle_buffers.current_index());
        self.ui.paint(
            &self.gpu.device,
            &self.gpu.queue,
            &mut encoder,
            &view,
            ui_frame,
        );

        self.gpu.queue.submit([encoder.finish()]);
        surface_texture.present();
    }
}
