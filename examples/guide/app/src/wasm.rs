//! docs/user-guide/extensions/wasm.md

use bones_engine::Kernel;

fn host() -> bones_engine::Result<()> {
    // guide: host
    Kernel::new()
        .window("App", 800, 600)
        .extensions_dir("extensions")
        .startup_extension("pong")
        .run()?;
    // guide: end
    Ok(())
}

fn permissions() -> Kernel {
    // guide: permissions
    use bones_engine::wasm::Permissions;

    let kernel = Kernel::new()
        .extensions_dir("extensions")
        .extension_permissions("plugin", Permissions::deny(["os/*", "deployment/*"]));
    // guide: end
    kernel
}
