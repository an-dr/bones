//! The help text: a list of the commands, and one text for each command with
//! its own options, so nobody reads the options of all commands at once.

/// The commands as `bones-develop --help` lists them.
pub const OVERVIEW: &str = "\
usage: bones-develop <command>

Work on a project:
  new        write a project that builds and passes its tests
  run        build the application and start it, ready for the commands of app
  build      build release versions into dist/, or only the extension
  doctor     check the machine and the project, and say how to fix them

Work on a running application, as a debugger does:
  app        pause it, step it, press keys, save a picture, read its messages, and more

Work with AI agents:
  mcp        offer the commands of app to an AI agent over MCP
  ai-plugin  install the instructions that teach an AI agent to build on bones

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
        "run" => {
            "\
usage: bones-develop run [--offscreen] [--devtools <port>]

Builds the application and its extension, starts the application with devtools on, and
ends when it does. It does not watch the source: run it again after a change.

  --offscreen        draw in memory instead of a window, for a machine without a display
  --devtools <port>  the port that bones-develop app connects to; the project remembers it"
        }
        "build" => {
            "\
usage: bones-develop build [--extension]

Builds release versions of the application, the launcher, and the extension into dist/.

  --extension        build only the extension, into the place the project runs it from; an
                     application that is running replaces it without a restart, a paused
                     one with its next step"
        }
        "app" => {
            "\
usage: bones-develop app [<port>] <command>

Works on an application that runs already, as a debugger does. Nothing is built or started.

  pause        stop time; the window keeps drawing
  step         run a number of frames while paused
  resume       let time run again
  press        press a key, hold it, and release it
  type         type a text into the focused field
  click        click at a position in the window
  screenshot   save what the application shows as a PNG
  messages     print the recorded messages
  logs         print the last log lines
  frame        print the draw commands of the last frame
  publish      publish a message
  send         ask a module or an extension, and print its answer
  extensions   print the state of each extension
  load, unload, reload
               change one extension
  stop         ask the application to close
  default      print the port in use, or remember another one for this project

<port> is where the application's devtools listen. Without it: BONES_DEVTOOLS_PORT, then the
port the project remembers from its last run, then 8642.

bones-develop app <command> --help shows the options of one command."
        }
        "doctor" => {
            "\
usage: bones-develop doctor

Checks the machine and the project, and says how to fix what is missing."
        }
        "pause" => {
            "\
usage: bones-develop app [<port>] pause

Stops time: no part of the application gets another tick, so games, animations, and timers
in extensions stand still. The window keeps drawing."
        }
        "step" => {
            "\
usage: bones-develop app [<port>] step [<frames>]

Runs this many frames of a paused application, 1 by default, and returns when they are done,
however long that takes."
        }
        "resume" => {
            "\
usage: bones-develop app [<port>] resume

Lets time run again."
        }
        "press" => {
            "\
usage: bones-develop app [<port>] press <key> [--frames <n>]

Presses a key, such as Left, Space, or A, holds it, and releases it. Join keys that are
held together with +, as in Ctrl+A. Widgets get the key first, as from the user.

  --frames <n>       how long to hold it, 1 frame by default; a paused application is
                     stepped by as many"
        }
        "type" => {
            "\
usage: bones-develop app [<port>] type <text>

Types a text into the focused field. A line break is the Return key. A paused
application reacts with the next step. Put -- before a text that begins with two dashes."
        }
        "click" => {
            "\
usage: bones-develop app [<port>] click <x> <y> [--button <button>]

Clicks at a position, counted from the top left corner of the window as the pixels of a
screenshot are. A web page does not get it. A paused application reacts with the next step.

  --button <left|right|middle>  the mouse button; left by default"
        }
        "screenshot" => {
            "\
usage: bones-develop app [<port>] screenshot [--out <file.png>] [--window]

Saves what the application shows at this moment. It presses nothing and moves no time.

  --out <file.png>   where to save it; screenshot.png by default
  --window           the whole visible window, web pages included, instead of what the
                     engine draws"
        }
        "messages" => {
            "\
usage: bones-develop app [<port>] messages [<topic>] [--limit <n>]

Prints the recorded messages, oldest first: topic, sender, and fields. A topic, or the
beginning of one, narrows them.

  --limit <n>        only this many of the newest; 50 by default"
        }
        "logs" => {
            "\
usage: bones-develop app [<port>] logs [<part>] [--limit <n>]

Prints the last log lines, or those of one module or extension.

  --limit <n>        only this many of the newest"
        }
        "frame" => {
            "\
usage: bones-develop app [<port>] frame

Prints the draw commands of the last frame as text."
        }
        "publish" => {
            "\
usage: bones-develop app [<port>] publish <topic> [<fields> | --hex <bytes>]

Publishes a message of the engine, with its fields as a JSON object:
  bones-develop app publish input/key-down '{\"key\": \"Left\"}'

  --hex <bytes>      the payload as hex, for a topic of your application"
        }
        "send" => {
            "\
usage: bones-develop app [<port>] send <endpoint> [<text>]

Asks one module or extension directly and prints its answer."
        }
        "extensions" => {
            "\
usage: bones-develop app [<port>] extensions

Prints the state of each extension."
        }
        "load" | "unload" | "reload" => {
            "\
usage: bones-develop app [<port>] load|unload|reload <name>

Asks the application to change one extension, named as its .wasm file. An application that
does not allow devtools to do so refuses, and logs says so."
        }
        "stop" => {
            "\
usage: bones-develop app [<port>] stop

Asks the application to close, as the user would."
        }
        "default" => {
            "\
usage: bones-develop app default [<port>]

Prints the port in use, or makes the project remember another one."
        }
        "mcp" => {
            "\
usage: bones-develop mcp

Offers the commands of bones-develop app to an AI agent over standard input and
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
