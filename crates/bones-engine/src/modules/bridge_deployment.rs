//! An application's [`Installation`] on the bus: `deployment/request` in,
//! `deployment/result` out. The operations themselves are
//! `bones-engine-lib-deployment` (ADR-068, ADR-071).

mod deployment_module;

pub use bones_engine_lib_deployment::install::*;
pub use deployment_module::DeploymentModule;

#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod tests;
