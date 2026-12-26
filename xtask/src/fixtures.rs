//! `cargo xtask fixtures`: builds the `.wasm` extensions some tests load.

use std::path::Path;

use crate::prereq::{self, Check};
use crate::process::{cargo, repo_root, run_step};
use crate::Result;

/// Integration tests load these as prebuilt .wasm files by path, so they
/// must exist before cargo test runs -- a missing one fails the test rather
/// than skipping it. Each builds to its own
/// `target/wasm32-wasip2/release/<name>.wasm`.
const FIXTURES: [&str; 11] = [
    "examples/extensions/hello-demo",
    "examples/extensions/keyecho-demo",
    "examples/extensions/sprite-demo",
    "examples/extensions/runaway-demo",
    "examples/extensions/flood-demo",
    "examples/extensions/audio-demo",
    "examples/extensions/persistence-demo",
    // dashboard and metrics back the web-panel tests, which are gated behind
    // --features web on Windows. Built unconditionally: cheap, and it keeps
    // the output identical whether or not those tests run.
    "examples/extensions/dashboard-demo",
    "examples/extensions/metrics-demo",
    // The user guide's guest code blocks: built so that one which stops
    // compiling fails here, and the extension also backs the guide-app test.
    "examples/guide/extension",
    "examples/guide/guest",
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask fixtures".to_string());
    }
    prereq::require(&[
        Check::Rustup,
        Check::RustTarget(bones_engine::build::TARGET),
    ])?;
    build(&repo_root())
}

pub fn build(root: &Path) -> Result {
    for fixture in FIXTURES {
        // Only the .wasm: assembling an example's dist/ would also build the
        // engine, which the test suite does not need.
        run_step(
            &format!("Building fixture '{fixture}'"),
            &mut cargo(
                &root.join(fixture),
                &[
                    "build",
                    "--target",
                    bones_engine::build::TARGET,
                    "--release",
                ],
            ),
        )?;
    }
    Ok(())
}
