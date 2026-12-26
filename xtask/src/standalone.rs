//! Crates with a workspace of their own. The workspace-wide cargo commands
//! skip them, so each gate also runs from inside their directories.

use std::path::Path;

use crate::process::{cargo, run_step};
use crate::Result;

const STANDALONE_CRATES: [&str; 1] = [
    // An example, but a wire contract too: it is the only place a custom
    // message vocabulary is defined, and it compiles without SDL, so checking
    // it costs seconds.
    "examples/embedding/custom-engine/messages",
];

pub fn run_in_standalone_crates(root: &Path, description: &str, args: &[&str]) -> Result {
    for dir in STANDALONE_CRATES {
        run_step(
            &format!("{description} ({dir})"),
            &mut cargo(&root.join(dir), args),
        )?;
    }
    Ok(())
}
