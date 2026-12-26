//! docs/user-guide/app/tray.md

use bones_engine::logging::Logger;
use bones_engine::Kernel;

fn main(logger: Logger) -> bones_engine::Result<()> {
    // guide: compose
    use bones_engine::tray::Tray;

    Kernel::new()
        .window("App", 900, 600)
        .module(
            Tray::new(logger.clone(), include_bytes!("icon.png").to_vec(), "App")
                .close_to_tray(true),
        )
        .run()?;
    // guide: end
    Ok(())
}
