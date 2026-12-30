use crate::infra::bus::{Bridge, BridgeContext, BridgeModule, BridgePersistence, BridgePublisher};
use bones_engine_messages::deployment::{
    Action, Outcome, Request, Result as DeploymentResult, ENDPOINT,
};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use bones_engine_lib_deployment::install::Installation;

/// Former endpoint names checked when carrying over a user's saved version.
const LEGACY_ENDPOINTS: &[&str] = &["install", "upgrader"];

/// `deployment/request` in, `deployment/result` out, for the one
/// [`Installation`] the composition fixes — bridged onto the kernel bus
/// through [`Bridge`] (ADR-068, ADR-071).
pub type DeploymentModule = Bridge<DeploymentBridge>;

/// Inner [`BridgeModule`] state for [`DeploymentModule`].
///
/// - Each request runs on a thread of its own: a download has no bound tight
///   enough to wait for in a frame.
/// - Last-applied answers at once, from what the module recorded when the
///   application started.
pub struct DeploymentBridge {
    installation: Installation,
    publisher: Option<BridgePublisher>,
    persistence: Option<BridgePersistence>,
    /// The version recorded before this run, once [`Self::record_version`]
    /// has run: `Some(None)` for a first run or a run outside an install.
    previous: Option<Option<String>>,
}

impl DeploymentModule {
    /// Serves the installation an application configured.
    pub fn new(installation: impl Into<Installation>) -> Self {
        Bridge::wrap(DeploymentBridge {
            installation: installation.into(),
            publisher: None,
            persistence: None,
            previous: None,
        })
    }
}

impl DeploymentBridge {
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
            .persistence
            .as_ref()
            .and_then(|persistence| persistence.load(LEGACY_ENDPOINTS))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        if let Some(persistence) = &self.persistence {
            persistence.save(self.installation.current_version().as_bytes());
        }
        self.previous = Some(saved);
    }

    fn start(&mut self, request: Request) {
        let Some(publisher) = self.publisher.clone() else {
            return;
        };
        if request.action == Action::LastApplied {
            self.record_version();
            let previous = self.previous.clone().flatten();
            publish(
                &publisher,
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
            if let Err(reason) = perform(&installation, &publisher, &request) {
                publish(
                    &publisher,
                    request.request_id,
                    Outcome::Failed { reason: &reason },
                );
            }
        });
    }
}

impl BridgeModule for DeploymentBridge {
    const CAPABILITY: &'static str = ENDPOINT;
    const REQUEST_TOPIC: &'static str = Request::TOPIC;
    const RESULT_TOPIC: &'static str = DeploymentResult::TOPIC;

    fn init(&mut self, ctx: BridgeContext) -> Result<(), String> {
        self.publisher = Some(ctx.publisher().clone());
        self.persistence = Some(ctx.persistence().clone());
        Ok(())
    }

    fn handle_request(&mut self, _sender: &str, payload: &[u8]) {
        if let Ok(request) = Request::decode(payload) {
            self.start(request);
        }
    }

    fn on_first_frame(&mut self) {
        self.record_version();
    }
}

/// Carries out one request and publishes its result; a failure is left to the
/// caller to publish.
fn perform(
    installation: &Installation,
    publisher: &BridgePublisher,
    request: &Request,
) -> Result<(), String> {
    let answer = |outcome: Outcome| publish(publisher, request.request_id, outcome);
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
        _ => return Err("deployment does not know this action".into()),
    }
    Ok(())
}

fn publish(publisher: &BridgePublisher, request_id: u32, outcome: Outcome) {
    let result = DeploymentResult {
        request_id,
        outcome,
    };
    let payload = result.try_encode().unwrap_or_else(|| {
        DeploymentResult {
            request_id,
            outcome: Outcome::Failed {
                reason: "the result was too large to send",
            },
        }
        .encode()
    });
    publisher.publish(payload);
}
