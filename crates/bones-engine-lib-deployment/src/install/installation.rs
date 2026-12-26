use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::{
    companion, placement, rollback, updater, AppIdentity, CompanionOutcome, CompanionPolicy, Fetch,
    InstallConfig, Integration, Locations, ReleaseSource,
};

/// Serializes changes to an installation within this process.
static MUTATIONS: Mutex<()> = Mutex::new(());

/// One application's installation, and what may be done to it.
///
/// - Every operation blocks until it is done; a check or a stage lasts as long
///   as its download. Clones act on the same installation, so an application
///   runs them on a thread of its own.
/// - A failure is a message for the user or the log, never a panic.
#[derive(Clone)]
pub struct Installation {
    identity: AppIdentity,
    source: ReleaseSource,
    current_version: String,
    fetch: Arc<dyn Fetch + Send + Sync>,
    integration: Option<Integration<'static>>,
    locations: Option<Locations>,
}

impl From<InstallConfig> for Installation {
    fn from(config: InstallConfig) -> Self {
        Self::new(config)
    }
}

impl Installation {
    /// The installation `config` describes. Nothing is read or written yet.
    pub fn new(config: InstallConfig) -> Self {
        Self {
            identity: config.identity,
            source: config.source,
            current_version: config.current_version,
            fetch: config.fetch.unwrap_or_else(default_fetch),
            integration: config.integration,
            locations: Locations::for_current_user(),
        }
    }

    /// Overrides desktop locations, primarily for isolated integration tests.
    pub fn with_locations(mut self, locations: Option<Locations>) -> Self {
        self.locations = locations;
        self
    }

    /// The running application's version, as the configuration gave it.
    pub fn current_version(&self) -> &str {
        &self.current_version
    }

    /// Resolves this application's installation directory.
    pub fn install_dir(&self) -> Option<PathBuf> {
        super::default_install_dir(&self.identity)
    }

    /// Whether this process runs from an installed version folder, rather than
    /// as a development or portable build.
    pub fn is_running_installed(&self) -> bool {
        running_dir().is_some_and(|dir| super::is_installed_version_dir(&self.identity, &dir))
    }

    /// Reports the newest installed SemVer version, excluding its installation instance.
    pub fn installed_version(&self) -> Option<String> {
        let path = super::current_version_dir(&self.install_dir()?)?;
        crate::versions::parse_folder_name(path.file_name()?.to_str()?)
            .map(|version| version.to_string())
    }

    /// Resolves persistent application data beside an installed version tree.
    pub fn shared_path(&self, name: &str) -> Option<PathBuf> {
        super::shared_or_exe_relative(&self.identity, name)
    }

    /// The version of a newer release, or `None` when this one is up to date.
    pub fn check(&self) -> Result<Option<String>, String> {
        updater::check(self.fetch.as_ref(), &self.source, &self.current_version)
            .map(|manifest| manifest.map(|manifest| manifest.version))
    }

    /// Checks, then downloads a newer release into its own version folder,
    /// which the launcher starts next time. Returns its version, or `None`
    /// when there is none.
    pub fn stage(&self) -> Result<Option<String>, String> {
        let _mutation = lock()?;
        let fetch = self.fetch.as_ref();
        let Some(manifest) = updater::check(fetch, &self.source, &self.current_version)? else {
            return Ok(None);
        };
        updater::stage(fetch, &manifest, &self.required_dir()?)?;
        Ok(Some(manifest.version))
    }

    /// Installs the running build. Returns whether nothing was installed before.
    pub fn install(&self) -> Result<bool, String> {
        let _mutation = lock()?;
        let source_dir =
            running_dir().ok_or("could not resolve the running executable's directory")?;
        updater::install(&self.identity, &source_dir, &self.current_version)
    }

    /// Refreshes the launcher from this running version's payload, when
    /// installed. Returns whether it replaced the launcher.
    pub fn refresh_launcher(&self) -> Result<bool, String> {
        let _mutation = lock()?;
        placement::refresh_launcher_from_running_exe(&self.identity)
    }

    /// Removes the newest version only when a previous version is available.
    ///
    /// Run recovery from the previous version via the launcher's `--previous`.
    /// Returns a message for the user that says what it did.
    pub fn rollback(&self) -> Result<String, String> {
        let _mutation = lock()?;
        rollback::rollback(&self.required_dir()?)
    }

    /// Installs a trusted companion payload; never accepts an identity from a guest.
    /// `None` for `expected_sha256` installs the archive without verifying it.
    pub fn install_companion(
        &self,
        identity: &AppIdentity,
        archive: &Path,
        version: &str,
        expected_sha256: Option<&str>,
        policy: CompanionPolicy,
    ) -> Result<CompanionOutcome, String> {
        let _mutation = lock()?;
        companion::install_companion(identity, archive, version, expected_sha256, policy)
    }

    /// Removes registration, autostart, and the installed tree from a process
    /// running outside that tree. The running installed application cannot
    /// remove its own executable on Windows. Returns whether there was one.
    pub fn uninstall(&self) -> Result<bool, String> {
        let _mutation = lock()?;
        let dir = self.required_dir()?;
        if std::env::current_exe()
            .ok()
            .and_then(|path| path.canonicalize().ok())
            .zip(dir.canonicalize().ok())
            .is_some_and(|(running, installed)| running.starts_with(installed))
        {
            return Err("uninstall must run outside the installation".into());
        }
        if dir.exists() && !dir.join(self.identity.launcher_exe()).is_file() {
            return Err(format!(
                "{} is not an installation of this application",
                dir.display()
            ));
        }
        if self.integration.is_some() {
            let (integration, locations) = self.registration()?;
            super::set_autostart(integration, locations, None)?;
            super::unregister(integration, locations)?;
        }
        if !dir.exists() {
            return Ok(false);
        }
        std::fs::remove_dir_all(&dir)
            .map_err(|error| format!("could not remove {}: {error}", dir.display()))?;
        Ok(true)
    }

    /// Registers the application with the desktop.
    pub fn register(&self) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        if !integration.executable.is_file() {
            return Err(format!(
                "{} is not installed at {}",
                integration.name,
                integration.executable.display()
            ));
        }
        super::register(integration, locations)
    }

    /// Removes the application's desktop registration.
    pub fn unregister(&self) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        super::unregister(integration, locations)
    }

    /// Reports whether the registration is present and current.
    pub fn is_registered(&self) -> Result<bool, String> {
        let (integration, locations) = self.registration()?;
        Ok(super::is_registered(integration, locations))
    }

    /// Starts this application with the user's session, passing it `args`;
    /// `None` removes that entry.
    pub fn set_autostart(&self, args: Option<&[&str]>) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        super::set_autostart(integration, locations, args)
    }

    /// Reports whether this application starts with the user's session.
    pub fn is_autostart(&self) -> Result<bool, String> {
        let (integration, locations) = self.registration()?;
        Ok(super::is_autostart(integration, locations))
    }

    fn required_dir(&self) -> Result<PathBuf, String> {
        self.install_dir()
            .ok_or_else(|| "could not resolve the install directory".into())
    }

    fn registration(&self) -> Result<(&Integration<'static>, &Locations), String> {
        let integration = self
            .integration
            .as_ref()
            .ok_or("desktop integration was not configured")?;
        let locations = self
            .locations
            .as_ref()
            .ok_or("desktop locations are not available")?;
        Ok((integration, locations))
    }
}

fn lock() -> Result<std::sync::MutexGuard<'static, ()>, String> {
    MUTATIONS.lock().map_err(|error| error.to_string())
}

fn default_fetch() -> Arc<dyn Fetch + Send + Sync> {
    #[cfg(feature = "download")]
    return Arc::new(super::HttpsFetch);
    #[cfg(not(feature = "download"))]
    return Arc::new(super::fetch::UnavailableFetch);
}

fn running_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests;
