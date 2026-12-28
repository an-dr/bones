//! The help text: a list of the commands, and one text for each command with
//! its own options, so nobody reads the options of all commands at once.

/// The commands as `bones-develop --help` lists them.
pub const OVERVIEW: &str = "\
usage: bones-develop <command>

Work on a project:
  new         write a project that builds and passes its tests
  watch       run the application, and build and start it again when it changes
  build       build release versions into dist/
  screenshot  run the application without a window and save one frame as a PNG
  doctor      check the machine and the project, and say how to fix them

Work with AI agents:
  mcp         offer the running application to an AI agent over MCP
  ai-plugin   install the instructions that teach an AI agent to build on bones

bones-develop <command> --help shows the options of one command.
bones-develop --version prints the versions of the tool, the engine, and the ABI.";

/// The help text of one command, or none when there is no such command.
pub fn of(command: &str) -> Option<String> {
    let own = match command {
        "new" => {
            "\
usage: bones-develop new <name> [--kind <kind>] [--extension] [--bones-path <checkout>]

Writes a project that builds and passes its tests. It needs no network.

  --kind <app|game|egui|web>  what to start from; app, the default, is an empty window
  --extension                 add a WASM extension, its tests, and the calls that load it
  --bones-path <checkout>     depend on a local copy of the bones repository"
        }
        "watch" => {
            "\
usage: bones-develop watch [--devtools <port>]

Builds the application and starts it with devtools on. When its source changes, it is
built and started again; when an extension changes, only the extension is replaced.

  --devtools <port>  the devtools port; 8642 by default"
        }
        "build" => {
            "\
usage: bones-develop build

Builds release versions of the application, the launcher, and the extension into dist/."
        }
        "screenshot" => {
            "\
usage: bones-develop screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]

Builds the application, runs it without a visible window, and saves one frame as a PNG.

  --out <file.png>   where to save it; screenshot.png by default
  --press <key>      press a key first; may be repeated
  --frames <n>       how many frames to run after the keys; 1 by default
  --window           use a visible window and capture all of it, web pages included"
        }
        "doctor" => {
            "\
usage: bones-develop doctor

Checks the machine and the project, and says how to fix what is missing."
        }
        "mcp" => {
            "\
usage: bones-develop mcp

Offers the running application to an AI agent over standard input and
output. The agent's own program starts it."
        }
        "ai-plugin" => {
            "\
usage: bones-develop ai-plugin <install|remove|status> [<where>] [--overwrite]

Installs, removes, or inspects the instructions that teach an AI agent to build on bones.

where, the current folder by default:
  --workspace <dir>  another folder
  --global           every AI tool found on this machine
  --tool <id>        one tool: antigravity, claude, codex, copilot, or deepseek; may be
                     repeated

  --overwrite        also replace or remove copies the user edited"
        }
        _ => return None,
    };
    Some(own.to_string())
}

/// The help text as the error for a command line that does not fit it.
pub fn error<T>(command: &str) -> crate::Result<T> {
    Err(of(command).unwrap_or_else(|| OVERVIEW.to_string()))
}

#[cfg(test)]
mod tests;
