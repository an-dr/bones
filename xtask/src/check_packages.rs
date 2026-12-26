//! `cargo xtask check-packages`: packs every crate meant for crates.io and
//! compiles each from its archive. Uploads nothing; the archives stay in
//! `target/package/`.
//!
//! - An archive holds the crate's own folder and nothing else, so a file read
//!   from elsewhere in the repository fails here instead of on release day.
//! - Cargo compiles each archive alone. A crate that builds in the workspace
//!   only because a neighbour enabled a feature for it fails here too.

use std::path::Path;

use crate::metadata::{package_version, publishable};
use crate::prereq::{self, Check};
use crate::process::{cargo, repo_root, run_step};
use crate::Result;

const GUEST_TARGET: &str = "wasm32-wasip2";

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask check-packages".to_string());
    }
    // The crates compile everything, SDL included.
    prereq::require(&Check::ALL)?;
    let root = repo_root();
    let names: Vec<String> = publishable(&root)?
        .iter()
        .filter_map(|(_, package)| package["name"].as_str().map(str::to_string))
        .collect();

    // Both feature sets: the default one is what `cargo add` gives, and only
    // the other compiles the optional parts.
    pack(&root, "with default features", &names, &[])?;
    pack(&root, "with all features", &names, &["--all-features"])?;
    // What a Rust extension uses, for the target it is built for.
    let guest = ["bones-engine-wit", "bones-messages"].map(str::to_string);
    let features = ["--features", "bones-messages/guest"];
    pack(
        &root,
        "for an extension",
        &guest,
        &[&features[..], &["--target", GUEST_TARGET]].concat(),
    )?;
    check_contract_alone(&root)?;

    println!();
    println!(
        "{} crates compile from their archives in target/package/. Nothing was uploaded.",
        names.len()
    );
    Ok(())
}

/// Packs `names` and compiles each archive, resolving the others from the
/// archives of this same run.
fn pack(root: &Path, how: &str, names: &[String], extra: &[&str]) -> Result {
    // `--allow-dirty`: this is also for checking work before it is committed.
    let mut command = cargo(root, &["package", "--allow-dirty", "--quiet"]);
    for name in names {
        command.args(["-p", name]);
    }
    run_step(
        &format!("Compiling {} crates from their archives {how}", names.len()),
        command
            .args(extra)
            // Compiling is the whole check, so debug information is only disk space.
            .env("CARGO_PROFILE_DEV_DEBUG", "0"),
    )
}

/// `wit/` is meant to be used without the rest of the repository, so its
/// tests must pass in the unpacked archive as well.
fn check_contract_alone(root: &Path) -> Result {
    let version = package_version(root, "bones-engine-wit")?;
    let target = root.join("target");
    let unpacked = target.join(format!("package/bones-engine-wit-{version}"));
    run_step(
        "Testing bones-engine-wit in its unpacked archive",
        cargo(&unpacked, &["test", "--features", "generate"]).env("CARGO_TARGET_DIR", &target),
    )
}
