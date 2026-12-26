//! An application's [`Installation`] on the bus: `install/request` in,
//! `install/result` out. The operations themselves are
//! `bones-engine-lib-deployment` (ADR-068).

mod install_module;

pub use bones_engine_lib_deployment::install::*;
pub use install_module::InstallModule;

#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod tests;
