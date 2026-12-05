//! `cargo xtask schemas`: regenerates the JSON Schemas in `schemas/` from
//! the Rust types that read each data format.
//!
//! Each schema is written by its crate's own test, which otherwise checks
//! the committed file against the types on every run, as `vectors` does for
//! the wire format. The user guide's field tables are made from these files
//! (`cargo xtask guide`), so run that next.

use crate::process::{cargo, repo_root, run_step};
use crate::Result;

/// The crates that own a schema, and the file each writes.
pub const SCHEMAS: [(&str, &str); 2] = [
    ("bones-game-engine-area", "schemas/area.schema.json"),
    ("bones-game-engine-ui", "schemas/game-ui.schema.json"),
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask schemas".to_string());
    }
    let root = repo_root();
    for (package, file) in SCHEMAS {
        run_step(
            &format!("Regenerating {file}"),
            cargo(
                &root,
                &[
                    "test",
                    "-p",
                    package,
                    "--lib",
                    "the_committed_schema_is_current",
                ],
            )
            .env("BONES_WRITE_SCHEMAS", "1"),
        )?;
    }
    println!();
    println!("Written schemas/. Run `cargo xtask guide` to refresh the tables made from them.");
    Ok(())
}
