//! Build automation for this repository, run as `cargo xtask <command>`
//! (the alias lives in `.cargo/config.toml`). Written in Rust so the
//! toolchain that builds the engine is the only thing it needs: no shell,
//! no script runtime, one implementation for every platform.
//!
//! Every command checks its prerequisites first (prereq.rs) and stops with
//! install hints rather than installing anything.

mod archive;
mod bench;
mod commits;
mod dist;
mod docs_check;
#[cfg(test)]
mod docs_coverage;
mod example;
mod files;
mod guide;
mod lucide;
mod metadata;
mod native;
mod plugin_docs;
mod plugins;
mod prereq;
mod process;
mod schemas;
mod test;
mod ts_codec;
mod vectors;
mod wire_format;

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
  doctor          check every prerequisite and say how to install what is missing
  dist            bundle bones-develop, the guest ABI, and product guidance
                  (--no-archive: dist/ only)
  example         build one example into its own dist/ (no name: list them)
  guide           regenerate the user guide's generated blocks from their sources
  lucide          bring a Lucide release in from an unpacked lucide-static package
  linux-packages  print the Debian/Ubuntu packages a Linux build needs
  plugin-docs     regenerate the bones-user plugin's documentation reference
  plugins         check agent-plugins/ against Agent Plugins 1.0.0
  schemas         regenerate schemas/ from the types that read each data format
  test            build fixtures, run every gate and the whole test matrix
  ts-codec        regenerate the TypeScript guest's messages.ts from wit/wire-format.json
  vectors         regenerate wit/vectors/vectors.txt from the bones-messages codec
  wire-format     render wit/wire-format.json as wire-format.md and its JSON Schema";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("bench") => bench::run(&args[1..]),
        Some("check-commits") => commits::run(&args[1..]),
        Some("check-docs") => docs_check::run(&args[1..]),
        Some("doctor") => prereq::run_doctor(),
        Some("dist") => dist::run(&args[1..]),
        Some("example") => example::run(&args[1..]),
        Some("guide") => guide::run(&args[1..]),
        Some("linux-packages") => {
            println!("{}", prereq::LINUX_PACKAGES.join(" "));
            Ok(())
        }
        Some("lucide") => lucide::run(&args[1..]),
        Some("plugin-docs") => plugin_docs::run(&args[1..]),
        Some("plugins") => plugins::run(&args[1..]),
        Some("schemas") => schemas::run(&args[1..]),
        Some("test") => test::run(),
        Some("ts-codec") => ts_codec::run(&args[1..]),
        Some("vectors") => vectors::run(&args[1..]),
        Some("wire-format") => wire_format::run(&args[1..]),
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
