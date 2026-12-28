//! `bones-develop`: the offline developer tools for products built on bones
//! (ADR-043, ADR-070).
//!
//! Each subcommand lives in its own module; this file only dispatches and
//! reports a failure as one message with what to do about it.

mod ai_plugin;
mod base64;
mod catalogue;
mod dependencies;
mod devtools_client;
mod doctor;
mod hex;
mod kind;
mod mcp;
mod new_project;
mod project;
mod scaffold;
mod screenshot;
mod supported;
mod versions;
mod watch;

use std::process::ExitCode;

/// Every command reports failure as a message the user can act on.
type Result<T = ()> = std::result::Result<T, String>;

const USAGE: &str = "\
usage: bones-develop <command>

commands:
  new <name> [--kind app|game|egui|web] [--extension] [--bones-path <checkout>]
                 write a native application that builds and passes its checks, pinning
                 crates.io versions (or a local checkout with --bones-path);
                 --extension: also host WASM extensions, and start with one
  watch [--devtools <port>]
                 run the app, restart on app edits, and hot-reload the extension on save
  build          build and package the app, launcher, and extension in dist/
  screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]
                 build, run offscreen, press keys, step frames, save the frame as a PNG;
                 --window: a visible window, captured whole with its web panels
  mcp            serve the devtools channel to an AI agent over MCP on stdio
  ai-plugin <install|remove|status> [--global | --tool <id>... | --workspace <dir>] [--overwrite]
                 install, remove, or check the bundled bones-user AI plugin
  doctor         check this machine and project, and say how to fix what is missing

Every project owns its executable; see app/src/app.rs for module composition.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    // `--help` anywhere is a request for the usage, never a name or a value.
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let result = match args.first().map(String::as_str) {
        Some("new") => new_project::run(rest),
        Some("watch") => watch::run(rest),
        Some("build") => project::Project::find().and_then(|project| {
            let artifacts = project.build_product()?;
            println!("App: {}", artifacts.app.display());
            println!("Launcher: {}", artifacts.launcher.display());
            Ok(())
        }),
        Some("screenshot") => screenshot::run(rest),
        Some("mcp") => mcp::run(),
        Some("ai-plugin") => ai_plugin::run(rest),
        Some("doctor") => doctor::run(),
        Some("--version") => {
            println!(
                "bones-develop {} (engine {}, ABI {})",
                versions::TOOL,
                versions::ENGINE,
                versions::ABI
            );
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
