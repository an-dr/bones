//! docs/user-guide/concepts.md

// guide: main
use bones_engine::Kernel;

fn main() -> bones_engine::Result<()> {
    Kernel::new()
        .window("My app", 800, 600) // a window, with the renderer that draws into it
        .ui() // the widget layer
        .run() // the frame loop, until the window closes
}
// guide: end
