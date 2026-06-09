mod app;
mod camera;
mod compute;
mod config;
mod fields;
mod gpu;
mod input;
mod particles;
mod renderer;
mod scene;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();
    app::run()
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,wgpu=warn,naga=warn".into());

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}
