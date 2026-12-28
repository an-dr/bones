//! `bones-develop`: the offline developer tools for products built on bones
//! (ADR-043, ADR-070).
//!
//! Each subcommand lives in its own module; this file only dispatches and
//! reports a failure as one message with what to do about it.

mod ai_plugin;
mod app;
mod base64;
mod catalogue;
mod dependencies;
mod devtools_client;
mod doctor;
mod help;
mod hex;
mod kind;
mod mcp;
mod new_project;
mod port;
mod project;
mod scaffold;
mod screenshot;
mod supported;
mod versions;
mod watch;

use std::process::ExitCode;

/// Every command reports failure as a message the user can act on.
type Result<T = ()> = std::result::Result<T, String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let command = args.first().map(String::as_str);
    // `--help` anywhere is a request for help, never a name or a value.
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        let own = match command {
            Some("app") => app::help_for(rest),
            command => command.and_then(help::of),
        };
        println!("{}", own.as_deref().unwrap_or(help::OVERVIEW));
        return ExitCode::SUCCESS;
    }
    let result = match command {
        Some("app") => app::run(rest),
        Some("new") => new_project::run(rest),
        Some("watch") => watch::run(rest),
        Some("build") => project::Project::find().and_then(|project| {
            let artifacts = project.build_product()?;
            println!("App: {}", artifacts.app.display());
            println!("Launcher: {}", artifacts.launcher.display());
            Ok(())
        }),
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
            eprintln!("{}", help::OVERVIEW);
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
