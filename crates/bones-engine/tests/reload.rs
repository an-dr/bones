//! Reload cleanup and failure isolation through the real extension host.
#![cfg(feature = "wasm")]

use bones_engine::{
    bus::Envelope,
    logging::{Logger, RecordingSink},
    wasm::Permissions,
    Kernel,
};
use bones_engine_messages::{extension_control::Reload, EncodeMessage, Message};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The kernel every test here starts from.
///
/// - What: the product's extension deadlines raised, load from 1 s to 60 s
///   and each call from 50 ms to 10 s.
/// - Why: the defaults are for one engine on a user's machine; here dozens of
///   tests share a CI runner's CPU, and a load or call that misses its
///   deadline fails a test that is not about deadlines. A test of a deadline
///   sets its own.
fn kernel() -> Kernel {
    Kernel::new()
        .extension_load_timeout(Duration::from_secs(60))
        .extension_call_timeout(Duration::from_secs(10))
        .default_extension_permissions(Permissions::all())
}

const HELLO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/hello-demo/target/wasm32-wasip2/release/hello_demo.wasm"
);

#[test]
fn failed_file_replacement_keeps_the_old_instance_without_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.wasm");
    std::fs::copy(HELLO, &path).unwrap();
    let sink = RecordingSink::new();
    let mut engine = kernel()
        .extensions_dir(dir.path())
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();
    let mtime = std::fs::metadata(&path).unwrap().modified().unwrap();
    std::fs::write(&path, b"invalid component").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(mtime + std::time::Duration::from_secs(1))
        .unwrap();
    engine.step(0.016);
    assert!(engine
        .registry
        .call("test", "app", b"still running")
        .is_ok());
    let records = sink.records();
    assert!(records
        .iter()
        .any(|(_, _, text)| text.contains("reload of 'app' failed")));
    assert!(!records
        .iter()
        .any(|(_, category, text)| category == "app" && text == "shutdown"));
}

#[test]
fn commanded_reload_initialises_then_cleans_up_once_and_preserves_cleanup_messages() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(HELLO, dir.path().join("app.wasm")).unwrap();
    let sink = RecordingSink::new();
    let mut engine = kernel()
        .extensions_dir(dir.path())
        .extension_controller("app")
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();
    let cleanups = Arc::new(Mutex::new(Vec::new()));
    let output = cleanups.clone();
    let observer = engine
        .runner
        .bus()
        .register("observer", move |event: &Envelope| {
            output.lock().unwrap().push(event.payload.clone());
        });
    observer.subscribe("hello/cleanup");
    engine.runner.bus().publish(Envelope {
        topic: Reload::TOPIC.into(),
        sender: "app".into(),
        payload: Reload { extension: "app" }.encode(),
    });
    engine.step(0.016);
    engine.step(0.016);
    let records = sink.records();
    let calls: Vec<_> = records
        .iter()
        .filter(|(_, category, text)| category == "app" && (text == "init" || text == "shutdown"))
        .map(|(_, _, text)| text.as_str())
        .collect();
    assert_eq!(calls, ["init", "init", "shutdown"]);
    assert_eq!(*cleanups.lock().unwrap(), vec![b"complete".to_vec()]);
}

#[test]
fn an_extension_cannot_take_the_name_of_an_engine_endpoint() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(HELLO, dir.path().join("persistence.wasm")).unwrap();
    std::fs::copy(HELLO, dir.path().join("hello.wasm")).unwrap();
    let sink = RecordingSink::new();
    let engine = kernel()
        .extensions_dir(dir.path())
        .saves_dir(dir.path().join("saves"))
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();
    assert!(engine.registry.contains("hello"));
    assert!(sink
        .records()
        .iter()
        .any(|record| record.2.contains("'persistence' belongs to the engine")));
    engine
        .registry
        .save_state("test", b"kept")
        .expect("the engine still answers");
    assert_eq!(engine.registry.load_state("test").unwrap(), b"kept");
}
