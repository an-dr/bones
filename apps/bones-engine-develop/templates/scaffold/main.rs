//! Application entry point. Edit `app.rs` to choose modules and behavior.

mod app;

use bones_engine::deployment::{AppIdentity, InstallConfig, Installation, ReleaseSource};

fn identity() -> AppIdentity {
    AppIdentity {
        install_dir_name: ".{{name}}",
        install_env_var: "{{install_env}}",
        launcher_stem: "{{name}}",
        app_stem: "{{name}}-app",
    }
}

fn install_config() -> InstallConfig {
    // Choose a release source before offering update checks. Local installation
    // and rollback already work without one.
    InstallConfig::new(
        identity(),
        ReleaseSource::Url(String::new()),
        env!("CARGO_PKG_VERSION"),
    )
}

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("--install") => Installation::new(install_config())
            .install()
            .map(|_| ()),
        Some("--rollback") => Installation::new(install_config())
            .rollback()
            .map(|_| ()),
        Some("--version") => {
            println!("{{name}} {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help") => {
            println!("{{name}} [--install | --rollback | --version]");
            Ok(())
        }
        _ => app::run(install_config()),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
