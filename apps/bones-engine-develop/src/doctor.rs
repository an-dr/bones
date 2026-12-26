//! `bones-develop doctor`: checks the machine and the project, and says how to
//! fix each problem. Installs nothing.

use std::process::Command;

use crate::home;
use crate::project::Project;
use crate::source::Source;
use crate::Result;

pub fn run() -> Result {
    let mut problems = 0;
    let project = Project::locate().ok();
    let mut report = |ok: bool, what: &str, fix: &str| match ok {
        true => println!("ok    {what}"),
        false => {
            problems += 1;
            println!("FAIL  {what}\n      {fix}");
        }
    };

    let cargo = output("cargo", &["--version"]);
    report(
        cargo.is_some(),
        "cargo",
        "install Rust from https://rustup.rs",
    );
    if project.as_ref().is_some_and(Project::has_guest) {
        report(
            bones_engine::build::target_installed(bones_engine::build::TARGET),
            "the wasm32-wasip2 target",
            bones_engine::build::INSTALL_TARGET,
        );
    }

    report(
        output("git", &["--version"]).is_some(),
        "git, to fetch engine sources",
        "install git from https://git-scm.com",
    );

    if let Some(project) = &project {
        println!(
            "      project {} at {}",
            project.name,
            project.root.display()
        );
        let supported = project.check_supported();
        report(
            supported.is_ok(),
            "an engine this bones-develop works with",
            &supported.err().unwrap_or_default(),
        );
        match (project.engine_checkout(), project.pinned_engine()) {
            (Some(checkout), _) => println!(
                "      the app uses the bones checkout at {}",
                checkout.display()
            ),
            (None, Some(tag)) => println!("      the app pins bones {tag}"),
            (None, None) => println!("      it pins no bones source: no v* tag and no checkout"),
        }
    }
    if let Some(project) = &project {
        let source = project.engine_checkout().or_else(|| {
            let tag = project.pinned_engine()?;
            Some(home::home().ok()?.join("sources").join(tag))
        });
        let source_abi = source.as_ref().and_then(|path| Source::at(path).abi().ok());
        if project.has_guest() && project.pinned_abi().is_none() {
            println!("      ABI pin not checked: the guest uses a path dependency");
        } else if project.has_guest() && source_abi.is_none() {
            println!("      ABI pin not checked: the selected bones source is not cached");
        }
        if let (Some(pinned), Some(source_abi)) = (project.pinned_abi(), &source_abi) {
            report(
                pinned == *source_abi,
                &format!("the guest pins ABI {pinned}; bones supplies {source_abi}"),
                &format!("set tag = \"abi-v{source_abi}\" in extension/Cargo.toml, or use the matching bones source"),
            );
        }
    }

    match problems {
        0 => Ok(()),
        n => Err(format!("{n} problem(s) above")),
    }
}

/// A command's stdout, or `None` when it cannot run or fails.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
