//! docs/user-guide/app/window-manager.md

use bones_engine::logging::Logger;

fn compose(logger: Logger) -> bones_engine::Kernel {
    // guide: compose
    use bones_engine::window_manager::{native_backend, WindowManager};

    let kernel =
        bones_engine::Kernel::new().module(WindowManager::new(logger.clone(), native_backend()));
    // guide: end
    kernel
}
