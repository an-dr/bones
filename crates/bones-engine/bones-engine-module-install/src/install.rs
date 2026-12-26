//! Installing an application and everything that follows: release checks,
//! staging, rollback, desktop registration, and autostart.
//!
//! [`Installation`] is the way in. The application fixes what is installed,
//! from where, and how it registers; nothing here needs a running engine.

mod checksum;
mod companion;
mod config;
mod download;
mod fetch;
#[cfg(feature = "download")]
mod https_fetch;
mod identity;
mod installation;
mod location;
mod manifest;
mod placement;
mod registration;
mod release_source;
mod rollback;
mod updater;

pub use companion::{Outcome as CompanionOutcome, Policy as CompanionPolicy};
pub use config::InstallConfig;
pub use fetch::Fetch;
#[cfg(feature = "download")]
pub use https_fetch::HttpsFetch;
pub use identity::AppIdentity;
pub use installation::Installation;
pub use registration::{
    is_autostart, is_registered, register, set_autostart, unregister, Integration, Locations,
};
pub use release_source::ReleaseSource;

use crate::folders::{current_version_dir, previous_version_dir};
#[cfg(test)]
use crate::versions::is_newer;
use checksum::verify_checksum;
use download::{download_asset_verified, fetch_manifest};
use location::{
    default_install_dir, is_installed_version_dir, is_version_folder, shared_or_exe_relative,
};
use manifest::{parse_manifest, Manifest};
#[cfg(test)]
use placement::remove_version_dir;
use placement::{copy_version_from_dir, extract_version, install_fresh};
#[cfg(test)]
use release_source::PLATFORM;

#[cfg(test)]
mod implementation_tests;
