use egui::{Color32, RichText, Slider, Stroke};
use egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor};
use egui_winit::State;
use winit::event::WindowEvent;
use winit::window::Window;

use crate::scene::controls::{RippleControls, SceneControls, WaveControls};
use crate::scene::world::Scene;

pub struct EguiOverlay {
    context: egui::Context,
    state: State,
    renderer: Renderer,
    controls_open: bool,
}

pub struct UiFrame {
    full_output: egui::FullOutput,
    paint_jobs: Vec<egui::ClippedPrimitive>,
    screen_descriptor: ScreenDescriptor,
}

#[derive(Clone, Copy, Debug)]
pub struct UiFrameStats {
    pub frame_time_ms: f32,
    pub fps: f32,
    pub particle_count: u32,
    pub field_count: u32,
    pub simulation_time: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UiActions {
    pub reset_camera: bool,
    pub reset_time: bool,
}

impl EguiOverlay {
    pub fn new(
        window: &Window,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
    ) -> Self {
        let context = egui::Context::default();
        apply_style(&context);

        let state = State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(device.limits().max_texture_dimension_2d as usize),
        );
        let renderer = Renderer::new(device, surface_format, RendererOptions::default());

        Self {
            context,
            state,
            renderer,
            controls_open: true,
        }
    }

    pub fn on_window_event(&mut self, window: &Window, event: &WindowEvent) -> bool {
        self.state.on_window_event(window, event).consumed
    }

    pub fn begin_frame(
        &mut self,
        window: &Window,
        scene: &mut Scene,
        stats: UiFrameStats,
    ) -> (UiFrame, UiActions) {
        let raw_input = self.state.take_egui_input(window);
        let mut actions = UiActions::default();

        let controls_open = &mut self.controls_open;
        let full_output = self.context.run_ui(raw_input, |ui| {
            draw_controls(ui, scene, stats, &mut actions, controls_open);
        });
        self.state
            .handle_platform_output(window, full_output.platform_output.clone());

        let paint_jobs = self
            .context
            .tessellate(full_output.shapes.clone(), full_output.pixels_per_point);
        let size = window.inner_size();
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: full_output.pixels_per_point,
        };

        (
            UiFrame {
                full_output,
                paint_jobs,
                screen_descriptor,
            },
            actions,
        )
    }

    pub fn paint(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        frame: UiFrame,
    ) {
        for (id, image_delta) in &frame.full_output.textures_delta.set {
            self.renderer
                .update_texture(device, queue, *id, image_delta);
        }

        let callback_command_buffers = self.renderer.update_buffers(
            device,
            queue,
            encoder,
            &frame.paint_jobs,
            &frame.screen_descriptor,
        );
        debug_assert!(callback_command_buffers.is_empty());

        {
            let color_attachment = wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            };

            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui overlay pass"),
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let mut render_pass = render_pass.forget_lifetime();
            self.renderer.render(
                &mut render_pass,
                &frame.paint_jobs,
                &frame.screen_descriptor,
            );
        }

        for id in &frame.full_output.textures_delta.free {
            self.renderer.free_texture(id);
        }
    }
}

fn draw_controls(
    root_ui: &mut egui::Ui,
    scene: &mut Scene,
    stats: UiFrameStats,
    actions: &mut UiActions,
    controls_open: &mut bool,
) {
    if !*controls_open {
        draw_collapsed_controls(root_ui, stats, controls_open);
        return;
    }

    egui::Panel::left("math_field_controls")
        .resizable(false)
        .default_size(318.0)
        .frame(
            egui::Frame::side_top_panel(root_ui.style())
                .fill(Color32::from_rgba_premultiplied(5, 9, 13, 224))
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_premultiplied(92, 180, 210, 90),
                ))
                .inner_margin(egui::Margin::symmetric(14, 14)),
        )
        .show_inside(root_ui, |ui| {
            ui.set_width(292.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Math Field Engine").size(17.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Hide").clicked() {
                        *controls_open = false;
                    }
                });
            });
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "{} particles  |  {} fields  |  {:.1} fps",
                    format_count(stats.particle_count),
                    stats.field_count,
                    stats.fps
                ))
                .color(Color32::from_rgb(142, 190, 205)),
            );
            ui.add_space(10.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    {
                        let controls = scene.controls_mut();
                        playback_section(ui, controls, stats, actions);
                        ui.separator();
                        render_section(ui, controls);
                        ui.separator();
                        waves_section(ui, controls);
                        ui.separator();
                        ripple_section(ui, &mut controls.ripple);
                    }
                    ui.separator();
                    actions_section(ui, scene, actions);
                });
        });
}

fn draw_collapsed_controls(root_ui: &mut egui::Ui, stats: UiFrameStats, controls_open: &mut bool) {
    egui::Area::new(egui::Id::new("math_field_controls_collapsed"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(12.0, 12.0))
        .show(root_ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_premultiplied(5, 9, 13, 214))
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_premultiplied(92, 180, 210, 105),
                ))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Controls").clicked() {
                            *controls_open = true;
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} pts  |  {:.1} fps",
                                format_count(stats.particle_count),
                                stats.fps
                            ))
                            .color(Color32::from_rgb(142, 190, 205)),
                        );
                    });
                });
        });
}

fn playback_section(
    ui: &mut egui::Ui,
    controls: &mut SceneControls,
    stats: UiFrameStats,
    actions: &mut UiActions,
) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut controls.paused, "Pause");
        if ui.button("Reset time").clicked() {
            actions.reset_time = true;
        }
    });
    ui.add(Slider::new(&mut controls.time_scale, 0.0..=3.0).text("time scale"));
    ui.label(
        RichText::new(format!(
            "{:.2} ms/frame  |  t={:.2}",
            stats.frame_time_ms, stats.simulation_time
        ))
        .color(Color32::from_rgb(128, 156, 170)),
    );
}

fn render_section(ui: &mut egui::Ui, controls: &mut SceneControls) {
    ui.collapsing("Particles", |ui| {
        ui.add(Slider::new(&mut controls.render.particle_size, 0.012..=0.085).text("size"));
        ui.add(Slider::new(&mut controls.render.emission_gain, 0.1..=3.0).text("emission"));
        ui.add(Slider::new(&mut controls.render.halo_gain, 0.0..=2.5).text("halo"));
    });
}

fn waves_section(ui: &mut egui::Ui, controls: &mut SceneControls) {
    ui.collapsing("Wave fields", |ui| {
        for wave in &mut controls.waves {
            wave_controls(ui, wave);
            ui.add_space(6.0);
        }
    });
}

fn wave_controls(ui: &mut egui::Ui, wave: &mut WaveControls) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut wave.enabled, wave.name);
    });
    ui.add_enabled_ui(wave.enabled, |ui| {
        ui.add(Slider::new(&mut wave.amplitude, 0.0..=0.9).text("amplitude"));
        ui.add(Slider::new(&mut wave.frequency, 0.2..=6.0).text("frequency"));
        ui.add(Slider::new(&mut wave.speed, -4.0..=4.0).text("speed"));
        ui.add(Slider::new(&mut wave.angle, WaveControls::ANGLE_RANGE).text("angle"));
        ui.add(
            Slider::new(
                &mut wave.phase,
                -std::f32::consts::PI..=std::f32::consts::PI,
            )
            .text("phase"),
        );
    });
}

fn ripple_section(ui: &mut egui::Ui, ripple: &mut RippleControls) {
    ui.collapsing("Ripple field", |ui| {
        ui.checkbox(&mut ripple.enabled, "Enabled");
        ui.add_enabled_ui(ripple.enabled, |ui| {
            ui.add(Slider::new(&mut ripple.center[0], -8.0..=8.0).text("center x"));
            ui.add(Slider::new(&mut ripple.center[1], -8.0..=8.0).text("center z"));
            ui.add(Slider::new(&mut ripple.amplitude, 0.0..=0.6).text("amplitude"));
            ui.add(Slider::new(&mut ripple.frequency, 0.5..=10.0).text("frequency"));
            ui.add(Slider::new(&mut ripple.speed, -5.0..=5.0).text("speed"));
            ui.add(Slider::new(&mut ripple.falloff, 0.01..=0.7).text("falloff"));
        });
    });
}

fn actions_section(ui: &mut egui::Ui, scene: &mut Scene, actions: &mut UiActions) {
    ui.horizontal(|ui| {
        if ui.button("Reset look").clicked() {
            scene.reset_controls();
            actions.reset_time = true;
        }
        if ui.button("Reset camera").clicked() {
            actions.reset_camera = true;
        }
    });
}

fn apply_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgba_premultiplied(5, 9, 13, 224);
    visuals.window_fill = Color32::from_rgba_premultiplied(7, 12, 17, 238);
    visuals.extreme_bg_color = Color32::from_rgb(2, 5, 7);
    visuals.hyperlink_color = Color32::from_rgb(118, 218, 235);
    visuals.selection.bg_fill = Color32::from_rgb(36, 122, 150);
    visuals.widgets.active.bg_fill = Color32::from_rgb(22, 92, 112);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(18, 58, 72);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(12, 25, 32);
    visuals.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_premultiplied(88, 180, 210, 75));
    ctx.set_visuals(visuals);

    let mut style = (*ctx.global_style()).clone();
    style.spacing.slider_width = 155.0;
    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    ctx.set_global_style(style);
}

fn format_count(count: u32) -> String {
    if count >= 1_000 {
        format!("{:.1}k", count as f32 / 1_000.0)
    } else {
        count.to_string()
    }
}
