use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};

use crate::infra::bus::{Bridge, BridgeContext, BridgeModule, BridgePublisher};
use bones_engine_lib_ai::{Response, Setup};
use bones_engine_messages::ai::{Request, Result as AiResult, ENDPOINT};
use bones_engine_messages::{DecodeMessage, Message};

use crate::modules::bridge_ai::worker::{self, Job};
use crate::modules::bridge_ai::Workspace;

/// Requests that may wait while one runs. A caller past it is told so.
const QUEUE: usize = 64;

/// `ai/request` in, `ai/result` out — bridged onto the kernel bus through
/// [`Bridge`] (ADR-069, ADR-071).
pub type AiModule = Bridge<AiBridge>;

/// Inner [`BridgeModule`] state for [`AiModule`].
pub struct AiBridge {
    setup: Setup,
    workspace: Workspace,
    running: Option<(BridgePublisher, SyncSender<Job>)>,
}

impl AiModule {
    /// Offers the plugins of `setup`. Its workspace, if it has one, is
    /// replaced by that of [`workspace`](Self::workspace).
    pub fn new(setup: Setup) -> Self {
        Bridge::wrap(AiBridge {
            setup,
            workspace: Workspace::default(),
            running: None,
        })
    }

    /// The handle to keep for choosing the workspace, before or while the
    /// module runs.
    pub fn workspace(&self) -> Workspace {
        self.inner().workspace.clone()
    }
}

impl BridgeModule for AiBridge {
    const CAPABILITY: &'static str = ENDPOINT;
    const REQUEST_TOPIC: &'static str = Request::TOPIC;
    const RESULT_TOPIC: &'static str = AiResult::TOPIC;

    fn init(&mut self, ctx: BridgeContext) -> Result<(), String> {
        let publisher = ctx.publisher().clone();
        let (sender, jobs) = sync_channel(QUEUE);
        let (setup, workspace) = (self.setup.clone(), self.workspace.clone());
        let worker_publisher = publisher.clone();
        std::thread::Builder::new()
            .name("bones-ai".into())
            .spawn(move || worker::run(jobs, setup, workspace, worker_publisher))
            .map_err(|error| format!("the ai worker could not start: {error}"))?;
        self.running = Some((publisher, sender));
        Ok(())
    }

    fn handle_request(&mut self, sender: &str, payload: &[u8]) {
        let Some((publisher, jobs)) = &self.running else {
            return;
        };
        // A payload that does not decode may have no id to answer; the guest
        // host logs one as it is published.
        let Ok(request) = Request::decode(payload) else {
            return;
        };
        let job = Job {
            requester: sender.to_string(),
            request_id: request.request_id,
            request: request.request.to_string(),
        };
        let problem = match jobs.try_send(job) {
            Ok(()) => return,
            Err(TrySendError::Full(_)) => {
                format!("{QUEUE} requests are waiting; ask again after one is answered")
            }
            Err(TrySendError::Disconnected(_)) => {
                "the ai worker has stopped; restart the application".to_string()
            }
        };
        let response = Response::Error(problem);
        worker::answer(publisher, sender, request.request_id, &response);
    }

    fn shutdown(&mut self) {
        self.running = None;
    }
}
