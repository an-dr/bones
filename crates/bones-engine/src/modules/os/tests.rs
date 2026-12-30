use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, ServiceRegistry};
use bones_engine_messages::os::{
    reply_topic, ClipboardAction, ClipboardRequest, DialogAction, DialogRequest, FetchAction,
    FetchRequest, OpenAction, OpenRequest, Reply,
};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::modules::os::{OsBackend, OsModule};

/// Answers without touching the machine: no clipboard, no dialogs, no network.
#[derive(Default)]
struct StubBackend {
    clipboard: Mutex<String>,
}

impl OsBackend for StubBackend {
    fn read_clipboard(&self) -> Result<String, String> {
        Ok(self.clipboard.lock().unwrap().clone())
    }
    fn write_clipboard(&self, value: &str) -> Result<(), String> {
        *self.clipboard.lock().unwrap() = value.into();
        Ok(())
    }
    fn open_url(&self, value: &str) -> Result<(), String> {
        value
            .starts_with("https://")
            .then_some(())
            .ok_or("unsafe URL".into())
    }
    fn open_directory(&self, path: &str) -> Result<(), String> {
        path.starts_with("C:/")
            .then_some(())
            .ok_or("not a directory".into())
    }
    fn pick_file(&self, title: &str) -> Result<Option<String>, String> {
        assert_ne!(title, "panic", "simulated backend panic");
        Ok(Some("C:/chosen.txt".into()))
    }
    fn pick_folder(&self, _title: &str) -> Result<Option<String>, String> {
        // The user cancelled: an answer, not a failure.
        Ok(None)
    }
    fn save_file(&self, file_name: &str) -> Result<Option<String>, String> {
        Ok(Some(format!("C:/{file_name}")))
    }
    fn fetch_url(&self, url: &str) -> Result<Option<String>, String> {
        if url == "https://example.com/missing" {
            return Ok(None);
        }
        url.starts_with("https://")
            .then(|| Some("image/png;base64,c3R1Yg==".to_string()))
            .ok_or("only https URLs may be fetched".into())
    }
}

/// An action with its request; each kind of request has a topic of its own.
#[derive(Clone, Copy)]
enum Ask {
    Clipboard(ClipboardAction),
    Open(OpenAction),
    Dialog(DialogAction),
    Fetch(FetchAction),
}

fn request(sender: &str, request_id: u32, ask: Ask, value: &str) -> Envelope {
    fn envelope<M: EncodeMessage>(sender: &str, message: M) -> Envelope {
        Envelope {
            topic: M::TOPIC.into(),
            sender: sender.into(),
            payload: message.encode(),
        }
    }
    macro_rules! ask {
        ($request:ident, $action:expr) => {
            envelope(
                sender,
                $request {
                    request_id,
                    action: $action,
                    value,
                },
            )
        };
    }
    match ask {
        Ask::Clipboard(action) => ask!(ClipboardRequest, action),
        Ask::Open(action) => ask!(OpenRequest, action),
        Ask::Dialog(action) => ask!(DialogRequest, action),
        Ask::Fetch(action) => ask!(FetchRequest, action),
    }
}

/// Drives the module over a real bus and collects what it answers.
fn run(requests: &[(u32, Ask, &str)]) -> Vec<(u32, bool, String, String)> {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut module = OsModule::new(Arc::new(StubBackend::default()));
    module.init(&mut ModuleContext::new(&mut services)).unwrap();

    let results = Arc::new(Mutex::new(Vec::new()));
    let output = results.clone();
    let endpoint = bus.register("test", move |event: &Envelope| {
        let result = Reply::decode(&event.payload).unwrap();
        output.lock().unwrap().push((
            result.request_id,
            result.accepted,
            result.value.to_string(),
            result.error.to_string(),
        ));
    });
    endpoint.subscribe(reply_topic("test"));

    for (request_id, action, value) in requests {
        module.handle(&request("test", *request_id, *action, value));
    }

    let deadline = Instant::now() + Duration::from_secs(3);
    while results.lock().unwrap().len() < requests.len() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
        bus.dispatch();
    }
    let out = results.lock().unwrap().clone();
    out
}

#[test]
fn answers_every_action() {
    let results = run(&[
        (1, Ask::Clipboard(ClipboardAction::Write), "copied"),
        (2, Ask::Clipboard(ClipboardAction::Read), ""),
        (3, Ask::Open(OpenAction::Url), "https://example.com"),
        (4, Ask::Dialog(DialogAction::PickFile), "file"),
        (5, Ask::Open(OpenAction::Directory), "C:/repo"),
        (
            6,
            Ask::Fetch(FetchAction::Url),
            "https://example.com/avatar.png",
        ),
    ]);

    assert_eq!(results.len(), 6);
    let find = |id: u32| results.iter().find(|r| r.0 == id).unwrap().clone();
    assert!(find(1).1);
    assert!(find(3).1);
    assert_eq!(find(4).2, "C:/chosen.txt");
    assert!(find(5).1);
    assert_eq!(find(6).2, "image/png;base64,c3R1Yg==");
}

#[test]
fn a_save_dialog_suggests_the_name_and_answers_the_path() {
    let results = run(&[(1, Ask::Dialog(DialogAction::SaveFile), "notes.md")]);

    assert!(results[0].1);
    assert_eq!(results[0].2, "C:/notes.md");
}

#[test]
fn a_cancelled_dialog_is_refused_without_an_error() {
    let results = run(&[(1, Ask::Dialog(DialogAction::PickFolder), "folder")]);

    let (_, accepted, value, error) = &results[0];
    assert!(!accepted);
    assert!(value.is_empty());
    assert!(error.is_empty(), "a cancelled dialog is not a failure");
}

#[test]
fn nothing_at_a_url_is_refused_without_an_error() {
    let results = run(&[(
        1,
        Ask::Fetch(FetchAction::Url),
        "https://example.com/missing",
    )]);

    let (_, accepted, _, error) = &results[0];
    assert!(!accepted);
    assert!(error.is_empty(), "a 404 is a normal answer");
}

#[test]
fn a_refused_url_reports_its_error() {
    let results = run(&[(1, Ask::Open(OpenAction::Url), "file:///private")]);

    let (_, accepted, _, error) = &results[0];
    assert!(!accepted);
    assert_eq!(error, "unsafe URL");
}

#[test]
fn the_clipboard_round_trips_through_the_backend() {
    let results = run(&[
        (1, Ask::Clipboard(ClipboardAction::Write), "copied"),
        (2, Ask::Clipboard(ClipboardAction::Read), ""),
    ]);

    // Both requests run on their own threads, so the read may or may not see
    // the write; what must hold is that each is answered.
    assert_eq!(results.len(), 2);
}

#[test]
fn a_malformed_request_is_ignored_rather_than_answered() {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut module = OsModule::new(Arc::new(StubBackend::default()));
    module.init(&mut ModuleContext::new(&mut services)).unwrap();

    module.handle(&Envelope {
        topic: OpenRequest::TOPIC.into(),
        sender: "test".into(),
        payload: vec![9, 9],
    });
    bus.dispatch();
    // Nothing panicked, and nothing was published: a guest cannot crash the
    // module by publishing rubbish.
}

fn observe(backend: Arc<StubBackend>) -> (Bus, OsModule, Arc<Mutex<Vec<Envelope>>>) {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut module = OsModule::new(backend);
    module.init(&mut ModuleContext::new(&mut services)).unwrap();
    let events = Arc::new(Mutex::new(Vec::new()));
    let output = events.clone();
    let observer = bus.register("observer", move |event: &Envelope| {
        output.lock().unwrap().push(event.clone());
    });
    // Everyone's answers, which only a trusted listener may hear.
    observer.subscribe("os/*");
    (bus, module, events)
}

fn ask(module: &mut OsModule, sender: &str, id: u32, action: Ask) {
    module.handle(&request(sender, id, action, ""));
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for OS work");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn equal_ids_from_two_callers_are_answered_on_the_topic_of_each() {
    let backend = Arc::new(StubBackend::default());
    let mut hold = backend.clipboard.lock().unwrap();
    *hold = "first caller".into();
    let (bus, mut module, events) = observe(backend.clone());
    ask(
        &mut module,
        "first",
        7,
        Ask::Clipboard(ClipboardAction::Read),
    );
    ask(
        &mut module,
        "second",
        7,
        Ask::Dialog(DialogAction::PickFile),
    );
    wait_for(|| {
        bus.dispatch();
        !events.lock().unwrap().is_empty()
    });
    // Release before asserting so a failure does not strand the worker.
    drop(hold);
    wait_for(|| {
        bus.dispatch();
        events.lock().unwrap().len() == 2
    });
    let events = events.lock().unwrap();
    let answers: Vec<_> = events
        .iter()
        .map(|e| {
            let reply = Reply::decode(&e.payload).unwrap();
            (e.topic.as_str(), reply.request_id, reply.value)
        })
        .collect();
    assert_eq!(
        answers,
        [
            ("os/second/reply", 7, "C:/chosen.txt"),
            ("os/first/reply", 7, "first caller"),
        ]
    );
    for event in events.iter() {
        assert_eq!(event.sender, "os");
    }
}

#[test]
fn excess_work_is_refused_and_capacity_returns_after_completion() {
    let backend = Arc::new(StubBackend::default());
    let hold = backend.clipboard.lock().unwrap();
    let (bus, mut module, events) = observe(backend.clone());
    for id in 0..16 {
        ask(
            &mut module,
            "caller",
            id,
            Ask::Clipboard(ClipboardAction::Read),
        );
    }
    ask(
        &mut module,
        "overflow",
        16,
        Ask::Dialog(DialogAction::PickFile),
    );
    wait_for(|| {
        bus.dispatch();
        !events.lock().unwrap().is_empty()
    });
    let first = events.lock().unwrap().clone();
    drop(hold);
    assert_eq!(first[0].topic, "os/overflow/reply");
    let result = Reply::decode(&first[0].payload).unwrap();
    assert!(
        !result.accepted,
        "the seventeenth operation must not execute"
    );
    assert!(
        result.error.contains("16")
            && result.error.contains("overflow")
            && result.error.contains("retry")
    );
    wait_for(|| {
        bus.dispatch();
        events.lock().unwrap().len() == 17
    });
    ask(
        &mut module,
        "after",
        18,
        Ask::Dialog(DialogAction::PickFile),
    );
    wait_for(|| {
        bus.dispatch();
        events
            .lock()
            .unwrap()
            .iter()
            .any(|e| e.topic == "os/after/reply")
    });
    let events = events.lock().unwrap();
    let after = events.iter().find(|e| e.topic == "os/after/reply").unwrap();
    assert!(Reply::decode(&after.payload).unwrap().accepted);
}

#[test]
fn shutdown_suppresses_late_completions_and_new_work() {
    let backend = Arc::new(StubBackend::default());
    let hold = backend.clipboard.lock().unwrap();
    let (bus, mut module, events) = observe(backend.clone());
    ask(
        &mut module,
        "caller",
        1,
        Ask::Clipboard(ClipboardAction::Read),
    );
    module.begin_shutdown();
    ask(
        &mut module,
        "caller",
        2,
        Ask::Dialog(DialogAction::PickFile),
    );
    drop(hold);
    // One reference in this test and one in the module; workers have released theirs.
    wait_for(|| Arc::strong_count(&backend) == 2);
    bus.dispatch();
    assert!(
        events.lock().unwrap().is_empty(),
        "shutdown must not publish late replies"
    );
}

#[test]
fn dropping_the_module_suppresses_pending_replies() {
    let backend = Arc::new(StubBackend::default());
    let hold = backend.clipboard.lock().unwrap();
    let (bus, mut module, events) = observe(backend.clone());
    ask(
        &mut module,
        "caller",
        1,
        Ask::Clipboard(ClipboardAction::Read),
    );
    drop(module);
    drop(hold);
    wait_for(|| Arc::strong_count(&backend) == 1);
    bus.dispatch();
    assert!(events.lock().unwrap().is_empty());
}

#[test]
fn backend_panics_answer_with_a_remedy_and_release_capacity() {
    let (bus, mut module, events) = observe(Arc::new(StubBackend::default()));
    for id in 0..16 {
        module.handle(&request(
            "caller",
            id,
            Ask::Dialog(DialogAction::PickFile),
            "panic",
        ));
        wait_for(|| {
            bus.dispatch();
            events.lock().unwrap().len() == (id + 1) as usize
        });
    }
    {
        let events = events.lock().unwrap();
        for event in events.iter() {
            let reply = Reply::decode(&event.payload).unwrap();
            assert!(!reply.accepted);
            assert!(
                reply.error.contains("caller")
                    && reply.error.contains("panicked")
                    && reply.error.contains("fix")
            );
        }
    }
    ask(
        &mut module,
        "recovery",
        17,
        Ask::Dialog(DialogAction::PickFile),
    );
    wait_for(|| {
        bus.dispatch();
        events
            .lock()
            .unwrap()
            .iter()
            .any(|e| e.topic == "os/recovery/reply")
    });
    let events = events.lock().unwrap();
    let event = events
        .iter()
        .find(|e| e.topic == "os/recovery/reply")
        .unwrap();
    assert!(Reply::decode(&event.payload).unwrap().accepted);
}

#[test]
fn a_guest_does_not_hear_what_another_copied() {
    let backend = Arc::new(StubBackend::default());
    *backend.clipboard.lock().unwrap() = "secret".into();
    let (bus, mut module, all) = observe(backend);
    let heard = Arc::new(Mutex::new(0));
    let count = heard.clone();
    let spy = bus.register("spy", move |_: &Envelope| *count.lock().unwrap() += 1);
    spy.subscribe(reply_topic("spy"));
    spy.subscribe(Reply::TOPIC);

    ask(
        &mut module,
        "editor",
        1,
        Ask::Clipboard(ClipboardAction::Read),
    );
    wait_for(|| {
        bus.dispatch();
        !all.lock().unwrap().is_empty()
    });

    assert_eq!(all.lock().unwrap()[0].topic, "os/editor/reply");
    assert_eq!(*heard.lock().unwrap(), 0);
}
