use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, ServiceRegistry};
use bones_engine_messages::game_states::{Changed, Pop, Push, PAUSE_SOUND, PAUSE_WORLD};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use super::States;

fn envelope<M: EncodeMessage + Message>(sender: &str, message: &M) -> Envelope {
    Envelope {
        topic: M::TOPIC.into(),
        sender: sender.into(),
        correlation: None,
        payload: message.encode(),
    }
}

#[test]
fn the_controller_pauses_the_parts_a_state_asks_for() {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut states = States::new().controller("session");
    states.init(&mut ModuleContext::new(&mut services)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = bus.register("listener", move |e: &Envelope| {
        sink.lock().unwrap().push(e.clone())
    });
    for topic in [
        "game-states/*",
        "game-behaviours/*",
        "audio/*",
        "game-effects/*",
    ] {
        listener.subscribe(topic);
    }
    let take = || {
        bus.dispatch();
        std::mem::take(&mut *heard.lock().unwrap())
    };
    let pause = Push {
        pauses: PAUSE_WORLD | PAUSE_SOUND,
        name: "pause",
    };
    states.handle(&envelope("intruder", &pause));
    assert!(take().is_empty());
    states.handle(&envelope("session", &pause));
    let said = take();
    let topics: Vec<&str> = said.iter().map(|e| e.topic.as_str()).collect();
    assert_eq!(
        topics,
        [
            "game-states/entered",
            "game-behaviours/pause",
            "audio/pause",
            "game-states/changed"
        ]
    );
    let changed = Changed::decode(&said[3].payload).unwrap();
    assert_eq!((changed.paused, changed.top()), (5, "pause"));
    states.handle(&envelope("session", &Pop { name: "" }));
    let topics: Vec<String> = take().into_iter().map(|e| e.topic).collect();
    assert_eq!(
        topics,
        [
            "game-states/exited",
            "game-behaviours/pause",
            "audio/pause",
            "game-states/changed"
        ]
    );
}
