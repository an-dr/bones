//! `cargo xtask test`: builds every extension fixture the test suite needs,
//! then runs the gates and the whole test matrix. One command from a clean
//! clone to a release-green tree.
//!
//! This is where formatting, lints, and the optional-feature suite are
//! enforced, locally and in CI (.github/workflows/ci.yml): a gate that lives
//! only in a reviewer's habits is a gate that does not exist.

use std::path::Path;

use crate::prereq::{self, Check};
use crate::process::{cargo, read_output, repo_root, run_step};
use crate::standalone::run_in_standalone_crates;
use crate::{fixtures, lint, starters, Result};

pub fn run() -> Result {
    // The suite exercises everything, so it needs everything.
    prereq::require(&Check::ALL)?;
    let root = repo_root();

    fixtures::build(&root)?;
    lint::check(&root)?;

    // Both feature sets, because they exercise different code: the default
    // build exercises the usual composition, and --all-features is the only
    // thing that compiles and runs the optional wry web panels.
    run_step(
        "Running workspace tests (default features)",
        &mut cargo(&root, &["test", "--workspace"]),
    )?;
    run_step(
        "Running workspace tests (all features)",
        &mut cargo(&root, &["test", "--workspace", "--all-features"]),
    )?;
    check_kernel_without_wasm(&root)?;
    check_each_feature_alone(&root)?;
    run_in_standalone_crates(&root, "Running tests", &["test", "--all-features"])?;
    starters::check(&root)?;
    check_portable_libraries_wasm(&root)?;

    run_step(
        "Checking the documentation build",
        cargo(
            &root,
            &["doc", "--workspace", "--all-features", "--no-deps"],
        )
        .env("RUSTDOCFLAGS", "-D warnings"),
    )?;

    println!();
    println!("All gates and tests passed.");
    Ok(())
}

/// Extensions are opt-in (ADR-040), and only a build without them proves it.
///
/// The workspace runs above can unify `wasm` through the repository's
/// composition example, so they cannot catch a kernel that has quietly
/// started to need the extension host. This tests `bones-engine` alone, with
/// its own default features, and checks that wasmtime is not in its tree.
fn check_kernel_without_wasm(root: &Path) -> Result {
    run_step(
        "Testing bones-engine without the wasm feature",
        &mut cargo(root, &["test", "-p", "bones-engine"]),
    )?;
    println!("==> Checking that bones-engine links no WASM runtime without it...");
    let tree = read_output(&mut cargo(
        root,
        &["tree", "-p", "bones-engine", "--edges", "normal"],
    ))
    .ok_or("cargo tree -p bones-engine failed")?;
    if tree.lines().any(|line| line.contains("wasmtime ")) {
        return Err(
            "bones-engine depends on wasmtime without the wasm feature; \
             only that feature may bring it (ADR-040)"
                .to_string(),
        );
    }
    Ok(())
}

/// Compiles `bones-engine` with one feature at a time, because the builds
/// above turn on many at once and so hide a part that needs a feature it does
/// not name.
fn check_each_feature_alone(root: &Path) -> Result {
    for feature in features(&root.join("crates/bones-engine/Cargo.toml"))? {
        run_step(
            &format!("Checking bones-engine with only `{feature}`"),
            &mut cargo(
                root,
                &[
                    "clippy",
                    "-p",
                    "bones-engine",
                    "--no-default-features",
                    "--features",
                    &feature,
                    "--",
                    "-D",
                    "warnings",
                ],
            ),
        )?;
    }
    Ok(())
}

/// Portable libraries must compile cleanly to `wasm32-wasip2` without their
/// native default features (ADR-071).
fn check_portable_libraries_wasm(root: &Path) -> Result {
    run_step(
        "Checking bones-engine-lib-ai for wasm32-wasip2",
        &mut cargo(
            root,
            &[
                "clippy",
                "-p",
                "bones-engine-lib-ai",
                "--target",
                bones_engine::build::TARGET,
                "--no-default-features",
                "--features",
                "wasm",
                "--",
                "-D",
                "warnings",
            ],
        ),
    )
}

/// The names in a manifest's `[features]` table, `default` aside.
fn features(manifest: &Path) -> Result<Vec<String>> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|error| format!("reading {}: {error}", manifest.display()))?;
    let names: Vec<String> = text
        .lines()
        .skip_while(|line| line.trim() != "[features]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once(" = "))
        .map(|(name, _)| name.trim().to_string())
        .filter(|name| name != "default" && !name.starts_with('#'))
        .collect();
    if names.is_empty() {
        return Err(format!("{} names no features", manifest.display()));
    }
    Ok(names)
}
