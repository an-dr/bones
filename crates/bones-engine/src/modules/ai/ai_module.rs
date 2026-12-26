use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine_lib_ai::{Response, Setup};
use bones_engine_messages::ai::{Request, ENDPOINT};
use bones_engine_messages::{DecodeMessage, Message};

use crate::modules::ai::worker::{self, Job};
use crate::modules::ai::Workspace;

/// Requests that may wait while one runs. A caller past it is told so.
const QUEUE: usize = 64;

/// `ai/request` in, `ai/result` out.
pub struct AiModule {
    setup: Setup,
    workspace: Workspace,
    running: Option<(Bus, SyncSender<Job>)>,
}

impl AiModule {
    /// Offers the plugins of `setup`. Its workspace, if it has one, is
    /// replaced by that of [`workspace`](Self::workspace).
    pub fn new(setup: Setup) -> Self {
        Self {
            setup,
            workspace: Workspace::default(),
            running: None,
        }
    }

    /// The handle to keep for choosing the workspace, before or while the
    /// module runs.
    pub fn workspace(&self) -> Workspace {
        self.workspace.clone()
    }
}

impl Handler for AiModule {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic != Request::TOPIC {
            return;
        }
        let Some((bus, jobs)) = &self.running else {
            return;
        };
        // A payload that does not decode may have no id to answer; the guest
        // host logs one as it is published.
        let Ok(request) = Request::decode(&envelope.payload) else {
            return;
        };
        let job = Job {
            requester: envelope.sender.to_string(),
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
        worker::answer(bus, &envelope.sender, request.request_id, &response);
    }
}

impl Module for AiModule {
    fn name(&self) -> &str {
        ENDPOINT
    }

    fn init(&mut self, context: &mut ModuleContext) -> Result<(), String> {
        context.subscribe(Request::TOPIC);
        let bus = context
            .get_service::<Bus>()
            .cloned()
            .ok_or("no Bus service available")?;
        let (sender, jobs) = sync_channel(QUEUE);
        let (setup, workspace) = (self.setup.clone(), self.workspace.clone());
        let worker_bus = bus.clone();
        std::thread::Builder::new()
            .name("bones-ai".into())
            .spawn(move || worker::run(jobs, setup, workspace, worker_bus))
            .map_err(|error| format!("the ai worker could not start: {error}"))?;
        self.running = Some((bus, sender));
        Ok(())
    }

    fn shutdown(&mut self) {
        self.running = None;
    }
}
