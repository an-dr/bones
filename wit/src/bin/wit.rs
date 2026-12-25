//! `cargo wit <command>`: keeps the generated files of `wit/` current. The
//! alias is in the repository's `.cargo/config.toml`.

use std::process::ExitCode;

use bones_engine_wit::generate::{self, Result};

const USAGE: &str = "\
usage: cargo wit <command>

commands:
  check       list the generated files that are out of date, and fail if there are any
  update      rewrite the generated files that are out of date";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["check"] => check(),
        ["update"] => update(),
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

fn check() -> Result {
    let stale = generate::stale(generate::directory())?;
    if stale.is_empty() {
        println!("Every generated file is current.");
        return Ok(());
    }
    let paths: Vec<&str> = stale.iter().map(|(path, _)| *path).collect();
    Err(format!(
        "out of date: {}. Run `cargo wit update` and review the diff",
        paths.join(", ")
    ))
}

fn update() -> Result {
    let updated = generate::update(generate::directory())?;
    for path in &updated {
        println!("Written wit/{path}.");
    }
    println!("{} file(s) updated.", updated.len());
    Ok(())
}
