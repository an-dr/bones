//! Snippets of Docs: WASM extensions

use bones_engine::Kernel;

fn host() -> bones_engine::Result<()> {
    // guide: host
    use bones_engine::wasm::Permissions;

    Kernel::new()
        .window("App", 800, 600)
        .extensions_dir("extensions")
        .startup_extension("pong")
        .extension_permissions("pong", Permissions::all()) // written by you
        .run()?;
    // guide: end
    Ok(())
}

fn permissions() -> Kernel {
    // guide: permissions
    use bones_engine::wasm::Permissions;

    let kernel = Kernel::new()
        .extensions_dir("extensions")
        .extension_permissions("notes", Permissions::none().ui().saved_state())
        .extension_permissions(
            "pong",
            Permissions::none()
                .graphics()
                .subscribe(["input/key-down"])
                .exit(),
        )
        // Every other extension in the folder, such as a plugin you do not know.
        .default_extension_permissions(Permissions::none().ui());
    // guide: end
    kernel
}
