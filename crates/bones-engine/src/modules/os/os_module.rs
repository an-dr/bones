use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use crate::modules::os::{OsBackend, SystemOsBackend};
use bones_engine_messages::os::{
    ClipboardAction, ClipboardRequest, DialogAction, DialogRequest, FetchAction, FetchRequest,
    OpenAction, OpenRequest, Reply, Result as OsResult, ENDPOINT,
};
use bones_engine_messages::{DecodeError, DecodeMessage, EncodeMessage, Message};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::thread;

/// Maximum simultaneously admitted OS operations, with no waiting queue.
pub const MAX_IN_FLIGHT: usize = 16;

// Private admission state, only constructed and used by OsModule.
#[derive(Default)]
struct WorkState {
    active: usize,
    closed: bool,
}

pub struct OsModule {
    bus: Option<Bus>,
    backend: Arc<dyn OsBackend>,
    work: Arc<Mutex<WorkState>>,
}

impl OsModule {
    /// Serves requests with `backend`, at most 16 at a time.
    pub fn new(backend: Arc<dyn OsBackend>) -> Self {
        Self {
            bus: None,
            backend,
            work: Arc::default(),
        }
    }

    /// Runs one request off the bus thread and answers when it finishes.
    fn start(&self, requester: &str, request_id: u32, work: Work, value: String) {
        let Some(bus) = self.bus.clone() else { return };
        {
            let mut state = self.work.lock().unwrap();
            if state.closed {
                return;
            }
            if state.active == MAX_IN_FLIGHT {
                publish(&bus, requester, request_id, Err(format!(
                    "OS request from '{requester}' refused: {MAX_IN_FLIGHT} operations are active; wait for a completion before retrying"
                )));
                return;
            }
            state.active += 1;
        }
        let backend = self.backend.clone();
        let state = self.work.clone();
        let caller = requester.to_string();
        let worker_bus = bus.clone();
        let spawned = thread::Builder::new()
            .name("bones-os".into())
            .spawn(move || {
                let outcome =
                    catch_unwind(AssertUnwindSafe(|| execute(backend.as_ref(), work, &value)))
                        .unwrap_or_else(|_| {
                            Err(format!(
                        "OS backend panicked for '{caller}'; fix the host backend before retrying"
                    ))
                        });
                let mut state = state.lock().unwrap();
                state.active -= 1;
                // Synchronize completion with shutdown so a closed module cannot
                // enqueue a late reply.
                if !state.closed {
                    publish(&worker_bus, &caller, request_id, outcome);
                }
            });
        if let Err(error) = spawned {
            let mut state = self.work.lock().unwrap();
            state.active -= 1;
            if !state.closed {
                publish(&bus, requester, request_id, Err(format!(
                    "OS worker for '{requester}' could not start: {error}; free host resources before retrying"
                )));
            }
        }
    }
}

impl Default for OsModule {
    fn default() -> Self {
        Self::new(Arc::new(SystemOsBackend))
    }
}

impl Handler for OsModule {
    fn handle(&mut self, envelope: &Envelope) {
        if let Ok(Some((request_id, work, value))) = read(envelope) {
            self.start(&envelope.sender, request_id, work, value.to_string());
        }
    }
}

impl Module for OsModule {
    fn name(&self) -> &str {
        ENDPOINT
    }

    fn begin_shutdown(&mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        self.work.lock().unwrap().closed = true;
    }

    fn init(&mut self, context: &mut ModuleContext) -> Result<(), String> {
        for topic in [
            ClipboardRequest::TOPIC,
            OpenRequest::TOPIC,
            DialogRequest::TOPIC,
            FetchRequest::TOPIC,
        ] {
            context.subscribe(topic);
        }
        self.bus = context.get_service::<Bus>().cloned();
        self.bus
            .as_ref()
            .map(|_| ())
            .ok_or_else(|| "no Bus service available".into())
    }
}

impl Drop for OsModule {
    fn drop(&mut self) {
        self.work.lock().unwrap().closed = true;
    }
}

/// Both wire contracts describe the same completion; sender remains the OS module.
fn publish(bus: &Bus, requester: &str, request_id: u32, outcome: Result<Option<String>, String>) {
    let (accepted, value, error) = match outcome {
        Ok(Some(value)) => (true, value, String::new()),
        Ok(None) => (false, String::new(), String::new()),
        Err(error) => (false, String::new(), error),
    };
    let result = OsResult {
        request_id,
        accepted,
        value: &value,
        error: &error,
    };
    let reply = Reply {
        requester,
        request_id,
        accepted,
        value: &value,
        error: &error,
    };
    for (topic, payload) in [
        (Reply::TOPIC, reply.encode()),
        (OsResult::TOPIC, result.encode()),
    ] {
        bus.publish(Envelope {
            topic: topic.into(),
            sender: ENDPOINT.into(),
            payload,
        });
    }
}

/// The action of a request, whichever topic it came on.
#[derive(Clone, Copy)]
enum Work {
    Clipboard(ClipboardAction),
    Open(OpenAction),
    Dialog(DialogAction),
    Fetch(FetchAction),
}

/// The id, the action, and the value of a request; `None` on another topic.
fn read(envelope: &Envelope) -> Result<Option<(u32, Work, &str)>, DecodeError> {
    let payload = &envelope.payload;
    Ok(Some(match envelope.topic.as_str() {
        ClipboardRequest::TOPIC => ClipboardRequest::decode(payload)
            .map(|asked| (asked.request_id, Work::Clipboard(asked.action), asked.value))?,
        OpenRequest::TOPIC => OpenRequest::decode(payload)
            .map(|asked| (asked.request_id, Work::Open(asked.action), asked.value))?,
        DialogRequest::TOPIC => DialogRequest::decode(payload)
            .map(|asked| (asked.request_id, Work::Dialog(asked.action), asked.value))?,
        FetchRequest::TOPIC => FetchRequest::decode(payload)
            .map(|asked| (asked.request_id, Work::Fetch(asked.action), asked.value))?,
        _ => return Ok(None),
    }))
}

/// Dispatches one action to the backend.
///
/// `Ok(None)` is the "nothing, and nothing wrong" answer: a cancelled dialog
/// or a URL holding nothing. Actions with no result of their own answer with
/// an empty string so the caller still learns they completed.
fn execute(backend: &dyn OsBackend, work: Work, value: &str) -> Result<Option<String>, String> {
    let done = |_| Some(String::new());
    match work {
        Work::Clipboard(ClipboardAction::Read) => backend.read_clipboard().map(Some),
        Work::Clipboard(ClipboardAction::Write) => backend.write_clipboard(value).map(done),
        Work::Open(OpenAction::Url) => backend.open_url(value).map(done),
        Work::Dialog(DialogAction::PickFile) => backend.pick_file(value),
        Work::Dialog(DialogAction::PickFolder) => backend.pick_folder(value),
        Work::Open(OpenAction::Directory) => backend.open_directory(value).map(done),
        Work::Fetch(FetchAction::Url) => backend.fetch_url(value),
        _ => Err("the os module does not know this action".into()),
    }
}
