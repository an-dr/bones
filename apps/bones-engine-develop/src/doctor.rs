//! `bones-develop doctor`: checks the machine and the project, and says how to
//! fix each problem. Installs nothing.

use std::path::PathBuf;
use std::process::Command;

use crate::project::Project;
use crate::{dependencies, versions, Result};

const C_COMPILERS: [&str; 5] = ["cl", "clang-cl", "clang", "gcc", "cc"];

const LINUX_PACKAGES: [&str; 26] = [
    "pkg-config",
    "libasound2-dev",
    "libpulse-dev",
    "libx11-dev",
    "libxext-dev",
    "libxrandr-dev",
    "libxcursor-dev",
    "libxfixes-dev",
    "libxi-dev",
    "libxss-dev",
    "libxtst-dev",
    "libxkbcommon-dev",
    "libwayland-dev",
    "wayland-protocols",
    "libdecor-0-dev",
    "libegl1-mesa-dev",
    "libgl1-mesa-dev",
    "libgles2-mesa-dev",
    "libdrm-dev",
    "libgbm-dev",
    "libdbus-1-dev",
    "libudev-dev",
    "libibus-1.0-dev",
    "libgtk-3-dev",
    "libwebkit2gtk-4.1-dev",
    "libssl-dev",
];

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

    report(
        output("cargo", &["--version"]).is_some(),
        "cargo",
        "install Rust from https://rustup.rs",
    );
    report(
        has_c_compiler(),
        "C compiler (for building SDL3)",
        if cfg!(windows) {
            "install Visual Studio Build Tools with \"Desktop development with C++\" (https://visualstudio.microsoft.com/downloads/), or LLVM clang (winget install LLVM.LLVM)"
        } else {
            "install gcc or clang from your system package manager"
        },
    );
    report(
        output("cmake", &["--version"]).is_some(),
        "CMake (for building SDL3)",
        if cfg!(windows) {
            "install CMake from https://cmake.org/download/ or winget install Kitware.CMake"
        } else {
            "install cmake from your system package manager, or https://cmake.org/download/"
        },
    );

    let missing_linux = missing_linux_packages();
    if cfg!(target_os = "linux") {
        let fix = format!("sudo apt-get install {}", missing_linux.join(" "));
        report(missing_linux.is_empty(), "Linux development packages", &fix);
    }

    if project.as_ref().is_some_and(Project::has_guest) {
        report(
            bones_engine::build::target_installed(bones_engine::build::TARGET),
            "the wasm32-wasip2 target",
            bones_engine::build::INSTALL_TARGET,
        );
    }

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
                "      the app uses the local bones checkout at {}",
                checkout.display()
            ),
            (None, Some(version)) => println!("      the app pins bones-engine {version}"),
            (None, None) => println!("      it pins no bones-engine version and no local checkout"),
        }
        if project.has_guest() {
            check_abi(project, &mut report);
        }
    }

    match problems {
        0 => Ok(()),
        n => Err(format!("{n} problem(s) above")),
    }
}

fn check_abi(project: &Project, report: &mut impl FnMut(bool, &str, &str)) {
    let Some(pinned) = project.pinned_abi() else {
        println!("      ABI pin not checked: the guest uses a path dependency");
        return;
    };
    let expected = project
        .engine_checkout()
        .and_then(|dir| checkout_abi(&dir))
        .unwrap_or_else(|| versions::ABI.to_string());
    let pinned_clean = pinned.trim_start_matches(['=', '^', '~']);
    let expected_pin = dependencies::pin(&expected);
    report(
        pinned_clean == expected,
        &format!("the guest pins ABI {pinned}; bones supplies {expected}"),
        &format!(
            "set version = \"{expected_pin}\" for bones-engine-messages in extension/Cargo.toml"
        ),
    );
}

fn checkout_abi(checkout: &std::path::Path) -> Option<String> {
    let manifest =
        std::fs::read_to_string(checkout.join("crates/bones-engine-messages/Cargo.toml")).ok()?;
    manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .map(str::to_string)
}

fn has_c_compiler() -> bool {
    if C_COMPILERS
        .iter()
        .any(|compiler| output(compiler, &["--version"]).is_some() || is_on_path(compiler))
    {
        return true;
    }
    cfg!(windows) && has_msvc_vcvarsall()
}

fn has_msvc_vcvarsall() -> bool {
    ["ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|root| PathBuf::from(root).join("Microsoft Visual Studio"))
        .flat_map(subdirectories)
        .flat_map(subdirectories)
        .map(|edition| edition.join(r"VC\Auxiliary\Build\vcvarsall.bat"))
        .any(|candidate| candidate.is_file())
}

fn subdirectories(dir: PathBuf) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect()
}

fn is_on_path(program: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    let exe = format!("{program}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&paths).any(|dir| dir.join(&exe).is_file())
}

fn missing_linux_packages() -> Vec<&'static str> {
    if !cfg!(target_os = "linux") || !is_on_path("dpkg-query") {
        return Vec::new();
    }
    LINUX_PACKAGES
        .into_iter()
        .filter(|package| {
            output("dpkg-query", &["-W", "-f=${Status}", package])
                .is_none_or(|status| !status.contains("install ok installed"))
        })
        .collect()
}

/// A command's stdout, or `None` when it cannot run or fails.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
