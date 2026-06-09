# Math Field Engine Plan

## Session Goal

Build the first compile-ready native Rust + wgpu + winit skeleton for the Math Field Engine.

## Architecture Decisions

- Use a custom native Rust app rather than a game engine.
- Use `winit`'s `ApplicationHandler` event loop.
- Keep `wgpu` setup isolated in `src/gpu/context.rs`.
- Store particles and fields in fixed-layout `#[repr(C)]` POD structs built from `vec4`-like arrays.
- Render early particles as instanced billboard quads, not WebGPU point primitives.
- Keep advanced simulation, postprocessing, and node systems out of this milestone.
- Use `egui` only as a thin native control overlay; engine state remains owned by scene/control structs rather than UI widgets.
- Disable egui-winit OS clipboard integration for now; the overlay has no text editing, and the Wayland clipboard worker caused an exit-path crash during smoke testing.

## Milestone Order

1. Rust project setup and module skeleton.
2. Resize-safe black window.
3. Frame/camera uniforms and GPU-safe particle/field structs.
4. Static grid particle generation.
5. Additive billboard particle render pass.
6. Compute-driven wave/ripple displacement.
7. Clean native control overlay for live tuning.

## Deferred Work

- Transient mouse ripples.
- Vortex and gravity-well descriptors.
- Trails and bloom.
- Field presets.
- Pointer-driven field placement.

## Implemented Follow-On

- Orbit camera input.
- Compute ping-pong particle buffers.
- Sine wave field shader.
- Runtime wave descriptor upload through `FieldGpu` storage.
- Radial ripple descriptor support.
- Live pause/time-scale/render/wave/ripple controls through egui.
