use winit::event::{MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::camera::orbit::OrbitCamera;

#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    mouse_position: [f32; 2],
    left_pressed: bool,
    middle_pressed: bool,
    right_pressed: bool,
}

impl InputState {
    pub fn handle_window_event(&mut self, event: &WindowEvent, camera: &mut OrbitCamera) -> bool {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let next_position = [position.x as f32, position.y as f32];
                let delta_x = next_position[0] - self.mouse_position[0];
                let delta_y = next_position[1] - self.mouse_position[1];
                self.mouse_position = next_position;

                if self.left_pressed {
                    camera.orbit_pixels(delta_x, delta_y);
                } else if self.middle_pressed || self.right_pressed {
                    camera.pan_pixels(delta_x, delta_y);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match button {
                MouseButton::Left => self.left_pressed = state.is_pressed(),
                MouseButton::Middle => self.middle_pressed = state.is_pressed(),
                MouseButton::Right => self.right_pressed = state.is_pressed(),
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                camera.zoom_scroll(scroll_units(*delta));
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyR) => camera.reset(),
                    PhysicalKey::Code(KeyCode::Escape) => return true,
                    _ => {}
                }
            }
            _ => {}
        }

        false
    }

    pub fn mouse_uniform(&self) -> [f32; 4] {
        [
            self.mouse_position[0],
            self.mouse_position[1],
            if self.any_mouse_button_pressed() {
                1.0
            } else {
                0.0
            },
            0.0,
        ]
    }

    fn any_mouse_button_pressed(&self) -> bool {
        self.left_pressed || self.middle_pressed || self.right_pressed
    }
}

fn scroll_units(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(position) => position.y as f32 / 48.0,
    }
}
