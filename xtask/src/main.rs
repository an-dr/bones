//! Build automation for this repository, run as `cargo xtask <command>`
//! (the alias lives in `.cargo/config.toml`). Written in Rust so the
//! toolchain that builds the engine is the only thing it needs: no shell,
//! no script runtime, one implementation for every platform.
//!
//! Every command checks its prerequisites first (prereq.rs) and stops with
//! install hints rather than installing anything.

mod archive;
mod bench;
mod boundaries;
mod check_packages;
mod commits;
mod copies;
mod dist;
mod docs_check;
#[cfg(test)]
mod docs_coverage;
mod document_names;
mod example;
mod files;
mod fixtures;
mod guide;
mod lint;
mod lucide;
mod metadata;
mod native;
mod plugin_docs;
mod plugins;
mod prereq;
mod process;
mod schemas;
mod standalone;
mod starters;
mod test;
#[cfg(test)]
mod tests;

use std::process::ExitCode;

/// Every command reports failure as a message the developer can act on;
/// main prints it and exits non-zero.
type Result<T = ()> = std::result::Result<T, String>;

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  bench           prepare and score an agent benchmark task (tests/agent/README.md)
  check-commits   fail if a commit in a git log range credits an AI tool as an author
  check-docs      warn if a git log range changes user-facing code but not the user guide
  check-packages  compile every crate from the archive crates.io would get;
                  uploads nothing
  copies          refresh the licence and agent plugin files that crates ship
  doctor          check every prerequisite and say how to install what is missing
  dist            bundle bones-develop, the guest ABI, and product guidance
                  (--no-archive: dist/ only)
  example         build one example into its own dist/ (no name: list them)
  fixtures        build the .wasm extensions some tests load
  guide           regenerate the user guide's generated blocks from their sources
  lint            check formatting and lints only
  lucide          bring a Lucide release in from an unpacked lucide-static package
  linux-packages  print the Debian/Ubuntu packages a Linux build needs
  plugin-docs     regenerate the bones-user plugin's documentation reference
  plugins         check agent-plugins/ against Agent Plugins 1.0.0
  schemas         regenerate schemas/ from the types that read each data format
  starters        create a project with each starter extension and run its checks
  test            build fixtures, run every gate and the whole test matrix";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("bench") => bench::run(&args[1..]),
        Some("check-commits") => commits::run(&args[1..]),
        Some("check-docs") => docs_check::run(&args[1..]),
        Some("check-packages") => check_packages::run(&args[1..]),
        Some("copies") => copies::run(&args[1..]),
        Some("doctor") => prereq::run_doctor(),
        Some("dist") => dist::run(&args[1..]),
        Some("example") => example::run(&args[1..]),
        Some("fixtures") => fixtures::run(&args[1..]),
        Some("starters") => starters::run(&args[1..]),
        Some("guide") => guide::run(&args[1..]),
        Some("lint") => lint::run(&args[1..]),
        Some("linux-packages") => {
            println!("{}", prereq::LINUX_PACKAGES.join(" "));
            Ok(())
        }
        Some("lucide") => lucide::run(&args[1..]),
        Some("plugin-docs") => plugin_docs::run(&args[1..]),
        Some("plugins") => plugins::run(&args[1..]),
        Some("schemas") => schemas::run(&args[1..]),
        Some("test") => test::run(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!();
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
