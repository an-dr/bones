use super::*;
use crate::infra::bus::{Envelope, Handler};

#[test]
fn provide_then_consume_round_trips() {
    let mut registry = ServiceRegistry::new();
    registry.provide(42u32).unwrap();
    assert_eq!(registry.consume::<u32>(), Some(42));
}

#[test]
fn consume_without_a_provider_is_none() {
    let mut registry = ServiceRegistry::new();
    assert_eq!(registry.consume::<u32>(), None);
}

#[test]
fn consume_is_single_use() {
    let mut registry = ServiceRegistry::new();
    registry.provide("window".to_string()).unwrap();
    assert_eq!(registry.consume::<String>(), Some("window".to_string()));
    assert_eq!(registry.consume::<String>(), None);
}

#[test]
fn get_borrows_without_consuming() {
    let mut registry = ServiceRegistry::new();
    registry.provide("window".to_string()).unwrap();

    assert_eq!(registry.get::<String>().map(String::as_str), Some("window"));
    assert_eq!(registry.get::<String>().map(String::as_str), Some("window"));
    assert_eq!(registry.consume::<String>(), Some("window".to_string()));
}

#[test]
fn providing_the_same_type_twice_is_an_error() {
    let mut registry = ServiceRegistry::new();
    registry.provide(1u32).unwrap();
    let err = registry.provide(2u32).unwrap_err();
    assert!(err.contains("already provided"), "unexpected error: {err}");
}

#[test]
fn different_types_do_not_collide() {
    let mut registry = ServiceRegistry::new();
    registry.provide(7u32).unwrap();
    registry.provide("seven".to_string()).unwrap();
    assert_eq!(registry.consume::<u32>(), Some(7));
    assert_eq!(registry.consume::<String>(), Some("seven".to_string()));
}

#[test]
fn context_collects_requested_subscriptions() {
    let mut registry = ServiceRegistry::new();
    let mut ctx = ModuleContext::new(&mut registry);
    ctx.subscribe("gfx/*");
    ctx.subscribe("core/tick");
    assert_eq!(ctx.into_subscriptions(), vec!["gfx/*", "core/tick"]);
}

#[test]
fn context_forwards_service_provide_and_consume() {
    let mut registry = ServiceRegistry::new();
    {
        let mut ctx = ModuleContext::new(&mut registry);
        ctx.provide_service(99u32).unwrap();
    }
    let mut ctx = ModuleContext::new(&mut registry);
    assert_eq!(ctx.consume_service::<u32>(), Some(99));
}

#[test]
fn context_forwards_borrowed_service_access() {
    let mut registry = ServiceRegistry::new();
    registry.provide(99u32).unwrap();

    let ctx = ModuleContext::new(&mut registry);

    assert_eq!(ctx.get_service::<u32>(), Some(&99));
}

struct SampleBridge {
    received: Vec<(String, Vec<u8>)>,
    first_frames: u32,
    shut_down: bool,
}

impl BridgeModule for SampleBridge {
    const CAPABILITY: &'static str = "demo";
    const REQUEST_TOPIC: &'static str = "demo/request";
    const RESULT_TOPIC: &'static str = "demo/result";

    fn init(&mut self, _ctx: BridgeContext) -> Result<(), String> {
        Ok(())
    }

    fn handle_request(&mut self, sender: &str, payload: &[u8]) {
        self.received.push((sender.to_string(), payload.to_vec()));
    }

    fn on_first_frame(&mut self) {
        self.first_frames += 1;
    }

    fn shutdown(&mut self) {
        self.shut_down = true;
    }
}

struct BadTopicsBridge;

impl BridgeModule for BadTopicsBridge {
    const CAPABILITY: &'static str = "demo";
    const REQUEST_TOPIC: &'static str = "other/request";
    const RESULT_TOPIC: &'static str = "demo/result";

    fn init(&mut self, _ctx: BridgeContext) -> Result<(), String> {
        Ok(())
    }

    fn handle_request(&mut self, _sender: &str, _payload: &[u8]) {}
}

#[test]
fn bridge_enforces_topic_namespace_auto_subscribes_and_runs_first_frame_once() {
    let mut services = ServiceRegistry::new();
    services.provide(crate::infra::bus::Bus::new()).unwrap();

    let mut bad = Bridge::wrap(BadTopicsBridge);
    let mut ctx = ModuleContext::new(&mut services);
    assert!(bad.init(&mut ctx).is_err());

    let mut bridge = Bridge::wrap(SampleBridge {
        received: Vec::new(),
        first_frames: 0,
        shut_down: false,
    });
    let mut ctx = ModuleContext::new(&mut services);
    bridge.init(&mut ctx).unwrap();
    assert_eq!(bridge.name(), "demo");
    assert_eq!(ctx.into_subscriptions(), vec!["demo/request"]);

    bridge.handle(&Envelope {
        topic: "other/topic".into(),
        sender: "guest".into(),
        correlation: None,
        payload: b"skip".to_vec(),
    });
    bridge.handle(&Envelope {
        topic: "demo/request".into(),
        sender: "guest".into(),
        correlation: None,
        payload: b"ok".to_vec(),
    });
    assert_eq!(
        bridge.inner().received,
        vec![("guest".to_string(), b"ok".to_vec())]
    );

    bridge.render();
    bridge.render();
    assert_eq!(bridge.inner().first_frames, 1);

    bridge.shutdown();
    assert!(bridge.inner().shut_down);
}
