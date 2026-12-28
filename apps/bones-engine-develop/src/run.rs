//! `bones-develop run`: builds the project once and starts its application with
//! devtools on. It never looks at the sources: a save in the middle of an edit
//! would start a long build that fails, and a restart would lose the
//! application's state.

use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::devtools_client::DevtoolsClient;
use crate::project::Project;
use crate::{help, port, Result};

pub fn run(args: &[String]) -> Result {
    let Options { port, window } = parse(args)?;
    let project = Project::find()?;
    let port = port::choose(port);
    project.build()?;
    let mut child = start(&project, port, Output::Terminal, window)?;
    println!("devtools: port {port}; bones-develop app works on the application while it runs");
    let status = child.wait().map_err(|error| error.to_string())?;
    match status.success() {
        true => Ok(()),
        false => Err(format!("the application exited with {status}")),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Options {
    /// The port as typed; without one, the usual order decides.
    port: Option<u16>,
    window: Window,
}

fn parse(args: &[String]) -> Result<Options> {
    let mut port = None;
    let mut window = Window::Visible;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--offscreen" {
            window = Window::Offscreen;
            continue;
        }
        let value = args.next().map_or_else(|| help::error("run"), Ok)?;
        match arg.as_str() {
            "--devtools" => port = Some(port::parse(value)?),
            _ => return help::error("run"),
        }
    }
    Ok(Options { port, window })
}

/// Where a started application's output goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output {
    /// Inherited, so `run` streams the log to the terminal.
    Terminal,
    /// Stdout redirected to stderr, for `mcp`, whose stdout is the protocol.
    StderrOnly,
}

/// Where a started application draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// On the display, for a person to watch.
    Visible,
    /// In memory (`BONES_OFFSCREEN`): nothing on screen, no display needed,
    /// and `/screenshot` still answers.
    Offscreen,
}

/// Starts the product application with its devtools channel open, and lets the
/// project remember the port, so later commands find the application.
pub fn start(project: &Project, port: u16, output: Output, window: Window) -> Result<Child> {
    ensure_port_free(port)?;
    let mut command = Command::new("cargo");
    command
        .current_dir(&project.root)
        .args(["run", "--release", "--bin"])
        .arg(format!("{}-app", project.name));
    if output == Output::StderrOnly {
        command.stdout(std::io::stderr());
    }
    if window == Window::Offscreen {
        command.env("BONES_OFFSCREEN", "1");
    }
    command.env(port::VARIABLE, port.to_string());
    port::remember(&project.root, port)?;
    command
        .spawn()
        .map_err(|error| format!("starting the engine: {error}"))
}

/// Waits until the application answers on its devtools channel.
pub fn wait_until_ready(client: &DevtoolsClient, child: &mut Child) -> Result {
    let wait = Duration::from_secs(300);
    let deadline = Instant::now() + wait;
    while Instant::now() < deadline {
        if client.request("GET", "/health", b"").is_ok() {
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "the application exited with {status} before it was ready"
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(
        "the application started but its devtools channel never answered; check its log with bones-develop run"
            .to_string(),
    )
}

/// Stops an application `start`ed: an orderly exit first, so extensions run
/// their `shutdown`, then a kill if it hangs.
pub fn stop(client: &DevtoolsClient, mut child: Child) {
    let _ = client.request("POST", "/exit", b"");
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Fails with the fix when the devtools port is taken, usually by another
/// application: the new one would exit, and a client would talk to the old one.
fn ensure_port_free(port: u16) -> Result {
    std::net::TcpListener::bind(("127.0.0.1", port))
        .map(drop)
        .map_err(|_| {
            format!(
                "the devtools port {port} is already in use, probably by another application; \
                 choose another with bones-develop run --devtools <port> or bones-develop app default <port>"
            )
        })
}

#[cfg(test)]
mod tests;
