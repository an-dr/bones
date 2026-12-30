//! An application's [`Installation`] on the bus: `deployment/request` in,
//! `deployment/result` out. The operations themselves are
//! `bones-engine-lib-deployment` (ADR-068, ADR-071).

mod deployment_module;

pub use deployment_module::DeploymentModule;

// By name, so the library can grow without changing the engine's API.
#[cfg(feature = "deployment-download")]
pub use bones_engine_lib_deployment::install::HttpsFetch;
pub use bones_engine_lib_deployment::install::{
    is_autostart, is_registered, register, set_autostart, unregister, AppIdentity,
    CompanionOutcome, CompanionPolicy, Fetch, InstallConfig, Installation, Integration, Locations,
    ReleaseSource,
};

#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod tests;
