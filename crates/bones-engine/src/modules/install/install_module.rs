use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine_messages::install::{Action, Outcome, Request, Result as InstallResult, ENDPOINT};
use bones_engine_messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::modules::install::Installation;

/// `install/request` in, `install/result` out, for the one [`Installation`]
/// the composition fixes.
///
/// - Each request runs on a thread of its own: a download has no bound tight
///   enough to wait for in a frame.
/// - Last-applied answers at once, from what the module recorded when the
///   application started.
pub struct InstallModule {
    installation: Installation,
    bus: Option<Bus>,
    registry: Option<Registry>,
    /// The version recorded before this run, once [`Self::record_version`]
    /// has run: `Some(None)` for a first run or a run outside an install.
    previous: Option<Option<String>>,
}

impl InstallModule {
    /// Serves the installation an application configured.
    pub fn new(installation: impl Into<Installation>) -> Self {
        Self {
            installation: installation.into(),
            bus: None,
            registry: None,
            previous: None,
        }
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
        if !self.installation.is_running_installed() {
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
                    bytes: self.installation.current_version().as_bytes(),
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
                    current: self.installation.current_version(),
                },
            );
            return;
        }
        let installation = self.installation.clone();
        std::thread::spawn(move || {
            if let Err(reason) = perform(&installation, &bus, &request) {
                publish(
                    &bus,
                    request.request_id,
                    Outcome::Failed { reason: &reason },
                );
            }
        });
    }
}

/// Carries out one request and publishes its result; a failure is left to the
/// caller to publish.
fn perform(installation: &Installation, bus: &Bus, request: &Request) -> Result<(), String> {
    let answer = |outcome: Outcome| publish(bus, request.request_id, outcome);
    match request.action {
        Action::Check => match installation.check()? {
            Some(version) => answer(Outcome::Available { version: &version }),
            None => answer(Outcome::UpToDate),
        },
        Action::Stage => match installation.stage()? {
            Some(version) => answer(Outcome::Staged { version: &version }),
            None => answer(Outcome::UpToDate),
        },
        Action::Install => answer(Outcome::Installed {
            fresh: installation.install()?,
        }),
        Action::Register | Action::Unregister | Action::RegistrationStatus => {
            match request.action {
                Action::Register => installation.register()?,
                Action::Unregister => installation.unregister()?,
                _ => {}
            }
            answer(Outcome::Registered {
                registered: installation.is_registered()?,
            });
        }
        // Answered on the frame thread, which owns what was recorded.
        Action::LastApplied => {}
    }
    Ok(())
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
