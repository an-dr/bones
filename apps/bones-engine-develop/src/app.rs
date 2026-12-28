//! `bones-develop app`: works on an application that runs already, as a debugger's
//! commands do. None of them builds or starts anything; each does one thing
//! over devtools and leaves the application running.
//!
//! They are the MCP tools under the names a person types, so the command line
//! and an AI agent do the same things.

use serde_json::{json, Map, Value};

use crate::devtools_client::DevtoolsClient;
use crate::mcp::Tools;
use crate::project::Project;
use crate::{help, port, screenshot, Result};

/// The commands this module carries out.
pub const COMMANDS: &[&str] = &[
    "pause",
    "step",
    "resume",
    "press",
    "type",
    "click",
    "screenshot",
    "messages",
    "logs",
    "frame",
    "publish",
    "send",
    "extensions",
    "load",
    "unload",
    "reload",
    "stop",
    "default",
];

pub fn run(args: &[String]) -> Result {
    let (typed, command, args) = split(args)?;
    let line = parse(command, args)?;
    let client = DevtoolsClient {
        port: port::choose(typed),
    };
    let answer = match command {
        "default" => return default(client.port, &line),
        "screenshot" => return screenshot::run(&client, &line),
        // The tool of this name stops only an engine that the server launched.
        "stop" => client.request("POST", "/exit", b"")?.ok()?.text(),
        "step" => Tools::on(client).answer(command, &line).map_err(|error| {
            match error.starts_with("devtools answered 409") {
                true => "the application is not paused; run bones-develop app pause first".into(),
                false => error,
            }
        })?,
        _ => Tools::on(client).answer(command, &line)?,
    };
    let answer = match command {
        "messages" | "logs" | "extensions" => lines(command, &answer),
        _ => answer,
    };
    match answer.trim_end() {
        "" => {}
        answer => println!("{answer}"),
    }
    Ok(())
}

/// The port typed before the command, the command, and what follows it.
fn split(args: &[String]) -> Result<(Option<u16>, &str, &[String])> {
    let (typed, args) = match args.split_first() {
        // No command starts with a digit, so one is meant as the port.
        Some((first, rest)) if first.starts_with(|c: char| c.is_ascii_digit()) => {
            (Some(port::parse(first).map_err(only_a_port)?), rest)
        }
        _ => (None, args),
    };
    match args.split_first() {
        Some((command, rest)) if COMMANDS.contains(&command.as_str()) => Ok((typed, command, rest)),
        _ => help::error("app"),
    }
}

fn only_a_port(error: String) -> String {
    format!("{error}; an application is named by its port alone, because devtools answers only on its own machine")
}

/// The help for `bones-develop app <args> --help`: that of the command it
/// names, else the list of the commands.
pub fn help_for(args: &[String]) -> Option<String> {
    let named = args.iter().find(|arg| COMMANDS.contains(&arg.as_str()));
    help::of(named.map_or("app", |command| command))
}

/// Prints the port in use, or makes the project remember another one.
fn default(in_use: u16, line: &Value) -> Result {
    let Some(new) = line["port"].as_str() else {
        println!("{in_use}");
        return Ok(());
    };
    let new = port::parse(new).map_err(only_a_port)?;
    let project = Project::locate()
        .map_err(|error| format!("a port is remembered for a project, but {error}"))?;
    port::remember(&project.root, new)?;
    println!(
        "bones-develop app uses port {new} in {}",
        project.root.display()
    );
    if std::env::var_os(port::VARIABLE).is_some() {
        println!("{} is set and comes first", port::VARIABLE);
    }
    Ok(())
}

/// What a command takes: the names of its plain values, how many of them it
/// needs, and its options.
fn takes(command: &str) -> (&'static [&'static str], usize, &'static [&'static str]) {
    match command {
        "step" => (&["frames"], 0, &[]),
        "press" => (&["key"], 1, &["--frames"]),
        "type" => (&["text"], 1, &[]),
        "click" => (&["x", "y"], 2, &["--button"]),
        "screenshot" => (&[], 0, &["--out", "--window"]),
        "messages" => (&["topic"], 0, &["--limit"]),
        "logs" => (&["category"], 0, &["--limit"]),
        "publish" => (&["topic", "fields"], 1, &["--hex"]),
        "send" => (&["endpoint", "text"], 1, &[]),
        "default" => (&["port"], 0, &[]),
        "load" | "unload" | "reload" => (&["name"], 1, &[]),
        _ => (&[], 0, &[]),
    }
}

/// What follows a command, as the arguments of the tool with its name.
fn parse(command: &str, args: &[String]) -> Result<Value> {
    let (names, needed, options) = takes(command);
    let mut arguments = Map::new();
    let mut given = 0;
    let mut plain_only = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--" && !plain_only {
            plain_only = true;
            continue;
        }
        let option = !plain_only && options.contains(&arg.as_str());
        let (name, value) = match (option, names.get(given)) {
            (true, _) if arg == "--window" => {
                arguments.insert("window".into(), json!(true));
                continue;
            }
            (true, _) => match args.next() {
                Some(value) => (arg.trim_start_matches("--"), value),
                None => return help::error(command),
            },
            (false, Some(name)) if plain_only || !arg.starts_with("--") => {
                given += 1;
                (*name, arg)
            }
            _ => return help::error(command),
        };
        let value = match name {
            "frames" | "limit" => json!(whole(name, value)?),
            "x" | "y" => json!(position(name, value)?),
            "fields" => serde_json::from_str(value)
                .ok()
                .filter(Value::is_object)
                .ok_or_else(|| {
                    format!(
                        "the fields are a JSON object such as {{\"key\": \"Left\"}}, not '{value}'"
                    )
                })?,
            _ => json!(value),
        };
        arguments.insert(name.into(), value);
    }
    let two_payloads = arguments.contains_key("fields") && arguments.contains_key("hex");
    match given < needed || two_payloads {
        true => help::error(command),
        false => Ok(Value::Object(arguments)),
    }
}

fn position(name: &str, value: &str) -> Result<f64> {
    let number = value.parse().ok().filter(|number: &f64| *number >= 0.0);
    number.ok_or_else(|| format!("{name} is a position in the window, not '{value}'"))
}

fn whole(name: &str, value: &str) -> Result<u32> {
    let number = value.parse().ok().filter(|number| *number > 0);
    number.ok_or_else(|| format!("{name} is a whole number above 0, not '{value}'"))
}

/// A JSON list as one line for each entry, for a person to read.
fn lines(command: &str, list: &str) -> String {
    let list: Vec<Value> = serde_json::from_str(list).unwrap_or_default();
    let word = |value: &Value| match value {
        Value::Null => "-".to_string(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    list.iter()
        .map(|entry| {
            let keys = match command {
                // The bytes of a message whose fields are not known.
                "messages" if entry["fields"].is_null() => &["topic", "sender", "hex"][..],
                "messages" => &["topic", "sender", "fields"],
                "logs" => &["level", "category", "message"],
                _ => &["name", "state"],
            };
            let words: Vec<_> = keys.iter().map(|key| word(&entry[key])).collect();
            words.join("  ") + "\n"
        })
        .collect()
}

#[cfg(test)]
mod tests;
