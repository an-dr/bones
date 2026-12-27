use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use crate::infra::bus::{Bus, Envelope, ModuleRegistration, Registry, ServiceRegistry};
use bones_engine_lib_ai::Setup;
use bones_engine_messages::ai::{Request, Result as AiResult};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};
use serde_json::Value;
use tempfile::TempDir;

use crate::modules::bridge_ai::{AiModule, Workspace};

/// The module on a real bus, in a temporary home.
struct Fixture {
    folder: TempDir,
    bus: Bus,
    module: ModuleRegistration,
    workspace: Workspace,
    published: Receiver<Envelope>,
}

impl Fixture {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let skill = folder.path().join("plugin/greeting");
        write(
            &skill.join("SKILL.md"),
            "---\nname: greeting\ndescription: Greets.\n---\nSay hello.\n",
        );
        let setup = Setup::new().plugin(skill).home(folder.path().join("home"));
        let bus = Bus::new();
        let (sender, published) = channel();
        let observer = bus.register("observer", move |envelope: &Envelope| {
            let _ = sender.send(envelope.clone());
        });
        observer.subscribe(AiResult::TOPIC);
        let mut services = ServiceRegistry::new();
        services.provide(bus.clone()).unwrap();
        let module = AiModule::new(setup);
        let workspace = module.workspace();
        let module =
            ModuleRegistration::attach(bus.clone(), Registry::new(), &mut services, module)
                .unwrap();
        Self {
            folder,
            bus,
            module,
            workspace,
            published,
        }
    }

    fn ask(&self, sender: &str, request_id: u32, request: &str) {
        self.bus.publish(Envelope {
            topic: Request::TOPIC.into(),
            sender: sender.into(),
            correlation: None,
            payload: Request {
                request_id,
                request,
            }
            .encode(),
        });
    }

    /// The next message the module publishes.
    fn next(&self) -> Envelope {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            self.bus.dispatch();
            if let Ok(envelope) = self.published.try_recv() {
                return envelope;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the ai module published nothing");
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_request_is_done_and_answered_to_its_sender() {
    let fixture = Fixture::new();
    let request = r#"{"action":"install","plugins":["greeting"],"targets":["claude"]}"#;
    fixture.ask("settings", 7, request);

    let envelope = fixture.next();
    let answer = AiResult::decode(&envelope.payload).unwrap();
    assert_eq!((answer.requester, answer.request_id), ("settings", 7));
    let outcome = &parse(answer.result)["changed"][0];
    assert_eq!(outcome["plugin"], "greeting");
    let installed = fixture.folder.path().join("home/.claude/skills/greeting");
    assert!(installed.join("SKILL.md").is_file());
}

#[test]
fn requests_are_answered_in_order_and_a_bad_one_stops_nothing() {
    let fixture = Fixture::new();
    fixture.ask("a", 1, "not JSON");
    fixture.ask("b", 2, r#"{"action":"describe"}"#);

    let first = fixture.next();
    let first = AiResult::decode(&first.payload).unwrap();
    assert_eq!((first.requester, first.request_id), ("a", 1));
    assert!(parse(first.result)["error"].is_string());
    let second = fixture.next();
    let second = AiResult::decode(&second.payload).unwrap();
    assert_eq!((second.requester, second.request_id), ("b", 2));
    assert!(parse(second.result)["description"].is_object());
}

#[test]
fn a_request_acts_on_the_workspace_chosen_last() {
    let fixture = Fixture::new();
    let root = fixture.folder.path().join("workspace");
    std::fs::create_dir(&root).unwrap();
    fixture.workspace.set(Some(root.clone()));
    let request = r#"{"action":"install","plugins":["greeting"],"targets":["workspace"]}"#;
    fixture.ask("settings", 1, request);
    fixture.next();
    assert!(root.join(".ai/skills/greeting/SKILL.md").is_file());

    fixture.workspace.set(None);
    fixture.ask("settings", 2, request);
    let envelope = fixture.next();
    let answer = AiResult::decode(&envelope.payload).unwrap();
    assert!(answer.result.contains("no workspace is open"));
}

#[test]
fn shutdown_ends_the_worker() {
    let mut fixture = Fixture::new();
    fixture.module.detach();
    fixture.ask("late", 1, r#"{"action":"describe"}"#);
    fixture.bus.dispatch();
    std::thread::sleep(Duration::from_millis(50));
    fixture.bus.dispatch();
    assert!(fixture.published.try_recv().is_err());
}
