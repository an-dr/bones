//! `custom-engine`: an application with a native module of its own, whose
//! messages a WASM extension speaks. Run it with
//! `cargo xtask example custom-engine`, which builds the extensions too.

mod host_facts;

use bones_engine::wasm::Permissions;
use host_facts::HostFacts;
use host_facts_messages::ENDPOINT;

fn main() {
    if let Err(error) = run() {
        eprintln!("fatal: {error}");
        std::process::exit(1);
    }
}

fn run() -> bones_engine::Result<()> {
    bones_engine::Kernel::new()
        // Relative to the executable, so dist/ runs from any folder.
        .extensions_dir("extensions")
        .extension_permissions("host_probe", Permissions::none().ui().send([ENDPOINT]))
        .extension_permissions(
            "hello_demo",
            Permissions::none()
                .subscribe(["window/close-requested"])
                .publish(["hello/*"]),
        )
        .window("bones with a custom module", 900, 600)
        .ui()
        // The application's own module joins like any that bones ships.
        // Extensions start after every module, so `host_probe` finds it.
        .module(HostFacts::default())
        .run()
}
