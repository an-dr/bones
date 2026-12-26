//! Application installation, owned by one native module (ADR-054).
//!
//! Version semantics are shared with the launcher through bones-engine-lib-deployment.
//! Update operations are private implementation, invoked by module methods
//! and the `install/*` bus contract.

mod checksum;
mod companion;
mod download;
mod fetch;
#[cfg(feature = "download")]
mod https_fetch;
mod identity;
mod install;
mod install_config;
mod install_module;
mod installation;
mod manifest;
mod registration;
mod release_source;
mod rollback;
mod updater;

pub use companion::{Outcome as CompanionOutcome, Policy as CompanionPolicy};
pub use fetch::Fetch;
#[cfg(feature = "download")]
pub use https_fetch::HttpsFetch;
pub use identity::AppIdentity;
pub use install_config::InstallConfig;
pub use install_module::InstallModule;
pub use registration::{
    is_autostart, is_registered, register, set_autostart, unregister, Integration, Locations,
};
pub use release_source::ReleaseSource;

use bones_engine_lib_deployment::folders::{current_version_dir, previous_version_dir};
#[cfg(test)]
use bones_engine_lib_deployment::versions::is_newer;
use checksum::verify_checksum;
use download::{download_asset_verified, fetch_manifest};
#[cfg(test)]
use identity::host_identity;
#[cfg(test)]
use install::remove_version_dir;
use install::{copy_version_from_dir, extract_version, install_fresh};
use installation::{
    default_install_dir, is_installed_version_dir, is_version_folder, shared_or_exe_relative,
};
use manifest::{parse_manifest, Manifest};
#[cfg(test)]
use release_source::PLATFORM;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod implementation_tests;
