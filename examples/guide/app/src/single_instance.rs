//! docs/user-guide/app/single-instance.md

use bones_kernel::Kernel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // guide: claim
    use bones_kernel::instance::{claim, Claim, Handoff};
    use std::time::Duration;

    let handoff = Handoff {
        args: std::env::args().skip(1).collect(),
        cwd: std::env::current_dir()?,
    };
    match claim("myapp", handoff, Duration::from_secs(2))? {
        Claim::HandedOff => return Ok(()),
        Claim::Primary(primary) => Kernel::new()
            .window("myapp", 800, 600)
            .single_instance(primary)
            .run()?,
    }
    // guide: end
    Ok(())
}
