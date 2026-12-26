//! `cargo xtask dist [--no-archive]`: packages developer tools and contracts.

use std::fmt::Write as _;
use std::path::Path;

use crate::archive::{sha256_hex, write_zip};
use crate::files::{copy_dir, copy_file, exe_name, recreate_dir, write_file};
use crate::metadata::{
    abi_version, cargo_metadata, host_triple, package_version, packages, CONTRACT,
};
use crate::prereq::{self, Check};
use crate::process::{cargo, repo_root, run_step};
use crate::Result;

const RELEASE_README: &str = include_str!("../templates/README.md");

/// What a guest author outside Rust needs of `wit/`: the contract, not the
/// crate that ships it to Rust.
const CONTRACT_FILES: [&str; 4] = [
    "README.md",
    "extension.wit",
    "wire-format.json",
    "wire-format.schema.json",
];

/// The folders of the contract, copied whole.
const CONTRACT_FOLDERS: [&str; 3] = ["docs", "typescript", "vectors"];

/// Entries in `wit/` that belong only to the `bones-engine-wit` Rust crate
/// and are intentionally omitted from the language-neutral `dist/wit/` bundle.
#[cfg(test)]
const CRATE_ONLY: [&str; 3] = ["Cargo.toml", "LICENSE", "src"];

const USAGE: &str = "usage: cargo xtask dist [--no-archive]";

pub fn run(args: &[String]) -> Result {
    let options = Options::parse(args)?;
    prereq::require(&[Check::CCompiler, Check::CMake])?;

    let root = repo_root();
    let version = package_version(&root, "bones-engine-develop")?;
    let abi = abi_version(&root)?;
    // The developer tool is native, so the archive names its target platform.
    let (os, arch) = (platform_os(), platform_arch());
    let bundle_name = format!("bones-tools-{version}-{os}-{arch}");
    let dist = root.join("dist");

    run_step(
        "Building bones-develop",
        &mut cargo(&root, &["build", "-p", "bones-engine-develop", "--release"]),
    )?;

    recreate_dir(&dist)?;
    let cli = exe_name("bones-develop");
    copy_file(&root.join("target/release").join(&cli), &dist.join(&cli))?;

    println!("==> Copying the extension ABI...");
    recreate_dir(&dist.join("wit"))?;
    for name in CONTRACT_FILES {
        copy_file(
            &root.join(CONTRACT).join(name),
            &dist.join("wit").join(name),
        )?;
    }
    for name in CONTRACT_FOLDERS {
        copy_dir(
            &root.join(CONTRACT).join(name),
            &dist.join("wit").join(name),
        )?;
    }

    // Product guidance travels with the tool, without the repository.
    println!("==> Copying the agent plugin...");
    copy_dir(
        &root.join("agent-plugins/bones-user"),
        &dist.join("agent-plugins/bones-user"),
    )?;
    copy_file(
        &root.join("agent-plugins/README.md"),
        &dist.join("agent-plugins/README.md"),
    )?;

    // The MIT licence and third-party notices travel with the binary.
    println!("==> Copying licence and notices...");
    copy_file(&root.join("LICENSE"), &dist.join("LICENSE"))?;
    write_file(
        &dist.join("THIRD-PARTY-NOTICES.txt"),
        &third_party_notices(&root, &version, os, arch)?,
    )?;

    println!("==> Writing release README...");
    write_file(
        &dist.join("README.md"),
        &RELEASE_README
            .replace("{version}", &version)
            .replace("{os}", os)
            .replace("{arch}", arch)
            .replace("{abi}", &abi)
            .replace("{exe}", &cli),
    )?;

    println!();
    println!("Developer tools ready: {}", dist.join(&cli).display());
    println!("Extension ABI: dist/wit/extension.wit (bones:extension@{abi})");
    if options.archive {
        write_release_archive(&root, &dist, &bundle_name)?;
    }
    Ok(())
}

/// Zips dist/ under a directory named after the bundle -- so unpacking never
/// scatters files into the current directory -- and writes its checksum.
fn write_release_archive(root: &Path, dist: &Path, bundle_name: &str) -> Result {
    println!("==> Archiving {bundle_name}...");
    let archive_name = format!("{bundle_name}.zip");
    let archive = root.join(&archive_name);
    write_zip(dist, bundle_name, &archive)?;

    // This verifies a *download*, not a *build*: zip entries carry
    // modification times, so two runs produce different hashes from
    // identical inputs. Byte-reproducible builds are separate work
    // (docs/developer-guide/roadmap.md).
    let hash = sha256_hex(&archive)?;
    write_file(
        &root.join(format!("{archive_name}.sha256")),
        &format!("{hash}  {archive_name}\n"),
    )?;
    println!("Release archive: {archive_name}");
    println!("SHA256: {hash}");
    Ok(())
}

/// Generated from Cargo metadata for the tool's target platform.
fn third_party_notices(root: &Path, version: &str, os: &str, arch: &str) -> Result<String> {
    let triple = host_triple()?;
    let metadata = cargo_metadata(root, &["--filter-platform", triple.as_str()])?;
    let mut dependencies: Vec<_> = packages(&metadata)
        .filter(|package| !package["source"].is_null())
        .collect();
    dependencies.sort_by_key(|package| {
        (
            package["name"].as_str().unwrap_or_default().to_string(),
            package["version"].as_str().unwrap_or_default().to_string(),
        )
    });

    let mut notices = format!(
        "Third-party notices for bones {version} ({os}-{arch})\n\
         \n\
         The bones-develop executable links the packages below. Each remains under\n\
         its own licence; this file lists them so a redistributor can honour those\n\
         terms. bones itself is MIT -- see LICENSE.\n\
         \n\
         Generated by cargo xtask dist from cargo metadata for the host triple.\n\
         Licences are identified by SPDX expression rather than\n\
         reproduced; where a licence requires its full text to travel with a binary,\n\
         obtain that text from the package's own repository, linked below.\n\
         \n"
    );
    for package in dependencies {
        let license = match package["license"].as_str() {
            Some(license) => license.to_string(),
            None => format!("see {}", package["license_file"].as_str().unwrap_or("")),
        };
        let _ = writeln!(
            notices,
            "{} {}",
            str_of(package, "name"),
            str_of(package, "version")
        );
        let _ = writeln!(notices, "  licence:    {license}");
        if let Some(repository) = package["repository"].as_str() {
            let _ = writeln!(notices, "  repository: {repository}");
        }
        notices.push('\n');
    }
    Ok(notices)
}

fn str_of<'a>(package: &'a serde_json::Value, field: &str) -> &'a str {
    package[field].as_str().unwrap_or_default()
}

fn platform_os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

fn platform_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    }
}

// Private to this file: dist's parsed command line, never named outside it
// (docs/developer-guide/code-style.md's exception).
/// What `cargo xtask dist` was asked for.
struct Options {
    /// Whether to zip dist/ into a release archive.
    archive: bool,
}

impl Options {
    fn parse(args: &[String]) -> Result<Options> {
        let mut options = Options { archive: true };
        for arg in args {
            match arg.as_str() {
                "--no-archive" => options.archive = false,
                _ => return Err(USAGE.to_string()),
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wit_entry_is_copied_or_named_crate_only() {
        let wit = repo_root().join(CONTRACT);
        let entries =
            std::fs::read_dir(&wit).unwrap_or_else(|err| panic!("{}: {err}", wit.display()));
        for entry in entries {
            let entry = entry.unwrap();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let is_dir = entry.path().is_dir();
            let accounted = if is_dir {
                CONTRACT_FOLDERS.contains(&name.as_ref()) || CRATE_ONLY.contains(&name.as_ref())
            } else {
                CONTRACT_FILES.contains(&name.as_ref()) || CRATE_ONLY.contains(&name.as_ref())
            };
            assert!(
                accounted,
                "wit/{name} is neither copied by dist nor listed in CRATE_ONLY"
            );
        }
    }
}
