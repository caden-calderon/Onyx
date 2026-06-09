# Math Field Engine

A native Rust/wgpu creative graphics engine where points, particles, splats, and eventually volumes move through programmable mathematical fields.

## Current Status

- [x] Rust/wgpu skeleton
- [x] resize-safe black window
- [x] GPU-safe particle, frame, and field structs
- [x] static glowing particle grid
- [x] orbit camera controls
- [x] compute wave field
- [x] live wave/ripple field descriptors
- [x] clean egui control overlay
- [x] collapsible control overlay
- [x] pause, time scale, reset controls
- [x] live particle, wave, and ripple tuning
- [ ] pointer-driven field interaction
- [ ] trails/bloom

## Run

```sh
cargo run
```

## Controls

- Close the window to exit.
- Use the left control panel to pause, reset time, tune particle rendering, and adjust wave/ripple fields.
- Click Hide to collapse the panel, then Controls to bring it back.
- Left mouse drag: orbit.
- Right or middle mouse drag: pan.
- Scroll: zoom.
- R: reset camera.
- Esc: exit.

## Vision

Invisible mathematical fields drive visible particles, splats, surfaces, and eventually volumes.

The first visual target is a black void containing a luminous point-cloud surface. The current milestone keeps the simulation intentionally simple: CPU-authored field descriptors are uploaded to the GPU, a compute pass displaces a regular particle grid, and a lightweight overlay exposes the core controls needed to tune the look.

## Non-Goals

This is not a fluid solver yet. The current skeleton intentionally avoids SPH, PBF, FLIP/PIC/APIC, MPM, FFT oceans, bloom, node graphs, and advanced simulation.
