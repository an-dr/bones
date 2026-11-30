//! Product-owned application composition. Edit this to add native modules.

use bones_kernel::install::{InstallConfig, InstallModule, ReleaseSource};
use bones_kernel::Kernel;

pub fn run(config: InstallConfig) -> Result<(), String> {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let bundle = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .parent()
        .ok_or("application executable has no parent directory")?
        .to_path_buf();
    let bundled_extensions = bundle.join("extensions");
    let (extensions, saves) = if bundled_extensions.is_dir() {
        let data = InstallModule::new(InstallConfig::new(
            config.identity,
            ReleaseSource::Url(String::new()),
            env!("CARGO_PKG_VERSION"),
        ))
        .shared_path("states")
        .ok_or("could not resolve persistent application data")?;
        (bundled_extensions, data)
    } else {
        (project.join(".bones/extensions"), project.join(".bones/states"))
    };
    Kernel::new()
        .window("{{name}}", 800, 600)
        .renderer()
        .ui()
        {{web_module}}
        .extensions_dir(extensions)
        .saves_dir(saves)
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .offscreen_from_env("BONES_OFFSCREEN")
        .install(config)
        .run()
        .map_err(|error| error.to_string())
}
