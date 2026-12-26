//! Ships a desktop application that upgrades itself (ADR-068).
//!
//! An installation is one permanent launcher beside a folder per version.
//! [`launcher`] starts the newest; [`folders`] and [`versions`] say which one
//! that is.

#![warn(missing_docs)]

pub mod folders;
pub mod launcher;
pub mod versions;
