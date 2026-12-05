//! docs/user-guide/concepts.md

// guide: main
use bones_kernel::Kernel;

fn main() -> bones_kernel::Result<()> {
    Kernel::new()
        .window("My app", 800, 600) // a window, with the renderer that draws into it
        .ui() // the widget layer
        .run() // the frame loop, until the window closes
}
// guide: end
