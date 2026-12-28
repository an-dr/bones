//! Snippets of Docs: Installing and updating

use bones_engine::Kernel;

fn main() -> bones_engine::Result<()> {
    // guide: compose
    use bones_engine::deployment::{AppIdentity, InstallConfig, ReleaseSource};

    const IDENTITY: AppIdentity = AppIdentity {
        install_dir_name: ".myapp",           // under the user's home
        install_env_var: "MYAPP_INSTALL_DIR", // overrides that location
        launcher_stem: "myapp",               // what users run
        app_stem: "myapp-app",                // inside each version folder
    };

    let source = ReleaseSource::GitHub {
        owner: "me".into(),
        repo: "myapp".into(),
        app: "myapp".into(),
    };
    Kernel::new()
        .deployment(InstallConfig::new(
            IDENTITY,
            source,
            env!("CARGO_PKG_VERSION"),
        ))
        .run()?;
    // guide: end
    Ok(())
}
