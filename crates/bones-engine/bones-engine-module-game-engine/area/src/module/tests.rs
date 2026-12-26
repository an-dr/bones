use std::sync::{Arc, Mutex};

use bones_engine_kernel_infra::bus::{Bus, Envelope, Module, ModuleContext, ServiceRegistry};
use bones_engine_messages::area::{Load, Loaded, Unload, Unloaded};
use bones_engine_messages::{EncodeMessage, Message};

use super::*;

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<String>>>);

impl Scripts for Recorder {
    fn start(&self, area: &str) {
        self.0.lock().unwrap().push(format!("start {area}"));
    }
    fn stop(&self, area: &str) {
        self.0.lock().unwrap().push(format!("stop {area}"));
    }
}

struct Harness {
    module: Areas,
    bus: Bus,
    heard: Arc<Mutex<Vec<Envelope>>>,
    scripts: Recorder,
    _dir: tempfile::TempDir,
    _listener: bones_engine_kernel_infra::bus::Endpoint,
}

fn harness() -> Harness {
    let dir = tempfile::tempdir().unwrap();
    for (area, script) in [("a", true), ("b", false)] {
        let folder = dir.path().join(area);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("area.json"),
            format!(r#"{{"api": 1, "title": "{area}", "spawn": [1, 2]}}"#),
        )
        .unwrap();
        if script {
            std::fs::write(folder.join("init.lua"), "").unwrap();
        }
    }
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let scripts = Recorder::default();
    let mut module = Areas::new(dir.path())
        .controller("session")
        .scripts(scripts.clone());
    module.init(&mut ModuleContext::new(&mut services)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = bus.register("listener", move |e: &Envelope| {
        sink.lock().unwrap().push(e.clone())
    });
    listener.subscribe("area/*");
    Harness {
        module,
        bus,
        heard,
        scripts,
        _dir: dir,
        _listener: listener,
    }
}

impl Harness {
    fn send<M: EncodeMessage + Message>(&mut self, sender: &str, message: &M) {
        self.module.handle(&Envelope {
            topic: M::TOPIC.into(),
            sender: sender.into(),
            correlation: None,
            payload: message.encode(),
        });
    }

    fn topics(&self) -> Vec<String> {
        self.bus.dispatch();
        self.heard
            .lock()
            .unwrap()
            .drain(..)
            .map(|e| e.topic)
            .collect()
    }
}

#[test]
fn only_the_controller_loads_and_a_script_runs_while_its_area_is_loaded() {
    let mut h = harness();
    h.send("rogue", &Load { area: "a" });
    assert!(h.topics().is_empty());
    h.send("session", &Load { area: "a" });
    assert_eq!(h.topics(), vec![Loaded::TOPIC]);
    h.send("session", &Load { area: "b" });
    assert_eq!(h.topics(), vec![Unloaded::TOPIC, Loaded::TOPIC]);
    h.send("session", &Unload);
    assert_eq!(h.topics(), vec![Unloaded::TOPIC]);
    assert_eq!(*h.scripts.0.lock().unwrap(), vec!["start a", "stop a"]);
}

#[test]
fn a_direct_send_answers_the_area_list() {
    let mut h = harness();
    let reply = h.module.respond("session", &[]).unwrap();
    let list: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    assert_eq!(list[0]["name"], "a");
    assert_eq!(list[1]["title"], "b");
}
