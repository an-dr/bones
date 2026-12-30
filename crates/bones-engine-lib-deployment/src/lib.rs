//! Ships a desktop application that upgrades itself (ADR-068).
//!
//! - An installation is one permanent launcher beside a folder per version.
//!   [`launcher`] starts the newest; [`folders`] and [`versions`] say which one
//!   that is.
//! - The `install` feature adds the half that writes those folders:
//!   placement, updates, rollback, and desktop registration, in `install`.
//! - The `download` feature adds HTTPS for release checks.
//!
//! The launcher needs the default features only, so it links no archive or
//! network code. Build it in a package and a Cargo command of its own: in one
//! command, Cargo compiles this crate once, with the application's features.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
// An enum that may gain variants is `#[non_exhaustive]`; a closed one says so with
// `#[expect(clippy::exhaustive_enums)]`.
#![warn(clippy::exhaustive_enums)]

/// The deployment library's crate version, matching `Cargo.toml`.
pub const DEPLOYMENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod folders;
#[cfg(feature = "install")]
pub mod install;
pub mod launcher;
pub mod versions;
