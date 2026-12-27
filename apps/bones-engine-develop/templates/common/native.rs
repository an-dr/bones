//! Product-owned native application composition.

use bones_engine::deployment::{InstallConfig, Installation, ReleaseSource};
use bones_engine::Kernel;

pub fn run(config: InstallConfig) -> Result<(), String> {
    let saves = Installation::new(InstallConfig::new(
        config.identity,
        ReleaseSource::Url(String::new()),
        env!("CARGO_PKG_VERSION"),
    ))
    .shared_path("states")
    .ok_or("could not resolve persistent application data")?;
    Kernel::new()
        .window("{{name}}", 800, 600)
        .ui()
        .saves_dir(saves)
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .offscreen_from_env("BONES_OFFSCREEN")
        .deployment(config)
        .run()
        .map_err(|error| error.to_string())
}
