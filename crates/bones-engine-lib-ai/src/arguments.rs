use std::path::{Path, PathBuf};

use bones_engine_lib_ai::{Lifetime, Method, Plugin, Request, Setup, Target};

pub const USAGE: &str = "\
Usage: bones-ai <command> [options]

Sets up AI coding tools with a product's skills and MCP servers.
Prints one JSON object. Exits with 0, 1 when something failed, 2 on wrong usage.

  describe             the given plugins and the AI tools on this machine
  inspect              how far each target is from each plugin
  install              install, update, and finish renames
  uninstall            remove what was installed
  check                find what is broken
  section set          put the text on standard input in a file, as a section
  section remove       take a section out of a file

  --plugin <folder>    an Agent Plugins package or a skill; may be repeated
  --target <id>        antigravity, claude, codex, copilot, deepseek, or
                       workspace; may be repeated
  --workspace <dir>    the workspace to act on
  --link               link skills instead of copying them
  --overwrite-edited   install over skills and servers the user edited
  --remove-edited      uninstall those too
  --home <dir>         use another home folder than the current user's
  --file <file>        the file a section is in, such as AGENTS.md
  --id <id>            the section's name
  --temporary          the agent removes the section when its work is finished";

/// What the command line asks for.
pub enum Arguments {
    Operation { setup: Setup, request: Request },
    Section(SectionCommand),
}

// Only ever a part of `Arguments`.
pub enum SectionCommand {
    Set {
        file: PathBuf,
        id: String,
        lifetime: Lifetime,
    },
    Remove {
        file: PathBuf,
        id: String,
    },
}

// The options as given, before a command says which of them it takes.
#[derive(Default)]
struct Given {
    plugins: Vec<String>,
    targets: Vec<Target>,
    workspace: Option<String>,
    home: Option<String>,
    file: Option<String>,
    id: Option<String>,
    flags: Vec<&'static str>,
    names: Vec<&'static str>,
}

const FLAGS: [&str; 4] = [
    "--link",
    "--overwrite-edited",
    "--remove-edited",
    "--temporary",
];

impl Arguments {
    pub fn parse(arguments: &[String]) -> Result<Self, String> {
        let (command, rest) = match arguments {
            [section, verb, rest @ ..] if section == "section" => {
                (format!("{section} {verb}"), rest)
            }
            [command, rest @ ..] => (command.clone(), rest),
            [] => return Err("no command given".to_string()),
        };
        let allowed: &[&str] = match command.as_str() {
            "describe" => &["--plugin", "--workspace", "--home"],
            "inspect" => &["--plugin", "--target", "--workspace", "--home"],
            "install" => &[
                "--plugin",
                "--target",
                "--workspace",
                "--home",
                "--link",
                "--overwrite-edited",
            ],
            "uninstall" => &[
                "--plugin",
                "--target",
                "--workspace",
                "--home",
                "--remove-edited",
            ],
            "check" => &["--workspace", "--home"],
            "section set" => &["--file", "--id", "--temporary"],
            "section remove" => &["--file", "--id"],
            _ => return Err(format!("unknown command '{command}'")),
        };
        let given = Given::read(rest)?;
        if let Some(name) = given.names.iter().find(|name| !allowed.contains(name)) {
            return Err(format!("{command} takes no {name}"));
        }
        if let Some(verb) = command.strip_prefix("section ") {
            let file = given.file.ok_or("give the file with --file")?.into();
            let id = given.id.ok_or("give the section's name with --id")?;
            return Ok(Self::Section(if verb == "set" {
                let lifetime = if given.flags.contains(&"--temporary") {
                    Lifetime::Temporary
                } else {
                    Lifetime::Permanent
                };
                SectionCommand::Set { file, id, lifetime }
            } else {
                SectionCommand::Remove { file, id }
            }));
        }
        given.operation(&command)
    }
}

impl Given {
    fn read(arguments: &[String]) -> Result<Self, String> {
        let mut given = Self::default();
        let mut arguments = arguments.iter();
        while let Some(argument) = arguments.next() {
            if let Some(flag) = FLAGS.into_iter().find(|flag| flag == argument) {
                given.flags.push(flag);
                given.names.push(flag);
                continue;
            }
            let mut value = || {
                let value = arguments.next().cloned();
                value.ok_or_else(|| format!("{argument} needs a value"))
            };
            given.names.push(match argument.as_str() {
                "--plugin" => {
                    given.plugins.push(value()?);
                    "--plugin"
                }
                "--target" => {
                    given.targets.push(Target::from_id(&value()?)?);
                    "--target"
                }
                "--workspace" => {
                    given.workspace = Some(value()?);
                    "--workspace"
                }
                "--home" => {
                    given.home = Some(value()?);
                    "--home"
                }
                "--file" => {
                    given.file = Some(value()?);
                    "--file"
                }
                "--id" => {
                    given.id = Some(value()?);
                    "--id"
                }
                _ => return Err(format!("unknown option '{argument}'")),
            });
        }
        Ok(given)
    }

    fn operation(self, command: &str) -> Result<Arguments, String> {
        let flag = |name| self.flags.contains(&name);
        if matches!(command, "inspect" | "install" | "uninstall") && self.plugins.is_empty() {
            return Err(format!("{command} needs a --plugin"));
        }
        if matches!(command, "install" | "uninstall") && self.targets.is_empty() {
            return Err(format!("{command} needs a --target"));
        }
        // A request names plugins; here every one given is meant.
        let names = || -> Result<Vec<String>, String> {
            let read = |path: &String| Plugin::read(Path::new(path)).map(|plugin| plugin.name);
            let names: Result<_, _> = self.plugins.iter().map(read).collect();
            names.map_err(|error| error.to_string())
        };
        let request = match command {
            "describe" => Request::Describe {},
            "inspect" => Request::Inspect {
                plugins: None,
                targets: (!self.targets.is_empty()).then(|| self.targets.clone()),
            },
            "install" => Request::Install {
                plugins: names()?,
                targets: self.targets.clone(),
                method: if flag("--link") {
                    Method::Link
                } else {
                    Method::Copy
                },
                overwrite_edited: flag("--overwrite-edited"),
            },
            "uninstall" => Request::Uninstall {
                plugins: names()?,
                targets: self.targets.clone(),
                remove_edited: flag("--remove-edited"),
            },
            _ => Request::Check {},
        };
        let mut setup = Setup::new();
        for plugin in &self.plugins {
            setup = setup.plugin(plugin);
        }
        if let Some(home) = &self.home {
            setup = setup.home(home);
        }
        if let Some(root) = &self.workspace {
            setup = setup.workspace(root);
        }
        Ok(Arguments::Operation { setup, request })
    }
}
