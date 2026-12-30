//! Product-owned application composition, with the extensions it loads.

use bones_engine::deployment::{InstallConfig, Installation, ReleaseSource};
{{imports}}
pub fn run(config: InstallConfig) -> Result<(), String> {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let bundle = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .parent()
        .ok_or("application executable has no parent directory")?
        .to_path_buf();
    let bundled_extensions = bundle.join("extensions");
    let (extensions, saves) = if bundled_extensions.is_dir() {
        let data = Installation::new(InstallConfig::new(
            config.identity,
            ReleaseSource::Url(String::new()),
            env!("CARGO_PKG_VERSION"),
        ))
        .shared_path("states")
        .ok_or("could not resolve persistent application data")?;
        (bundled_extensions, data)
    } else {
        (
            project.join(".bones/extensions"),
            project.join(".bones/states"),
        )
    };
    Kernel::new()
        .window("{{name}}", 800, 600)
        .ui()
{{calls}}        .extensions_dir(extensions)
        // What the extension may do; checks/tests/extension.rs repeats it.
        // The log names a grant that is missing.
        .extension_permissions(
            "{{stem}}",
            Permissions::none(){{grants}},
        )
        // Lets bones-develop app load, unload, and reload them.
        .extension_controller("devtools")
        .saves_dir(saves)
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .offscreen_from_env("BONES_OFFSCREEN")
        .deployment(config)
        .run()
        .map_err(|error| error.to_string())
}
