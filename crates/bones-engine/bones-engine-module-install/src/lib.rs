//! An application's [`Installation`] on the bus: `install/request` in,
//! `install/result` out. The operations themselves are in `install`, which
//! needs no kernel (ADR-068).

mod install;
mod install_module;

use bones_engine_lib_deployment::{folders, versions};
pub use install::*;
pub use install_module::InstallModule;

#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod tests;
