//! docs/user-guide/app/window-manager.md

use bones_kernel::logging::Logger;

fn compose(logger: Logger) -> bones_kernel::Kernel {
    // guide: compose
    use bones_kernel::window_manager::{native_backend, WindowManager};

    let kernel =
        bones_kernel::Kernel::new().module(WindowManager::new(logger.clone(), native_backend()));
    // guide: end
    kernel
}
