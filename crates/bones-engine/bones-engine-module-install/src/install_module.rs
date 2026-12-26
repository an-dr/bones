use std::path::{Path, PathBuf};
use std::sync::Arc;

// Serializes installation mutations across module instances in this process.
static MUTATIONS: std::sync::Mutex<()> = std::sync::Mutex::new(());

use crate::{updater, AppIdentity, Fetch, ReleaseSource};
use bones_engine_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine_messages::install::{Action, Outcome, Request, Result as InstallResult, ENDPOINT};
use bones_engine_messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::{InstallConfig, Integration, Locations};

/// `install/request` in, `install/result` out.
///
/// - Check, stage, and install each run on a thread of their own: a
///   download has no bound tight enough to wait for in a frame.
/// - Last-applied answers at once, from what the module recorded when the
///   application started.
pub struct InstallModule {
    source: Arc<ReleaseSource>,
    current_version: Arc<str>,
    fetch: Arc<dyn Fetch + Send + Sync>,
    identity: AppIdentity,
    integration: Option<Integration<'static>>,
    locations: Option<Locations>,
    bus: Option<Bus>,
    registry: Option<Registry>,
    /// The version recorded before this run, once [`Self::record_version`]
    /// has run: `Some(None)` for a first run or a run outside an install.
    previous: Option<Option<String>>,
}

impl InstallModule {
    /// Uses the application's explicitly supplied installation identity and source.
    pub fn new(config: InstallConfig) -> Self {
        Self {
            source: Arc::new(config.source),
            current_version: config.current_version.into(),
            fetch: config.fetch.unwrap_or_else(default_fetch),
            identity: config.identity,
            integration: config.integration,
            locations: Locations::for_current_user(),
            bus: None,
            registry: None,
            previous: None,
        }
    }

    /// Overrides desktop locations, primarily for isolated integration tests.
    pub fn with_locations(mut self, locations: Option<Locations>) -> Self {
        self.locations = locations;
        self
    }

    /// Registers the composition-fixed application with the desktop.
    pub fn register(&self) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        if !integration.executable.is_file() {
            return Err(format!(
                "{} is not installed at {}",
                integration.name,
                integration.executable.display()
            ));
        }
        crate::register(integration, locations)
    }

    /// Removes the composition-fixed application's desktop registration.
    pub fn unregister(&self) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        crate::unregister(integration, locations)
    }

    /// Reports whether the composition-fixed registration is current.
    pub fn is_registered(&self) -> Result<bool, String> {
        let (integration, locations) = self.registration()?;
        Ok(crate::is_registered(integration, locations))
    }

    /// Starts this application with the user's session, or removes that entry.
    pub fn set_autostart(&self, args: Option<&[&str]>) -> Result<(), String> {
        let (integration, locations) = self.registration()?;
        crate::set_autostart(integration, locations, args)
    }

    /// Reports whether this application starts with the user's session.
    pub fn is_autostart(&self) -> Result<bool, String> {
        let (integration, locations) = self.registration()?;
        Ok(crate::is_autostart(integration, locations))
    }

    /// Removes registration, autostart, and the installed tree from a process
    /// running outside that tree. The running installed application cannot
    /// remove its own executable on Windows.
    pub fn uninstall(&self) -> Result<bool, String> {
        let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
        let dir = self
            .install_dir()
            .ok_or("could not resolve the install directory")?;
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
        if let Some(integration) = &self.integration {
            let locations = self
                .locations
                .as_ref()
                .ok_or("desktop locations are not available")?;
            crate::set_autostart(integration, locations, None)?;
            crate::unregister(integration, locations)?;
        }
        if !dir.exists() {
            return Ok(false);
        }
        std::fs::remove_dir_all(&dir)
            .map_err(|error| format!("could not remove {}: {error}", dir.display()))?;
        Ok(true)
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

    /// Installs the running build through this module's update implementation.
    pub fn install(&self) -> Result<bool, String> {
        install(&self.identity, &self.current_version)
    }

    /// Resolves this application's installation directory.
    pub fn install_dir(&self) -> Option<PathBuf> {
        crate::default_install_dir(&self.identity)
    }

    /// Reports the newest installed SemVer version, excluding its installation instance.
    pub fn installed_version(&self) -> Option<String> {
        let path = crate::current_version_dir(&self.install_dir()?)?;
        bones_engine_lib_deployment::versions::parse_folder_name(path.file_name()?.to_str()?)
            .map(|version| version.to_string())
    }

    /// Resolves persistent application data beside an installed version tree.
    pub fn shared_path(&self, name: &str) -> Option<PathBuf> {
        crate::shared_or_exe_relative(&self.identity, name)
    }

    /// Refreshes the launcher from this running version's payload, when installed.
    pub fn refresh_launcher(&self) -> Result<bool, String> {
        let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
        crate::placement::refresh_launcher_from_running_exe(&self.identity)
    }

    /// Removes the newest version only when a previous version is available.
    ///
    /// Run recovery from the previous version via the launcher's `--previous`.
    pub fn rollback(&self) -> Result<String, String> {
        let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
        let dir = self
            .install_dir()
            .ok_or("could not resolve the install directory")?;
        crate::rollback::rollback(&dir)
    }

    /// Installs a trusted companion payload; never accepts an identity from a guest.
    pub fn install_companion(
        &self,
        identity: &AppIdentity,
        archive: &Path,
        version: &str,
        expected_sha256: Option<&str>,
        policy: crate::CompanionPolicy,
    ) -> Result<crate::CompanionOutcome, String> {
        let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
        crate::companion::install_companion(identity, archive, version, expected_sha256, policy)
    }

    /// Reads the version saved by the previous run and saves this one, once
    /// per run.
    ///
    /// - Runs on the first frame or the first last-applied request, not in
    ///   `init`: the kernel infrastructure's persistence registers after the modules do, so
    ///   it cannot answer during `init`.
    /// - Only for a run from an installed version folder. A development build
    ///   was never "updated" by this mechanism, and recording its version
    ///   would make the next installed run claim it had been.
    fn record_version(&mut self) {
        if self.previous.is_some() {
            return;
        }
        if !running_dir().is_some_and(|dir| crate::is_installed_version_dir(&self.identity, &dir)) {
            self.previous = Some(None);
            return;
        }
        let saved = self
            .registry
            .as_ref()
            .and_then(|registry| {
                registry
                    .call(ENDPOINT, PERSISTENCE, &[])
                    .ok()
                    .filter(|bytes| !bytes.is_empty())
                    .or_else(|| {
                        registry
                            .call("upgrader", PERSISTENCE, &[])
                            .ok()
                            .filter(|bytes| !bytes.is_empty())
                    })
            })
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: Save::TOPIC.into(),
                sender: ENDPOINT.into(),
                correlation: None,
                payload: Save {
                    bytes: self.current_version.as_bytes(),
                }
                .encode(),
            });
        }
        self.previous = Some(saved);
    }

    fn start(&mut self, request: Request) {
        let Some(bus) = self.bus.clone() else { return };
        if request.action == Action::LastApplied {
            self.record_version();
            let previous = self.previous.clone().flatten();
            publish(
                &bus,
                request.request_id,
                Outcome::LastApplied {
                    previous: previous.as_deref(),
                    current: &self.current_version,
                },
            );
            return;
        }
        let source = Arc::clone(&self.source);
        let current = Arc::clone(&self.current_version);
        let fetch = Arc::clone(&self.fetch);
        let identity = self.identity;
        let integration = self.integration.clone();
        let locations = self.locations.clone();
        std::thread::spawn(move || {
            let fetch = fetch.as_ref();
            match request.action {
                Action::Check => match updater::check(fetch, &source, &current) {
                    Ok(Some(manifest)) => publish(
                        &bus,
                        request.request_id,
                        Outcome::Available {
                            version: &manifest.version,
                        },
                    ),
                    Ok(None) => publish(&bus, request.request_id, Outcome::UpToDate),
                    Err(reason) => fail(&bus, request.request_id, &reason),
                },
                Action::Stage => match stage(fetch, &source, &current, &identity) {
                    Ok(Some(version)) => publish(
                        &bus,
                        request.request_id,
                        Outcome::Staged { version: &version },
                    ),
                    Ok(None) => publish(&bus, request.request_id, Outcome::UpToDate),
                    Err(reason) => fail(&bus, request.request_id, &reason),
                },
                Action::Install => match install(&identity, &current) {
                    Ok(fresh) => publish(&bus, request.request_id, Outcome::Installed { fresh }),
                    Err(reason) => fail(&bus, request.request_id, &reason),
                },
                Action::LastApplied => {}
                Action::Register | Action::Unregister | Action::RegistrationStatus => {
                    let result = integration
                        .as_ref()
                        .ok_or_else(|| "desktop integration was not configured".to_string())
                        .and_then(|integration| {
                            let locations = locations
                                .as_ref()
                                .ok_or_else(|| "desktop locations are not available".to_string())?;
                            match request.action {
                                Action::Register => {
                                    if !integration.executable.is_file() {
                                        Err(format!(
                                            "{} is not installed at {}",
                                            integration.name,
                                            integration.executable.display()
                                        ))
                                    } else {
                                        crate::register(integration, locations)
                                            .map(|()| crate::is_registered(integration, locations))
                                    }
                                }
                                Action::Unregister => crate::unregister(integration, locations)
                                    .map(|()| crate::is_registered(integration, locations)),
                                Action::RegistrationStatus => {
                                    Ok(crate::is_registered(integration, locations))
                                }
                                _ => unreachable!(),
                            }
                        });
                    match result {
                        Ok(registered) => {
                            publish(&bus, request.request_id, Outcome::Registered { registered })
                        }
                        Err(reason) => fail(&bus, request.request_id, &reason),
                    }
                }
            }
        });
    }
}

fn default_fetch() -> Arc<dyn Fetch + Send + Sync> {
    #[cfg(feature = "download")]
    return Arc::new(crate::HttpsFetch);
    #[cfg(not(feature = "download"))]
    return Arc::new(crate::fetch::UnavailableFetch);
}

/// Checks, then stages a newer release. `Ok(None)` when there is none.
fn stage(
    fetch: &dyn Fetch,
    source: &ReleaseSource,
    current: &str,
    identity: &AppIdentity,
) -> Result<Option<String>, String> {
    let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
    let Some(manifest) = updater::check(fetch, source, current)? else {
        return Ok(None);
    };
    let install_dir = crate::default_install_dir(identity)
        .ok_or_else(|| String::from("could not resolve the install directory"))?;
    updater::stage(fetch, &manifest, &install_dir)?;
    Ok(Some(manifest.version))
}

fn install(identity: &AppIdentity, current: &str) -> Result<bool, String> {
    let _mutation = MUTATIONS.lock().map_err(|error| error.to_string())?;
    let source_dir = running_dir()
        .ok_or_else(|| String::from("could not resolve the running executable's directory"))?;
    updater::install(identity, &source_dir, current)
}

fn running_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

fn publish(bus: &Bus, request_id: u32, outcome: Outcome) {
    let result = InstallResult {
        request_id,
        outcome,
    };
    let payload = result.try_encode().unwrap_or_else(|| {
        InstallResult {
            request_id,
            outcome: Outcome::Failed {
                reason: "the result was too large to send",
            },
        }
        .encode()
    });
    bus.publish(Envelope {
        topic: InstallResult::TOPIC.into(),
        sender: ENDPOINT.into(),
        correlation: Some(u64::from(request_id)),
        payload,
    });
}

fn fail(bus: &Bus, request_id: u32, reason: &str) {
    publish(bus, request_id, Outcome::Failed { reason });
}

impl Handler for InstallModule {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic != Request::TOPIC {
            return;
        }
        if let Ok(request) = Request::decode(&envelope.payload) {
            self.start(request);
        }
    }
}

impl Module for InstallModule {
    fn name(&self) -> &str {
        ENDPOINT
    }

    fn init(&mut self, context: &mut ModuleContext) -> Result<(), String> {
        context.subscribe(Request::TOPIC);
        self.bus = context.get_service::<Bus>().cloned();
        self.registry = context.get_service::<Registry>().cloned();
        if self.bus.is_none() {
            return Err("no Bus service available".into());
        }
        Ok(())
    }

    fn render(&mut self) {
        self.record_version();
    }
}
