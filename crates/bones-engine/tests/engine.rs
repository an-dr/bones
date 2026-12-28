//! Integration tests exercising `Kernel` against real prebuilt `.wasm`
//! extensions and (for some) a real SDL window. Slower and fixture-
//! dependent, unlike `cargo test -p bones-engine --lib`'s fast, fixture-free
//! unit tests — kept in their own binary for that reason.
//!
//! Needs the `wasm`, `audio`, and `presentation` features, as its entry in
//! Cargo.toml says: nearly every test here loads an extension.
//! `cargo xtask test` runs this file in its all-features pass.

#[macro_use]
#[path = "../src/sdl_test.rs"]
mod sdl_test;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use bones_engine::bus::{Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine::logging::{Logger, RecordingSink};
use bones_engine::{BuiltKernel, Kernel};

/// The extension host's per-frame supervision, which `BuiltKernel::step`
/// runs around every tick: for tests that drive `Runner::step` themselves.
fn supervise(modules: &[Arc<Mutex<Box<dyn Module>>>]) {
    for module in modules {
        module.lock().unwrap().after_tick();
    }
}
use bones_engine_messages::extension_control::{Load, Reload, Unload};
use bones_engine_messages::lifecycle::{Event, LifecycleEvent};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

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
}

// Built by `cargo xtask test`, or alone by `cargo xtask example hello-demo`.
const HELLO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/hello-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example keyecho-demo`.
const KEYECHO_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/keyecho-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example sprite-demo`.
const SPRITE_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/sprite-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example runaway-demo`.
const RUNAWAY_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/runaway-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example flood-demo`.
const FLOOD_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/flood-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example audio-demo`.
const AUDIO_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/audio-demo/target/wasm32-wasip2/release"
);
// Built by `cargo xtask test`, or alone by `cargo xtask example persistence-demo`.
const PERSISTENCE_DEMO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/persistence-demo/target/wasm32-wasip2/release"
);
#[cfg(all(feature = "web", target_os = "windows"))]
const DASHBOARD_DEMO_WASM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/dashboard-demo/target/wasm32-wasip2/release/dashboard_demo.wasm"
);
#[cfg(all(feature = "web", target_os = "windows"))]
const METRICS_DEMO_WASM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/metrics-demo/target/wasm32-wasip2/release/metrics_demo.wasm"
);

#[test]
fn build_discovers_loads_and_registers_a_real_extension() {
    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let BuiltKernel {
        runner,
        platform,
        modules,
        ..
    } = kernel()
        .extensions_dir(HELLO_DIR)
        .logger(logger)
        .build()
        .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");
    assert!(platform.is_none(), "no .window() was set");
    let names: Vec<String> = modules
        .iter()
        .map(|module| module.lock().unwrap().name().to_string())
        .collect();
    assert!(
        !names.iter().any(|name| name == "renderer" || name == "ui"),
        "no .window()/.ui() was set, got {names:?}"
    );

    runner.step(1.0 / 60.0);

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("loaded 'hello_demo'")),
        "expected a load confirmation, got {records:?}"
    );
    assert!(
        records.iter().any(|(_, _, msg)| msg.contains("tick")),
        "expected the extension's tick log line, got {records:?}"
    );
}

#[test]
fn shutdown_all_calls_cleanup_unregisters_and_publishes_stopped() {
    let sink = RecordingSink::new();
    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(HELLO_DIR)
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = events.clone();
    let endpoint = runner
        .bus()
        .register("lifecycle-spy", move |envelope: &Envelope| {
            captured.lock().unwrap().push(envelope.clone());
        });
    endpoint.subscribe(LifecycleEvent::TOPIC);
    assert!(
        registry.call("test", "hello_demo", &[]).is_ok(),
        "hello_demo must be running before the shutdown sequence"
    );

    for module in &modules {
        module.lock().unwrap().begin_shutdown();
    }
    assert!(
        registry.call("test", "hello_demo", &[]).is_err(),
        "a stopped extension must no longer accept direct sends"
    );
    runner.bus().dispatch();

    assert!(sink
        .records()
        .iter()
        .any(|(_, _, message)| message.contains("shutdown")));
    let events = events.lock().unwrap();
    assert!(events.iter().any(|envelope| {
        LifecycleEvent::decode(&envelope.payload)
            == Ok(LifecycleEvent {
                event: Event::Stopped,
                extension: "hello_demo",
            })
    }));
}

#[test]
fn orderly_shutdown_dispatches_close_cleanup_and_stopped_in_order() {
    let module = RecordingModule::default();
    let mut engine = kernel()
        .extensions_dir(HELLO_DIR)
        .module(module.clone())
        .build()
        .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");
    let observed = Arc::new(Mutex::new(Vec::new()));
    let captured = observed.clone();
    let endpoint = engine
        .runner
        .bus()
        .register("shutdown-spy", move |envelope: &Envelope| {
            captured
                .lock()
                .unwrap()
                .push((envelope.topic.clone(), envelope.payload.clone()));
        });
    endpoint.subscribe("window/*");
    endpoint.subscribe("hello/cleanup");
    endpoint.subscribe(LifecycleEvent::TOPIC);

    engine.shutdown();
    engine.shutdown();

    let observed = observed.lock().unwrap();
    let close = observed
        .iter()
        .position(|(topic, _)| topic == bones_engine_messages::window::CloseRequested::TOPIC)
        .unwrap();
    let cleanup = observed
        .iter()
        .position(|(topic, _)| topic == "hello/cleanup")
        .unwrap();
    let stopped = observed
        .iter()
        .position(|(topic, payload)| {
            topic == LifecycleEvent::TOPIC
                && LifecycleEvent::decode(payload)
                    == Ok(LifecycleEvent {
                        event: Event::Stopped,
                        extension: "hello_demo",
                    })
        })
        .unwrap();
    assert!(close < cleanup && cleanup < stopped);
    assert_eq!(
        module
            .calls()
            .iter()
            .filter(|call| call.as_str() == "shutdown")
            .count(),
        1,
        "the complete sequence is idempotent"
    );
}

#[test]
fn startup_allow_list_and_runtime_commands_control_activation() {
    let dir = std::env::temp_dir().join("bones-runtime-extension-manager");
    std::fs::create_dir_all(dir.join("core")).unwrap();
    std::fs::create_dir_all(dir.join("levels")).unwrap();
    std::fs::copy(
        format!("{HELLO_DIR}/hello_demo.wasm"),
        dir.join("core/menu.wasm"),
    )
    .unwrap();
    std::fs::copy(
        format!("{HELLO_DIR}/hello_demo.wasm"),
        dir.join("levels/later.wasm"),
    )
    .unwrap();

    let sink = RecordingSink::new();
    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(&dir)
        .startup_extension("menu")
        .extension_controller("menu")
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();
    assert!(registry.call("test", "menu", &[]).is_ok());
    assert!(registry.call("test", "later", &[]).is_err());

    runner.bus().publish(Envelope {
        topic: Load::TOPIC.to_string(),
        sender: "rogue".to_string(),
        correlation: None,
        payload: Load { extension: "later" }.encode(),
    });
    runner.step(1.0 / 60.0);
    supervise(&modules);
    assert!(registry.call("test", "later", &[]).is_err());
    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("rejected runtime extension command from 'rogue'")
    }));

    runner.bus().publish(Envelope {
        topic: Load::TOPIC.to_string(),
        sender: "menu".to_string(),
        correlation: None,
        payload: vec![0xff],
    });
    runner.step(1.0 / 60.0);
    supervise(&modules);
    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("could not decode extension command from 'menu'")
    }));

    runner.bus().publish(Envelope {
        topic: Load::TOPIC.to_string(),
        sender: "menu".to_string(),
        correlation: None,
        payload: Load { extension: "later" }.encode(),
    });
    runner.step(1.0 / 60.0);
    supervise(&modules);
    assert!(registry.call("test", "later", &[]).is_ok());

    std::fs::write(dir.join("levels/later.wasm"), b"not a component").unwrap();
    runner.bus().publish(Envelope {
        topic: Reload::TOPIC.to_string(),
        sender: "menu".to_string(),
        correlation: None,
        payload: Reload { extension: "later" }.encode(),
    });
    runner.step(1.0 / 60.0);
    supervise(&modules);
    assert!(
        registry.call("test", "later", &[]).is_ok(),
        "a failed commanded reload must keep the current instance running"
    );
    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("reload of 'later' failed, keeping the running instance")
    }));

    runner.bus().publish(Envelope {
        topic: Unload::TOPIC.to_string(),
        sender: "menu".to_string(),
        correlation: None,
        payload: Unload { extension: "later" }.encode(),
    });
    runner.step(1.0 / 60.0);
    supervise(&modules);
    assert!(registry.call("test", "later", &[]).is_err());

    drop(modules);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn a_missing_startup_extension_is_logged() {
    let sink = RecordingSink::new();
    let _engine = kernel()
        .extensions_dir(HELLO_DIR)
        .startup_extension("typo")
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();

    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("startup extension 'typo' is not in the catalog")
    }));
}

#[test]
fn build_skips_a_component_that_fails_to_load_without_failing_the_engine() {
    let dir = std::env::temp_dir().join("bones-kernel-test-bad-extension");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.wasm"), b"not a real component").unwrap();

    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let BuiltKernel { runner, .. } = kernel()
        .extensions_dir(&dir)
        .logger(logger)
        .build()
        .expect("a bad component must be skipped, not fail the whole engine");
    runner.step(1.0 / 60.0);

    std::fs::remove_dir_all(&dir).ok();

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("failed to load")),
        "expected a load failure to be logged, got {records:?}"
    );
}

#[test]
fn a_required_extension_that_fails_to_load_fails_build() {
    let dir = std::env::temp_dir().join("bones-kernel-test-required-bad");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.wasm"), b"not a real component").unwrap();

    let result = kernel()
        .extensions_dir(&dir)
        .required_extension("bad")
        .build();

    std::fs::remove_dir_all(&dir).ok();
    let err = result
        .err()
        .expect("a required load failure must fail build");
    assert!(
        err.to_string()
            .contains("required extension 'bad' failed to load"),
        "{err}"
    );
}

#[test]
fn a_required_extension_missing_from_the_catalog_fails_build() {
    let result = kernel()
        .extensions_dir(HELLO_DIR)
        .required_extension("typo")
        .build();

    let err = result
        .err()
        .expect("a missing required extension must fail build");
    assert!(
        err.to_string()
            .contains("required extension 'typo' is not in the catalog"),
        "{err}"
    );
}

#[test]
fn a_required_extension_loads_alongside_the_startup_allow_list() {
    let dir = std::env::temp_dir().join("bones-kernel-test-required-loads");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(format!("{HELLO_DIR}/hello_demo.wasm"), dir.join("app.wasm")).unwrap();
    std::fs::copy(
        format!("{HELLO_DIR}/hello_demo.wasm"),
        dir.join("menu.wasm"),
    )
    .unwrap();

    let BuiltKernel { registry, .. } = kernel()
        .extensions_dir(&dir)
        .startup_extension("menu")
        .required_extension("app")
        .build()
        .unwrap();

    assert!(registry.call("test", "menu", &[]).is_ok());
    assert!(registry.call("test", "app", &[]).is_ok());
    std::fs::remove_dir_all(&dir).ok();
}

sdl_test! { fn a_key_down_envelope_reaches_an_extension_through_a_real_window() {
    // Real SDL event *pumping* (Platform::poll_events) asserts on the
    // OS-level main thread inside SDL's own C code — a check test-mode
    // doesn't lift, and cargo test's worker threads aren't it. That exact
    // mechanism is already proven in isolation by core/platform's own test
    // suite. Here, publish the envelope directly to prove Kernel's wiring
    // (window + extension + subscription) without pumping real SDL events.
    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let BuiltKernel {
        runner, platform, ..
    } = kernel()
        .extensions_dir(KEYECHO_DEMO_DIR)
        .logger(logger)
        .window("test", 64, 64)
        .build()
        .expect("build examples/extensions/keyecho-demo first: cargo xtask example keyecho-demo");
    assert!(platform.is_some(), ".window() was set");

    runner.bus().publish(Envelope {
        topic: "input/key-down".to_string(),
        sender: "platform".to_string(),
        correlation: None,
        payload: b"A".to_vec(),
    });
    runner.step(1.0 / 60.0);

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("key pressed: A")),
        "expected keyecho to log the injected keypress, got {records:?}"
    );
}}

sdl_test! { fn a_mouse_down_envelope_reaches_an_extension_through_a_real_window() {
    // Same reasoning as the key-down test above: publish directly rather
    // than pumping a real SDL mouse event — that mechanism is proven in
    // isolation by core/platform's own tests.
    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let BuiltKernel {
        runner, platform, ..
    } = kernel()
        .extensions_dir(KEYECHO_DEMO_DIR)
        .logger(logger)
        .window("test", 64, 64)
        .build()
        .expect("build examples/extensions/keyecho-demo first: cargo xtask example keyecho-demo");
    assert!(platform.is_some(), ".window() was set");

    runner.bus().publish(Envelope {
        topic: "input/mouse-down".to_string(),
        sender: "platform".to_string(),
        correlation: None,
        payload: bones_engine_messages::input::MouseDown {
            button: 1,
            x: 10.0,
            y: 20.0,
        }
        .encode(),
    });
    runner.step(1.0 / 60.0);

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("mouse button 1 pressed at (10, 20)")),
        "expected keyecho to log the injected mouse-down, got {records:?}"
    );
}}

#[test]
fn audio_demo_loads_plays_music_and_reacts_to_a_key_press_through_a_real_audio_module() {
    // No window needed — audio doesn't touch the window-surface service.
    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let built = kernel()
        .extensions_dir(AUDIO_DEMO_DIR)
        .logger(logger)
        .module(bones_engine::audio::Audio::new())
        .build();
    // A headless machine (CI runners among them) has no output device, so
    // there is nothing to play through: report the skip rather than fail.
    let BuiltKernel { runner, .. } = match built {
        Ok(built) => built,
        Err(err) if is_no_audio_device(&format!("{err:?}")) => {
            eprintln!("skipped: this machine has no audio output device ({err:?})");
            return;
        }
        Err(err) => {
            panic!("{err:?} -- if the fixture is missing, run cargo xtask example audio-demo first")
        }
    };

    runner.step(1.0 / 60.0);

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("init: loaded sfx + music")),
        "expected audio_demo's init log (sfx/music loaded, music started), got {records:?}"
    );
    assert!(
        records.iter().all(|(_, _, msg)| !msg.contains("faulted")),
        "audio_demo must not fault against a real audio module, got {records:?}"
    );

    // The demo's on_message plays the SFX on any KeyDown — proves the
    // audio/play-sound path runs end to end. The audio module logs a sound
    // it cannot play, so a quiet log means it had the demo's sound.
    runner.bus().publish(Envelope {
        topic: "input/key-down".to_string(),
        sender: "platform".to_string(),
        correlation: None,
        payload: bones_engine_messages::input::KeyDown { key: "Space" }.encode(),
    });
    runner.step(1.0 / 60.0);
    runner.step(1.0 / 60.0); // the demo's reply has arrived by now

    let records = sink.records();
    assert!(
        records.iter().all(|(_, _, msg)| !msg.contains("sound ")),
        "audio must know the sound the demo plays, got {records:?}"
    );
}

#[test]
fn persistence_demo_state_survives_a_full_engine_rebuild() {
    // A full rebuild against the same save directory (not in-place hot
    // reload, which the kernel infrastructure's own supervisor already covers
    // elsewhere) — the closer analogue to what a player experiences when
    // they close and reopen the game.
    let dir = std::env::temp_dir().join("bones-persistence-demo-test-reload");
    std::fs::remove_dir_all(&dir).ok();

    let sink_a = RecordingSink::new();
    let BuiltKernel {
        runner: runner_a, ..
    } = kernel()
        .extensions_dir(PERSISTENCE_DEMO_DIR)
        .logger(Logger::new(Arc::new(sink_a.clone())))
        .saves_dir(&dir)
        .build()
        .expect("build examples/extensions/persistence-demo first: cargo xtask example persistence-demo");

    // dt=1.5 clears the demo's 1-second save throttle in a single tick;
    // the `persistence/save` it reactively publishes from inside that
    // tick is deferred-dispatch (ADR-015) though, so an extra cheap step
    // is what actually delivers it to Persistence's handler and writes
    // the file — same two-step pattern the sprite/renderer test already
    // documents for reactively-published messages.
    runner_a.step(1.5);
    runner_a.step(1.0 / 60.0);

    let records_a = sink_a.records();
    assert!(
        records_a
            .iter()
            .any(|(_, _, msg)| msg.contains("loaded counter = 0")),
        "a fresh save directory should load as counter 0, got {records_a:?}"
    );
    assert!(
        records_a
            .iter()
            .any(|(_, _, msg)| msg.contains("saved counter = 1")),
        "expected the first elapsed second to save counter 1, got {records_a:?}"
    );
    drop(runner_a);

    let sink_b = RecordingSink::new();
    let BuiltKernel {
        runner: runner_b, ..
    } = kernel()
        .extensions_dir(PERSISTENCE_DEMO_DIR)
        .logger(Logger::new(Arc::new(sink_b.clone())))
        .saves_dir(&dir)
        .build()
        .unwrap();

    runner_b.step(1.5);

    let records_b = sink_b.records();
    assert!(
        records_b.iter().any(|(_, _, msg)| msg.contains("loaded counter = 1")),
        "expected the second engine to load the first one's saved counter (1), not start over at 0, got {records_b:?}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

sdl_test! { fn a_window_with_no_renderer_or_module_is_not_dropped_with_the_service_registry() {
    // window-surface is now seeded into the registry unconditionally
    // (ADR-017, so a .module()-injected renderer can consume it too, not
    // just the built-in renderer) — this proves an unclaimed one is handed
    // back to `platform` instead of being dropped (and closing the window)
    // with the registry it briefly lived in.
    let BuiltKernel { mut platform, .. } = kernel()
        .window("test", 64, 64)
        .without_renderer()
        .build()
        .unwrap();

    assert!(
        platform.as_mut().unwrap().take_window().is_some(),
        "the window should still be available on `platform` when nothing claimed it"
    );
}}

sdl_test! { fn min_window_size_is_applied_to_the_built_platform_window() {
    let BuiltKernel { mut platform, .. } = kernel()
        .window("test", 64, 64)
        .without_renderer()
        .min_window_size(32, 16)
        .build()
        .unwrap();
    let window = platform
        .as_mut()
        .unwrap()
        .take_window()
        .expect("window should be available");

    assert_eq!(window.minimum_size(), (32, 16));
}}

sdl_test! { fn a_custom_module_can_consume_window_surface_without_renderer() {
    // The whole point of a generic service registry (ADR-017) over a
    // renderer-only shortcut: an embedder's own `.module(...)` replacement
    // renderer must be able to get the window the same way the built-in
    // one does, with `.without_renderer()` and no privileged access.
    struct WantsWindow(Arc<Mutex<bool>>);
    impl Handler for WantsWindow {
        fn handle(&mut self, _envelope: &Envelope) {}
    }
    impl Module for WantsWindow {
        fn name(&self) -> &str {
            "wants-window"
        }
        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            *self.0.lock().unwrap() = ctx.consume_service::<sdl3::video::Window>().is_some();
            Ok(())
        }
    }

    let got_window = Arc::new(Mutex::new(false));
    let BuiltKernel { .. } = kernel()
        .window("test", 64, 64)
        .without_renderer()
        .module(WantsWindow(got_window.clone()))
        .build()
        .unwrap();

    assert!(
        *got_window.lock().unwrap(),
        "expected the custom module to consume window-surface"
    );
}}

sdl_test! { fn a_real_extension_draws_a_sprite_through_a_real_renderer() {
    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));

    let engine = kernel()
        .extensions_dir(SPRITE_DEMO_DIR)
        .logger(logger)
        .window("test", 400, 300)
        .build()
        .expect("build examples/extensions/sprite-demo first: cargo xtask example sprite-demo");
    assert!(
        engine
            .modules
            .iter()
            .any(|module| module.lock().unwrap().name() == "renderer"),
        ".window() should register a module named renderer"
    );

    // First tick: gfx/load-sprite (queued during init) gets delivered.
    // Second: gfx/clear + gfx/draw-sprite (queued reactively from the
    // first tick's on-tick) get delivered — ADR-015's deferred dispatch.
    engine.runner.step(1.0 / 60.0);
    engine.present_frame();
    engine.runner.step(1.0 / 60.0);
    engine.present_frame();

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("sprite loaded")),
        "expected sprite_demo's init log, got {records:?}"
    );
    assert!(
        records
            .iter()
            .all(|(_, category, _)| category != "renderer"),
        "expected no renderer errors (bad PNG decode or unknown sprite id), got {records:?}"
    );
}}

#[test]
fn a_runaway_extension_is_quarantined_while_the_engine_keeps_running() {
    let dir = std::env::temp_dir().join("bones-kernel-test-runaway");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        format!("{HELLO_DIR}/hello_demo.wasm"),
        dir.join("hello.wasm"),
    )
    .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");
    std::fs::copy(
        format!("{RUNAWAY_DEMO_DIR}/runaway_demo.wasm"),
        dir.join("runaway_demo.wasm"),
    )
    .expect("build examples/extensions/runaway-demo first: cargo xtask example runaway-demo");

    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));
    let bus_events = Arc::new(Mutex::new(Vec::new()));
    let sink_events = bus_events.clone();

    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(&dir)
        // Short enough to keep the test quick, long enough that hello's
        // tick fits on a busy runner.
        .extension_call_timeout(Duration::from_secs(1))
        .logger(logger)
        .build()
        .unwrap();
    let watcher = runner.bus().register("watcher", move |e: &Envelope| {
        sink_events.lock().unwrap().push(e.clone());
    });
    watcher.subscribe(LifecycleEvent::TOPIC);

    // hello ticks fine; runaway_demo hangs for its whole time budget
    // (1 s here) before trapping — this call blocks that long, same as a real
    // runaway extension would stall one frame before the supervisor
    // catches it.
    runner.step(1.0 / 60.0);
    supervise(&modules);

    // A quarantined extension must be unreachable by direct send too, not
    // just off the bus -- otherwise Registry::call succeeds with a silent
    // empty reply instead of the error that Docs: Messaging design promises.
    assert_eq!(
        registry.call("test", "runaway_demo", b"hi"),
        Err(bones_engine::bus::SendError::UnknownEndpoint),
        "a quarantined extension must be unreachable via direct send"
    );

    // A second step must not hang again (quarantined, not called into) and
    // hello must still be ticking normally.
    runner.step(1.0 / 60.0);

    std::fs::remove_dir_all(&dir).ok();

    let records = sink.records();
    let hello_ticks = records
        .iter()
        .filter(|(_, category, msg)| category == "hello" && msg.contains("tick"))
        .count();
    assert_eq!(
        hello_ticks, 2,
        "expected hello to keep ticking normally, got {records:?}"
    );
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("'runaway_demo' faulted and was quarantined")),
        "expected a quarantine log line, got {records:?}"
    );

    let events: Vec<_> = bus_events
        .lock()
        .unwrap()
        .iter()
        .map(|e| {
            let message = LifecycleEvent::decode(&e.payload).unwrap();
            (message.event, message.extension.to_string())
        })
        .collect();
    assert!(
        events.contains(&(Event::Faulted, "runaway_demo".to_string())),
        "expected a Faulted lifecycle event, got {events:?}"
    );
}

#[cfg(all(feature = "web", target_os = "windows"))]
sdl_test! { fn web_and_renderer_share_a_real_window_and_register_the_web_endpoint() {
    use bones_engine_messages::web::{Command, OpenPanel, PanelOpened, PanelSource};

    let mut engine = kernel()
        .window("bones web composition", 160, 120)
        .web()
        .build()
        .unwrap();
    let opened = Arc::new(Mutex::new(Vec::new()));
    let captured = opened.clone();
    let endpoint = engine
        .runner
        .bus()
        .register("web-test-spy", move |envelope: &Envelope| {
            captured.lock().unwrap().push(envelope.clone());
        });
    endpoint.subscribe(PanelOpened::TOPIC);

    let reply = engine.registry.call(
        "dashboard",
        "web",
        &Command::Open(OpenPanel {
            panel: "main",
            source: PanelSource::Html("<!doctype html><title>dashboard</title>"),
        })
        .encode(),
    );
    engine.runner.bus().dispatch();

    assert_eq!(reply, Ok(Vec::new()));
    let opened = opened.lock().unwrap();
    let event = opened
        .iter()
        .find(|envelope| envelope.topic == PanelOpened::TOPIC)
        .map(|envelope| PanelOpened::decode(&envelope.payload).unwrap())
        .expect("web should publish confirmation after opening the native panel");
    assert_eq!((event.owner, event.panel), ("dashboard", "main"));
    drop(opened);

    engine.shutdown();
}}

#[cfg(all(feature = "web", target_os = "windows"))]
sdl_test! { fn a_headless_engine_can_repeatedly_attach_and_close_wry_presentation() {
    use bones_engine_messages::web::{Command, OpenPanel, PanelSource, ENDPOINT};
    use bones_engine::web::WryPresentation;

    let mut engine = kernel().build().unwrap();
    assert!(engine.is_headless());

    for cycle in 0..2 {
        let mut presentation = WryPresentation::open(
            engine.runner.bus().clone(),
            engine.registry.clone(),
            Logger::default(),
            format!("lazy web {cycle}"),
            160,
            120,
        )
        .unwrap();
        assert!(presentation.is_open());
        assert!(engine.registry.contains(ENDPOINT));

        let reply = engine.registry.call(
            "dashboard",
            ENDPOINT,
            &Command::Open(OpenPanel {
                panel: "main",
                source: PanelSource::Html("<!doctype html><title>lazy</title>"),
            })
            .encode(),
        );
        assert_eq!(reply, Ok(Vec::new()));
        assert!(!presentation.update());
        engine.runner.bus().dispatch();

        presentation.close();
        assert!(!presentation.is_open());
        assert!(!engine.registry.contains(ENDPOINT));
        assert!(engine.is_headless());
    }

    engine.shutdown();
}}

#[cfg(feature = "web")]
#[test]
fn web_without_a_window_is_a_build_error() {
    let error = match kernel().web().build() {
        Ok(_) => panic!("web must not build without a parent window"),
        Err(error) => error,
    };

    assert!(error.to_string().contains(".web() needs .window(...)"));
}

#[cfg(all(feature = "web", target_os = "windows"))]
sdl_test! { fn dashboard_and_metrics_exchange_push_pull_and_page_ipc() {
    let dir = std::env::temp_dir().join("bones-dashboard-integration");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(DASHBOARD_DEMO_WASM, dir.join("dashboard_demo.wasm"))
        .expect("build examples/extensions/dashboard-demo for wasm32-wasip2 first");
    std::fs::copy(METRICS_DEMO_WASM, dir.join("metrics_demo.wasm"))
        .expect("build examples/extensions/metrics-demo for wasm32-wasip2 first");

    let sink = RecordingSink::new();
    let mut engine = kernel()
        .extensions_dir(&dir)
        .logger(Logger::new(Arc::new(sink.clone())))
        .window("bones dashboard integration", 800, 600)
        .web()
        .build()
        .unwrap();

    // A deadline, not an iteration count: a cold WebView2 on a CI runner can
    // take seconds to load the page, and the loop exits as soon as both
    // acknowledgements arrive.
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        engine
            .platform
            .as_mut()
            .unwrap()
            .poll_events(engine.runner.bus(), "platform");
        engine.runner.step(0.1);
        supervise(&engine.modules);
        for module in &engine.modules {
            module.lock().unwrap().render();
        }
        let records = sink.records();
        let acknowledged_update = records
            .iter()
            .any(|(_, _, message)| message.contains("page acknowledged update"));
        let acknowledged_history = records
            .iter()
            .any(|(_, _, message)| message.contains("page acknowledged history"));
        if acknowledged_update && acknowledged_history {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    let records = sink.records();
    assert!(
        records
            .iter()
            .any(|(_, _, message)| message.contains("page acknowledged update")),
        "dashboard page never acknowledged a pushed metrics update: {records:?}"
    );
    assert!(
        records
            .iter()
            .any(|(_, _, message)| message.contains("history requested by dashboard")),
        "dashboard never made its direct pull request: {records:?}"
    );
    assert!(
        records
            .iter()
            .any(|(_, _, message)| message.contains("page acknowledged history")),
        "dashboard page never acknowledged the pulled history: {records:?}"
    );

    engine.shutdown();
    drop(engine);
    std::fs::remove_dir_all(&dir).ok();
}}

#[test]
fn a_flooding_extension_is_faulted_without_starving_its_peer() {
    let dir = std::env::temp_dir().join("bones-kernel-test-flood");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        format!("{HELLO_DIR}/hello_demo.wasm"),
        dir.join("hello.wasm"),
    )
    .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");
    std::fs::copy(
        format!("{FLOOD_DEMO_DIR}/flood_demo.wasm"),
        dir.join("flood_demo.wasm"),
    )
    .expect("build examples/extensions/flood-demo first: cargo xtask example flood-demo");

    let sink = RecordingSink::new();
    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(&dir)
        .extension_budget(bones_engine::bus::BudgetLimits {
            max_inbound: 8,
            max_publishes: 8,
        })
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();

    runner.step(1.0 / 60.0);
    supervise(&modules);
    runner.step(1.0 / 60.0);
    supervise(&modules);

    std::fs::remove_dir_all(&dir).ok();

    assert_eq!(
        registry.call("test", "flood_demo", &[]),
        Err(bones_engine::bus::SendError::UnknownEndpoint)
    );
    assert!(
        registry.call("test", "hello", &[]).is_ok(),
        "the healthy peer must remain reachable"
    );
    let records = sink.records();
    let hello_ticks = records
        .iter()
        .filter(|(_, category, message)| category == "hello" && message.contains("tick"))
        .count();
    assert_eq!(
        hello_ticks, 2,
        "the healthy peer must receive both frames, got {records:?}"
    );
    assert!(records.iter().any(|(_, _, message)| {
        message.contains("'flood_demo' faulted")
            && message.contains("(56 dropped)")
            && message.contains("max_publishes with")
            && !message.contains("max_inbound with")
    }));
}

#[test]
fn exceeding_the_publish_allowance_quarantines_with_drop_counters() {
    let sink = RecordingSink::new();
    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(HELLO_DIR)
        .extension_budget(bones_engine::bus::BudgetLimits {
            max_inbound: 4,
            max_publishes: 0,
        })
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();

    runner.bus().publish(Envelope {
        topic: bones_engine_messages::window::CloseRequested::TOPIC.to_string(),
        sender: "test".to_string(),
        correlation: None,
        payload: Vec::new(),
    });
    runner.bus().dispatch();
    supervise(&modules);

    assert_eq!(
        registry.call("test", "hello_demo", &[]),
        Err(bones_engine::bus::SendError::UnknownEndpoint)
    );
    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("'hello_demo' faulted")
            && message.contains("(1 dropped)")
            && message.contains("max_publishes with")
            && !message.contains("max_inbound with")
    }));
}

#[test]
fn exceeding_the_inbound_allowance_quarantines_with_drop_counters() {
    let sink = RecordingSink::new();
    let BuiltKernel {
        runner,
        registry,
        modules,
        ..
    } = kernel()
        .extensions_dir(HELLO_DIR)
        .extension_budget(bones_engine::bus::BudgetLimits {
            max_inbound: 1,
            max_publishes: 4,
        })
        .logger(Logger::new(Arc::new(sink.clone())))
        .build()
        .unwrap();
    for _ in 0..2 {
        runner.bus().publish(Envelope {
            topic: bones_engine_messages::window::CloseRequested::TOPIC.to_string(),
            sender: "test".to_string(),
            correlation: None,
            payload: Vec::new(),
        });
    }

    runner.bus().dispatch();
    supervise(&modules);

    assert_eq!(
        registry.call("test", "hello_demo", &[]),
        Err(bones_engine::bus::SendError::UnknownEndpoint)
    );
    assert!(sink.records().iter().any(|(_, _, message)| {
        message.contains("'hello_demo' faulted")
            && message.contains("(1 dropped)")
            && message.contains("max_inbound with")
            && !message.contains("max_publishes with")
    }));
}

/// Records every `Module`/`Handler` call it receives — proves `.module()`
/// runs the same init-then-subscribe-then-hook sequence a real module
/// (`renderer`) goes through, without needing SDL or a wasm fixture.
#[derive(Clone, Default)]
struct RecordingModule(Arc<Mutex<Vec<String>>>);

impl RecordingModule {
    fn calls(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl Handler for RecordingModule {
    fn handle(&mut self, envelope: &Envelope) {
        self.0
            .lock()
            .unwrap()
            .push(format!("handle:{}", envelope.topic));
    }
}

impl Module for RecordingModule {
    fn name(&self) -> &str {
        "recording"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.0.lock().unwrap().push("init".to_string());
        ctx.subscribe("test/topic");
        Ok(())
    }

    fn render(&mut self) {
        self.0.lock().unwrap().push("render".to_string());
    }

    fn present(&mut self) {
        self.0.lock().unwrap().push("present".to_string());
    }

    fn shutdown(&mut self) {
        self.0.lock().unwrap().push("shutdown".to_string());
    }

    fn respond(&mut self, sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        self.0.lock().unwrap().push(format!("respond:{sender}"));
        Some(payload.iter().rev().copied().collect())
    }
}

#[test]
fn a_custom_module_is_initialized_subscribed_and_hooked() {
    let module = RecordingModule::default();
    let dir = std::env::temp_dir().join("bones-runner-test-custom-module-hooks");
    let BuiltKernel {
        runner, modules, ..
    } = kernel()
        .module(module.clone())
        .saves_dir(&dir)
        .build()
        .unwrap();

    assert_eq!(
        modules.len(),
        2,
        "expected the custom module plus the unconditional persistence module"
    );
    assert_eq!(
        module.calls(),
        vec!["init"],
        "init should run at build time, before any message or hook"
    );

    runner.bus().publish(Envelope {
        topic: "test/topic".to_string(),
        sender: "test".to_string(),
        correlation: None,
        payload: Vec::new(),
    });
    runner.step(1.0 / 60.0);

    // `persistence` registers before every module.
    modules[1].lock().unwrap().render();
    modules[1].lock().unwrap().present();

    assert_eq!(
        module.calls(),
        vec!["init", "handle:test/topic", "render", "present"],
        "expected the subscription requested in init to be applied, and render/present to reach the same instance"
    );
}

/// Claims every event it is offered, recording that it saw one — an
/// interactive overlay reduced to the one behaviour ADR-008 is about.
#[derive(Clone)]
struct Overlay {
    name: &'static str,
    claims: bool,
    offered: Arc<Mutex<Vec<&'static str>>>,
}

impl Handler for Overlay {
    fn handle(&mut self, _envelope: &Envelope) {}
}

impl Module for Overlay {
    fn name(&self) -> &str {
        self.name
    }

    fn init(&mut self, _ctx: &mut ModuleContext) -> Result<(), String> {
        Ok(())
    }

    fn filter_event(&mut self, _event: &sdl3::event::Event) -> bool {
        self.offered.lock().unwrap().push(self.name);
        self.claims
    }
}

fn a_left_click() -> sdl3::event::Event {
    sdl3::event::Event::MouseButtonDown {
        timestamp: 0,
        window_id: 0,
        which: 0,
        mouse_btn: sdl3::mouse::MouseButton::Left,
        clicks: 1,
        x: 8.0,
        y: 8.0,
    }
}

#[test]
fn the_module_registered_last_is_offered_input_first() {
    // ADR-008 through the public builder rather than the kernel infrastructure helper:
    // whichever overlay an embedder composes *last* draws above the rest,
    // so it is the one that gets the click. Registering them the other way
    // round is how an embedder puts one underneath the other.
    let offered = Arc::new(Mutex::new(Vec::new()));
    let BuiltKernel { modules, .. } = kernel()
        .module(Overlay {
            name: "underneath",
            claims: true,
            offered: offered.clone(),
        })
        .module(Overlay {
            name: "on-top",
            claims: true,
            offered: offered.clone(),
        })
        .build()
        .unwrap();

    assert!(bones_engine::bus::offer_event(&modules, &a_left_click()));
    assert_eq!(
        *offered.lock().unwrap(),
        vec!["on-top"],
        "the module composed first sits underneath and must not see a click the one above it claimed"
    );
}

sdl_test! { fn an_injected_overlay_claims_a_click_above_ui_and_the_gfx_bus() {
    // The same rule against the real shipped composition: the renderer
    // and `.ui()` are sugar over `.module(...)`, so an overlay injected
    // after them is above them, and a click it claims reaches neither the
    // egui layer nor `input/*`.
    let offered = Arc::new(Mutex::new(Vec::new()));
    let BuiltKernel { modules, .. } = kernel()
        .window("test", 64, 64)
        .ui()
        .module(Overlay {
            name: "on-top",
            claims: true,
            offered: offered.clone(),
        })
        .build()
        .unwrap();

    assert!(
        bones_engine::bus::offer_event(&modules, &a_left_click()),
        "a claimed event never becomes an input/* message"
    );
    assert_eq!(
        *offered.lock().unwrap(),
        vec!["on-top"],
        "the overlay is above renderer and ui, so it is offered the click first"
    );
}}

#[test]
fn an_overlay_that_declines_lets_the_click_fall_through_to_input() {
    // The other half of the layer rule: an overlay that does not want the
    // event must not swallow it, so the gfx scene underneath still
    // receives it on `input/*`.
    let offered = Arc::new(Mutex::new(Vec::new()));
    let BuiltKernel { modules, .. } = kernel()
        .module(Overlay {
            name: "declines",
            claims: false,
            offered: offered.clone(),
        })
        .build()
        .unwrap();

    assert!(
        !bones_engine::bus::offer_event(&modules, &a_left_click()),
        "nothing claimed it, so platform still publishes input/*"
    );
    assert_eq!(*offered.lock().unwrap(), vec!["declines"]);
}

#[test]
fn a_custom_module_answers_a_direct_send_through_the_call_registry() {
    let module = RecordingModule::default();
    let BuiltKernel { registry, .. } = kernel().module(module.clone()).build().unwrap();

    let reply = registry
        .call("caller", "recording", b"abc")
        .expect("recording is registered");

    assert_eq!(
        reply, b"cba",
        "expected the module's own respond() reply, not a default/empty one"
    );
    assert_eq!(module.calls(), vec!["init", "respond:caller"]);
}

#[test]
fn a_changed_wasm_file_is_hot_reloaded_in_place() {
    let dir = std::env::temp_dir().join("bones-kernel-test-hot-reload");
    std::fs::create_dir_all(&dir).unwrap();
    let wasm_path = dir.join("level.wasm");
    std::fs::copy(format!("{HELLO_DIR}/hello_demo.wasm"), &wasm_path)
        .expect("build examples/extensions/hello-demo first: cargo xtask example hello-demo");

    let sink = RecordingSink::new();
    let logger = Logger::new(Arc::new(sink.clone()));
    let bus_events = Arc::new(Mutex::new(Vec::new()));
    let sink_events = bus_events.clone();

    let BuiltKernel {
        runner,
        registry: _,
        modules,
        ..
    } = kernel()
        .extensions_dir(&dir)
        .logger(logger)
        .build()
        .unwrap();
    let watcher = runner.bus().register("watcher", move |e: &Envelope| {
        sink_events.lock().unwrap().push(e.clone());
    });
    watcher.subscribe(LifecycleEvent::TOPIC);
    watcher.subscribe("hello/cleanup");
    runner.step(1.0 / 60.0);

    // "Edit" the file: same bytes, but a deliberately later mtime so the
    // supervisor's polling notices — a real edit's mtime is real-clock-
    // later too, this just avoids a flaky sleep in the test.
    let original_mtime = std::fs::metadata(&wasm_path).unwrap().modified().unwrap();
    let file = std::fs::File::options()
        .write(true)
        .open(&wasm_path)
        .unwrap();
    file.set_modified(original_mtime + Duration::from_secs(1))
        .unwrap();
    drop(file);

    supervise(&modules);
    runner.step(1.0 / 60.0);

    std::fs::remove_dir_all(&dir).ok();

    let records = sink.records();
    let init_count = records
        .iter()
        .filter(|(_, category, msg)| category == "level" && msg.contains("init"))
        .count();
    assert_eq!(
        init_count, 2,
        "expected init to run again for the reloaded instance, got {records:?}"
    );
    assert_eq!(
        records
            .iter()
            .filter(|(_, category, msg)| category == "level" && msg.contains("shutdown"))
            .count(),
        1,
        "file reload must shut down the old instance exactly once: {records:?}"
    );
    assert!(
        records
            .iter()
            .any(|(_, _, msg)| msg.contains("reloaded 'level'")),
        "expected a reload confirmation, got {records:?}"
    );

    assert_eq!(
        bus_events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.topic == "hello/cleanup" && e.payload == b"complete")
            .count(),
        1,
        "file reload must preserve cleanup publications"
    );
    let events: Vec<_> = bus_events
        .lock()
        .unwrap()
        .iter()
        .filter(|e| e.topic == LifecycleEvent::TOPIC)
        .map(|e| {
            let message = LifecycleEvent::decode(&e.payload).unwrap();
            (message.event, message.extension.to_string())
        })
        .collect();
    assert!(
        events.contains(&(Event::Loaded, "level".to_string())),
        "expected a Loaded lifecycle event, got {events:?}"
    );
    assert!(
        events.contains(&(Event::Reloading, "level".to_string())),
        "expected a Reloading lifecycle event, got {events:?}"
    );
    assert!(
        events.contains(&(Event::Reloaded, "level".to_string())),
        "expected a Reloaded lifecycle event, got {events:?}"
    );
}

/// Whether an audio start-up error means the machine has no usable output
/// device: cpal words it differently per platform, so headless Windows and
/// Linux runners each produce one of these.
fn is_no_audio_device(error: &str) -> bool {
    [
        "Cannot find the default audio output device",
        "The requested device is no longer available",
    ]
    .iter()
    .any(|phrase| error.contains(phrase))
}

/// Reports a click whenever it is drawn, so a test needs no pointer.
struct AlwaysClicked;

impl bones_engine::ui::Kind for AlwaysClicked {
    type Props = bones_engine::messages::ui::kinds::Label;

    fn draw(
        &self,
        ui: &mut bones_engine::ui::egui::Ui,
        id: u32,
        props: Self::Props,
        cx: &mut bones_engine::ui::DrawContext<'_>,
    ) {
        ui.label(props.text);
        cx.emit(bones_engine::ui::Event::Clicked { id });
    }
}

/// A native screen holding one widget, recording what it is told.
struct OneButton {
    seen: Arc<Mutex<Vec<bones_engine::ui::Event>>>,
}

impl bones_engine::ui::UiView for OneButton {
    fn on_event(&mut self, event: bones_engine::ui::Event) {
        self.seen.lock().unwrap().push(event);
    }

    fn view(
        &mut self,
        _frame: &mut bones_engine::ui::Frame<'_>,
    ) -> bones_engine::messages::ui::Spec {
        use bones_engine::messages::ui::{kinds::Label, Root, Spec, WidgetProps};
        Spec {
            root: Root::Screen,
            body: Label { text: "go".into() }.node(3),
        }
    }
}

sdl_test! { fn a_native_view_with_a_custom_kind_runs_through_the_builder() {
    // The whole native door as an embedder composes it: a custom kind
    // registered on the builder, a view module after the ui module, and
    // the view's events arriving through the `ui` service frame by frame.
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut built = kernel()
        .window("test", 64, 64)
        .ui_kind(AlwaysClicked)
        .module(bones_engine::ui::ViewModule::new(
            "app",
            OneButton { seen: seen.clone() },
        ))
        .build()
        .unwrap();

    for _ in 0..3 {
        built.step(1.0 / 60.0);
        built.present_frame();
    }

    let seen = seen.lock().unwrap();
    assert!(
        seen.iter().all(|e| *e == bones_engine::ui::Event::Clicked { id: 3 }) && seen.len() >= 2,
        "{seen:?}"
    );
}}

#[test]
fn two_modules_with_one_name_fail_the_build_before_the_second_starts() {
    let dir = std::env::temp_dir().join("bones-runner-test-duplicate-module-name");
    let second = RecordingModule::default();
    let error = match kernel()
        .module(RecordingModule::default())
        .module(second.clone())
        .saves_dir(&dir)
        .build()
    {
        Ok(_) => panic!("a second module named 'recording' must not build"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("'recording'"), "got {error}");
    assert!(second.calls().is_empty(), "its init must not have run");
}

#[test]
fn a_module_cannot_take_the_name_of_a_kernel_endpoint() {
    let dir = std::env::temp_dir().join("bones-runner-test-kernel-module-name");
    let built = kernel()
        .module(Overlay {
            name: "persistence",
            claims: false,
            offered: Arc::default(),
        })
        .saves_dir(&dir)
        .build();
    assert!(built.is_err());
}

/// Asks the storage endpoints for its state and a file while it starts.
struct LoadsInInit(Arc<Mutex<Vec<Vec<u8>>>>);

impl Handler for LoadsInInit {
    fn handle(&mut self, _envelope: &Envelope) {}
}

impl Module for LoadsInInit {
    fn name(&self) -> &str {
        "loads-in-init"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        let registry = ctx.get_service::<Registry>().ok_or("no registry")?;
        for (endpoint, payload) in [("persistence", &b""[..]), ("files", b"level.txt")] {
            let reply = registry
                .call("loads-in-init", endpoint, payload)
                .map_err(|error| format!("{endpoint}: {error:?}"))?;
            self.0.lock().unwrap().push(reply);
        }
        Ok(())
    }
}

#[test]
fn a_module_loads_saved_state_and_granted_files_in_init() {
    let dir = std::env::temp_dir().join("bones-runner-test-load-in-init");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("loads-in-init.bin"), b"kept").unwrap();
    std::fs::write(dir.join("level.txt"), b"level").unwrap();
    let loaded = Arc::new(Mutex::new(Vec::new()));

    kernel()
        .module(LoadsInInit(loaded.clone()))
        .saves_dir(&dir)
        .files_root(&dir)
        .build()
        .unwrap();

    assert_eq!(
        *loaded.lock().unwrap(),
        [b"kept".to_vec(), b"level".to_vec()]
    );
}

/// Finds its logger instead of being given one.
struct LogsInInit;

impl Handler for LogsInInit {
    fn handle(&mut self, _envelope: &Envelope) {}
}

impl Module for LogsInInit {
    fn name(&self) -> &str {
        "logs-in-init"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        let logger = ctx.get_service::<Logger>().ok_or("no logger")?;
        logger.info("logs-in-init", "ready");
        Ok(())
    }
}

#[test]
fn a_module_finds_the_logger_of_the_composition() {
    let log = RecordingSink::new();
    kernel()
        .logger(Logger::new(Arc::new(log.clone())))
        .module(LogsInInit)
        .saves_dir(std::env::temp_dir().join("bones-runner-test-logger-service"))
        .build()
        .unwrap();

    assert!(format!("{:?}", log.records()).contains("logs-in-init"));
}
