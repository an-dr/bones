//! `cargo xtask schemas`: regenerates the JSON Schemas in `schemas/` from
//! the Rust types that read each data format.
//!
//! Each schema is written by a test beside its types, which otherwise checks
//! the committed file against the types on every run. The user guide's field
//! tables are made from these files (`cargo xtask guide`), so run that next.

use crate::process::{cargo, repo_root, run_step};
use crate::Result;

/// The tests in `bones-engine` that own a schema, and the file each writes.
pub const SCHEMAS: [(&str, &str); 2] = [
    (
        "modules::game_engine::area::format::tests::the_committed_schema_is_current",
        "schemas/game-engine-area.schema.json",
    ),
    (
        "modules::game_engine::ui::tests::the_committed_schema_is_current",
        "schemas/game-engine-ui.schema.json",
    ),
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask schemas".to_string());
    }
    let root = repo_root();
    for (test, file) in SCHEMAS {
        run_step(
            &format!("Regenerating {file}"),
            cargo(
                &root,
                &[
                    "test",
                    "-p",
                    "bones-engine",
                    "--features",
                    "game-area,game-ui",
                    "--lib",
                    test,
                    "--",
                    "--exact",
                ],
            )
            .env("BONES_WRITE_SCHEMAS", "1"),
        )?;
    }
    println!();
    println!("Written schemas/. Run `cargo xtask guide` to refresh the tables made from them.");
    Ok(())
}
