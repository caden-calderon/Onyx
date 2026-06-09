# Math Field Engine Context

The project starts from an empty workspace and the handoff in `/home/caden/Downloads/math-field-engine-codex-handoff.md`.

The first implementation should remain runnable at each milestone. The current target is a native Linux desktop app using Rust, `wgpu`, `winit`, WGSL, `glam`, `bytemuck`, and `tracing`.

Current state after the UI/control pass:

- Native window clears to black and renders a particle surface.
- Particles are stored in ping-pong GPU storage buffers.
- A compute shader samples CPU-authored `FieldGpu` wave/ripple descriptors and directly displaces the grid height on the GPU.
- Rendering reads the current particle buffer as instanced additive billboard splats.
- The orbit camera supports mouse orbit, pan, zoom, reset, and Esc exit.
- A native egui side panel exposes pause, time scale, particle render controls, wave controls, ripple controls, and reset actions.
- UI input is routed before camera input so dragging sliders does not move the camera.
- `egui-winit` is built without clipboard support while this overlay only uses buttons/sliders; this avoids the Wayland clipboard worker crash observed on one-frame exit smoke tests.
- The main UI is intentionally the original simple egui panel with a small collapse/reopen control; the liquid-glass and web UI experiments were discarded.

Important constraints from the brief:

- Do not implement full fluids or advanced simulation yet.
- Keep CPU/GPU responsibilities clean.
- Avoid CPU/GPU readback in the frame loop.
- Use fixed GPU layouts and document layout assumptions.
- Keep the app runnable after each milestone.
