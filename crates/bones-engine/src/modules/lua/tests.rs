//! Headless: a bus, a registry, and the host, driven frame by frame.
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::infra::bus::{Bus, Envelope, Module, ModuleContext, Registry, ServiceRegistry};
use crate::infra::logging::Logger;

use crate::modules::lua::{GuestState, LuaControl, LuaHost, Permissions};

/// What the recorder heard: topic, sender, payload.
type Heard = Arc<Mutex<Vec<(String, String, Vec<u8>)>>>;

struct World {
    bus: Bus,
    registry: Registry,
    host: LuaHost,
    control: LuaControl,
    heard: Heard,
    _dir: tempfile::TempDir,
}

fn write(dir: &Path, name: &str, file: &str, source: &str) {
    std::fs::create_dir_all(dir.join(name)).unwrap();
    std::fs::write(dir.join(name).join(file), source).unwrap();
}

fn world(guests: &[(&str, &str)], configure: impl FnOnce(LuaHost) -> LuaHost) -> World {
    let dir = tempfile::tempdir().unwrap();
    for (name, source) in guests {
        write(dir.path(), name, "init.lua", source);
    }
    let bus = Bus::new();
    let registry = Registry::new();
    let heard: Heard = Arc::default();
    let sink = heard.clone();
    let recorder = bus.register("recorder", move |envelope: &Envelope| {
        sink.lock().unwrap().push((
            envelope.topic.clone(),
            envelope.sender.clone(),
            envelope.payload.clone(),
        ));
    });
    recorder.subscribe("test/*");
    std::mem::forget(recorder);
    let mut host = configure(
        LuaHost::new(Logger::default())
            .guests_dir(dir.path())
            .default_permissions(Permissions::all())
            .budgets(Duration::from_millis(200), Duration::from_millis(50)),
    );
    let control = host.control();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    services.provide(registry.clone()).unwrap();
    host.init(&mut ModuleContext::new(&mut services)).unwrap();
    World {
        bus,
        registry,
        host,
        control,
        heard,
        _dir: dir,
    }
}

impl World {
    fn frame(&mut self) {
        self.bus.begin_frame();
        self.host.before_tick();
        self.bus.dispatch();
        self.host.after_tick();
        self.bus.dispatch();
    }

    fn state(&self, name: &str) -> (GuestState, Option<String>) {
        let record = self
            .control
            .records()
            .into_iter()
            .find(|record| record.name == name)
            .unwrap();
        (record.state, record.last_error)
    }

    fn heard_topics(&self) -> Vec<String> {
        self.heard
            .lock()
            .unwrap()
            .iter()
            .map(|h| h.0.clone())
            .collect()
    }

    fn dir(&self) -> &Path {
        self._dir.path()
    }
}

#[test]
fn named_event_listener_matches_prefix_and_receives_json_data() {
    use bones_engine_messages::{EncodeMessage, Message};
    let mut world = world(
        &[(
            "listener",
            r#"
        function init()
            bones.on_event("door.*", function(event)
                bones.publish("test/matched", event.name .. ":" .. event.entity .. ":" .. event.data.value)
            end)
        end
    "#,
        )],
        |host| host,
    );
    let event = bones_engine_messages::game::Event {
        name: "door.opened",
        entity: 7,
        data: r#"{"value":3}"#,
    };
    world.bus.publish(Envelope {
        topic: bones_engine_messages::game::Event::TOPIC.into(),
        sender: "test".into(),
        payload: event.encode(),
    });
    world.frame();
    let heard = world.heard.lock().unwrap();
    assert!(heard
        .iter()
        .any(|(topic, _, payload)| topic == "test/matched" && payload == b"door.opened:7:3"));
}

#[test]
fn query_uses_the_game_core_endpoint_and_decodes_its_reply() {
    struct Query;
    impl crate::infra::bus::Respond for Query {
        fn respond(&self, _: &str, payload: &[u8]) -> Option<Vec<u8>> {
            let request: serde_json::Value = serde_json::from_slice(payload).unwrap();
            assert_eq!(request["entity"], 7);
            Some(br#"{"score":{"value":3}}"#.to_vec())
        }
    }
    let mut world = world(
        &[(
            "reader",
            r#"
        function init() bones.subscribe("test/read") end
        function on_message(topic)
            if topic == "test/read" then
                local result = bones.query({entity = 7})
                bones.publish("test/result", tostring(result.score.value))
            end
        end
    "#,
        )],
        |host| host,
    );
    world.registry.insert("game-core", Arc::new(Query));
    world.bus.publish(Envelope {
        topic: "test/read".into(),
        sender: "test".into(),
        payload: Vec::new(),
    });
    world.frame();
    world.frame();
    assert!(world
        .heard
        .lock()
        .unwrap()
        .iter()
        .any(|(topic, _, payload)| topic == "test/result" && payload == b"3"));
}

#[test]
fn init_publishes_and_config_is_read() {
    let mut world = world(&[], |host| host);
    write(world.dir(), "a", "config.lua", "return { gap = 8 }");
    write(
        world.dir(),
        "a",
        "init.lua",
        "function init() bones.publish('test/gap', tostring(config.gap)) end",
    );
    world.control.reload_all();
    world.control.start("a");
    world.frame();
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    assert!(
        heard.contains(&("test/gap".into(), "a".into(), b"8".to_vec())),
        "{heard:?}"
    );
    assert_eq!(world.state("a").0, GuestState::Running);
}

#[test]
fn settings_overlay_config_and_keep_what_they_do_not_name() {
    let mut world = world(&[], |host| {
        host.config("a", serde_json::json!({ "border": { "width": 5 } }))
    });
    write(
        world.dir(),
        "a",
        "config.lua",
        "return { gap = 8, border = { width = 1, color = 'x' } }",
    );
    write(
        world.dir(),
        "a",
        "init.lua",
        "function init() bones.publish('test/c', config.gap .. config.border.width .. config.border.color) end",
    );
    world.control.reload_all();
    world.control.start("a");
    world.frame();
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    assert!(
        heard.contains(&("test/c".into(), "a".into(), b"85x".to_vec())),
        "{heard:?}"
    );
}

#[test]
fn on_message_reply_answers_a_direct_send() {
    let world = world(
        &[(
            "echo",
            "function on_message(t, s, p) return 'got ' .. p end",
        )],
        |h| h,
    );
    let reply = world.registry.call("tester", "echo", b"hi").unwrap();
    assert_eq!(reply, b"got hi");
}

#[test]
fn tables_are_published_as_json() {
    let mut world = world(
        &[(
            "j",
            "function init() bones.publish('test/j', { x = 1 }) end",
        )],
        |h| h,
    );
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    assert_eq!(heard[0].2, br#"{"x":1}"#.to_vec());
}

#[test]
fn a_core_topic_is_encoded_from_a_table_in_the_wire_format() {
    let mut world = world(
        &[(
            "e",
            "function init() bones.publish('test/j', bones.messages.encode('tray/selected', { id = 'show' })) end",
        )],
        |h| h,
    );
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    assert_eq!(heard[0].2, [4, 0, b's', b'h', b'o', b'w']);
}

#[test]
fn a_core_payload_decodes_to_a_table_and_nil_when_malformed() {
    let mut world = world(
        &[(
            "d",
            r#"function init()
                local fields = bones.messages.decode('tray/selected', bones.messages.encode('tray/selected', { id = 'q' }))
                local bad = bones.messages.decode('tray/selected', 'x')
                local private = bones.messages.decode('ui/d/clicked', '\7\0\0\0')
                bones.publish('test/j', fields.id .. tostring(bad) .. private.id)
            end"#,
        )],
        |h| h,
    );
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    assert_eq!(heard[0].2, b"qnil7".to_vec());
}

#[test]
fn a_runaway_loop_is_quarantined_and_others_keep_running() {
    let mut world = world(
        &[
            ("loop", "function init() bones.subscribe('test/go') end function on_message() while true do end end"),
            ("calm", "function on_message(t, s, p) return 'ok' end"),
        ],
        |h| h,
    );
    world.bus.publish(Envelope {
        topic: "test/go".into(),
        sender: "tester".into(),
        payload: Vec::new(),
    });
    world.frame();
    let (state, error) = world.state("loop");
    assert_eq!(state, GuestState::Faulted);
    assert!(error.unwrap().contains("time budget exceeded"));
    assert_eq!(world.registry.call("tester", "calm", b"").unwrap(), b"ok");
}

#[test]
fn a_failed_reload_keeps_the_running_instance_and_names_the_line() {
    let mut world = world(&[("t", "function on_message() return 'v1' end")], |h| h);
    write(
        world.dir(),
        "t",
        "init.lua",
        "function on_message()\n  return 'v2' +\nend",
    );
    world.control.reload_all();
    world.frame();
    let (state, error) = world.state("t");
    assert_eq!(state, GuestState::Running);
    assert!(
        error.as_deref().unwrap_or("").contains("t/init.lua:3"),
        "{error:?}"
    );
    assert_eq!(world.registry.call("tester", "t", b"").unwrap(), b"v1");

    write(
        world.dir(),
        "t",
        "init.lua",
        "function on_message() return 'v2' end",
    );
    world.control.reload_all();
    world.frame();
    assert_eq!(world.state("t"), (GuestState::Running, None));
    assert_eq!(world.registry.call("tester", "t", b"").unwrap(), b"v2");
}

#[test]
fn a_runtime_error_names_the_file_and_line() {
    let mut world = world(&[("e", "function init() bones.subscribe('test/go') end\nfunction on_message()\n  error('boom')\nend")], |h| h);
    world.bus.publish(Envelope {
        topic: "test/go".into(),
        sender: "tester".into(),
        payload: Vec::new(),
    });
    world.frame();
    let (state, error) = world.state("e");
    assert_eq!(state, GuestState::Faulted);
    assert!(error.unwrap().contains("e/init.lua:3: boom"));
}

#[test]
fn only_granted_topics_and_endpoints_are_reached() {
    let world_source = "function init()
        bones.publish('test/secret', 'x')
        bones.publish('test/open', 'y')
        local reply, err = bones.send('echo', 'z')
        bones.publish('test/send', err or 'sent')
    end";
    let mut world = world(
        &[
            ("echo", "function on_message() return 'e' end"),
            ("z", world_source),
        ],
        |host| host.permissions("z", Permissions::none().publish(["test/open", "test/send"])),
    );
    world.frame();
    let heard = world.heard.lock().unwrap().clone();
    let topics: Vec<&str> = heard.iter().map(|h| h.0.as_str()).collect();
    assert!(!topics.contains(&"test/secret"));
    assert!(topics.contains(&"test/open"));
    let send = heard.iter().find(|h| h.0 == "test/send").unwrap();
    assert_eq!(send.2, b"unknown-endpoint");
}

#[test]
fn stop_runs_shutdown_and_releases_the_endpoint() {
    let mut world = world(
        &[("s", "function shutdown() bones.publish('test/bye', '') end")],
        |h| h,
    );
    world.control.stop("s");
    world.frame();
    assert!(world.heard_topics().contains(&"test/bye".to_string()));
    assert!(!world.registry.contains("s"));
    assert_eq!(world.state("s").0, GuestState::Stopped);
}

#[test]
fn startup_list_holds_other_guests_until_started() {
    let mut world = world(
        &[
            ("a", "function on_message() return 'a' end"),
            ("b", "function on_message() return 'b' end"),
        ],
        |host| host.startup(["a".to_string()]),
    );
    assert!(!world.registry.contains("b"));
    world.control.start("b");
    world.frame();
    assert_eq!(world.registry.call("tester", "b", b"").unwrap(), b"b");
}

#[test]
fn json_helpers_round_trip() {
    let source = "function on_message(t, s, p)
        local v = bones.json.decode(p)
        return bones.json.encode({ doubled = v.n * 2 })
    end";
    let world = world(&[("j", source)], |h| h);
    let reply = world.registry.call("tester", "j", br#"{"n":21}"#).unwrap();
    assert_eq!(reply, br#"{"doubled":42}"#);
}

#[test]
fn whole_numbers_are_written_as_integers() {
    let source =
        "function on_message() return bones.json.encode({ w = 400, h = 2.5, list = { 1, 2 } }) end";
    let world = world(&[("n", source)], |h| h);
    let reply = String::from_utf8(world.registry.call("tester", "n", b"").unwrap()).unwrap();
    assert!(
        reply.contains(r#""w":400"#) && reply.contains(r#""h":2.5"#) && reply.contains("[1,2]"),
        "{reply}"
    );
}

/// Every shipped conformance vector decodes to a table and encodes back to
/// the same bytes through `bones.messages`, as the TypeScript codec is checked.
#[test]
fn bones_messages_matches_the_conformance_vectors() {
    use bones_engine_messages::VECTORS;
    let lua = mlua::Lua::new();
    let mut checked = 0;
    for line in VECTORS.lines() {
        let mut parts = line.split_whitespace();
        let (Some(topic), Some(hex)) = (parts.next(), parts.next()) else {
            continue;
        };
        if line.starts_with('#') || !topic.contains('/') {
            continue;
        }
        let bytes: Vec<u8> = if hex == "-" {
            Vec::new()
        } else {
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        };
        let fields = super::guest::decode_payload(&lua, topic, &bytes)
            .unwrap_or_else(|| panic!("{topic} did not decode: {line}"));
        let again = super::guest::encode_payload(&lua, topic, fields)
            .unwrap_or_else(|e| panic!("{topic} did not encode: {e}"));
        assert_eq!(again, bytes, "{line}");
        checked += 1;
    }
    assert!(checked > 100, "only {checked} vectors were checked");
}

#[test]
fn lua_require_loads_from_guest_folder_and_blocks_escape() {
    let temp = tempfile::tempdir().unwrap();
    // A Lua file outside the guest's folder that must never be reachable.
    std::fs::write(temp.path().join("secret.lua"), "return 'escaped'").unwrap();
    let guest_dir = temp.path().join("guests").join("demo");
    std::fs::create_dir_all(&guest_dir).unwrap();
    std::fs::write(
        guest_dir.join("helpers.lua"),
        "local count = 0; return { inc = function() count = count + 1; return count end }",
    )
    .unwrap();
    std::fs::write(
        guest_dir.join("init.lua"),
        r#"
function on_message(t, s, p)
    if p == "local" then
        local a = require("helpers")
        local b = require("helpers")
        return tostring(a.inc()) .. "," .. tostring(b.inc())
    elseif p == "pkg" then
        return tostring(package)
    elseif p == "dotdot" then
        local ok = pcall(function() return require("../../secret") end)
        return tostring(ok)
    elseif p == "abs" then
        local ok = pcall(function() return require("/etc/passwd") end)
        return tostring(ok)
    elseif p == "backslash" then
        local ok = pcall(function() return require("..\\..\\secret") end)
        return tostring(ok)
    end
end
"#,
    )
    .unwrap();

    let bus = Bus::new();
    let registry = Registry::new();
    let mut host = LuaHost::new(Logger::default()).guests_dir(temp.path().join("guests"));
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    services.provide(registry.clone()).unwrap();
    host.init(&mut ModuleContext::new(&mut services)).unwrap();

    assert_eq!(registry.call("t", "demo", b"local").unwrap(), b"1,2");
    assert_eq!(registry.call("t", "demo", b"pkg").unwrap(), b"nil");
    assert_eq!(registry.call("t", "demo", b"dotdot").unwrap(), b"false");
    assert_eq!(registry.call("t", "demo", b"abs").unwrap(), b"false");
    assert_eq!(registry.call("t", "demo", b"backslash").unwrap(), b"false");
}

/// The logger's sink is held by the guest, so its count shows whether the
/// instance still exists.
#[test]
fn a_stopped_guest_is_freed() {
    let sink = Arc::new(crate::infra::logging::RecordingSink::new());
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "s", "init.lua", "bones.subscribe('test/x')");
    let bus = Bus::new();
    let mut host = LuaHost::new(Logger::new(sink.clone())).guests_dir(dir.path());
    let control = host.control();
    let before = Arc::strong_count(&sink);
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    services.provide(Registry::new()).unwrap();
    host.init(&mut ModuleContext::new(&mut services)).unwrap();
    assert!(Arc::strong_count(&sink) > before);

    control.stop("s");
    host.before_tick();

    assert_eq!(Arc::strong_count(&sink), before);
}

#[test]
fn a_guest_does_not_outlive_permissions_it_cannot_reload_with() {
    let source = "function init()
        bones.subscribe('test/go')
        if config.stubborn and bones.send('an-echo', '') == nil then error('I stay') end
    end
    function on_message() return 'old' end";
    let mut world = world(
        &[
            ("an-echo", "function on_message() return 'e' end"),
            ("clingy", source),
        ],
        |host| host.config("clingy", serde_json::json!({ "stubborn": true })),
    );
    assert_eq!(world.state("clingy"), (GuestState::Running, None));

    world.control.set_permissions("clingy", Permissions::none());
    world.frame();

    let (state, error) = world.state("clingy");
    assert_eq!(state, GuestState::Faulted);
    assert!(error.unwrap().contains("new permissions"));
    assert!(!world.registry.contains("clingy"));
}

#[test]
fn a_guest_cannot_take_a_name_in_use_or_of_the_engine() {
    let source = "function on_message() return 'guest' end";
    let world = world(
        &[("devtools", source), ("Upper", source), ("fine", source)],
        |host| host,
    );
    for (name, reason) in [("devtools", "belongs to the engine"), ("Upper", "a to z")] {
        let (state, error) = world.state(name);
        assert_eq!(state, GuestState::Faulted, "{name}");
        assert!(error.unwrap().contains(reason), "{name}");
        assert!(!world.registry.contains(name), "{name}");
    }
    assert_eq!(world.state("fine"), (GuestState::Running, None));
}

/// Runs `source` as the guest `demo` beside a real `persistence` endpoint.
fn with_saves(source: &str, read_only: bool, permissions: Permissions) -> (Registry, World) {
    let saves = tempfile::tempdir().unwrap();
    let mut services = ServiceRegistry::new();
    let mut persistence = crate::infra::persistence::Persistence::new(saves.path(), read_only);
    persistence
        .init(&mut ModuleContext::new(&mut services))
        .unwrap();
    let world = world(&[("demo", source)], |host| {
        host.permissions("demo", permissions)
            .budgets(Duration::from_secs(5), Duration::from_secs(5))
    });
    let registry = world.registry.clone();
    registry.insert("persistence", Arc::new(Answering(Mutex::new(persistence))));
    std::mem::forget(saves);
    (registry, world)
}

struct Answering(Mutex<crate::infra::persistence::Persistence>);

impl crate::infra::bus::Respond for Answering {
    fn respond(&self, sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        self.0.lock().unwrap().respond(sender, payload)
    }
}

const SAVES: &str = "function on_message(topic, sender, payload)
    if payload == 'save' then
        local ok, err = bones.save_state('level 3')
        return tostring(ok) .. ' ' .. tostring(err)
    end
    local state, err = bones.load_state()
    return tostring(state) .. ' ' .. tostring(err)
end";

fn text(reply: Vec<u8>) -> String {
    String::from_utf8(reply).unwrap()
}

#[test]
fn a_guest_saves_and_loads_its_state() {
    let (registry, _world) = with_saves(SAVES, false, Permissions::none().saved_state());
    assert_eq!(text(registry.call("t", "demo", b"load").unwrap()), " nil");
    assert_eq!(
        text(registry.call("t", "demo", b"save").unwrap()),
        "true nil"
    );
    assert_eq!(
        text(registry.call("t", "demo", b"load").unwrap()),
        "level 3 nil"
    );
}

#[test]
fn a_guest_learns_why_its_state_is_not_saved() {
    let (registry, _world) = with_saves(SAVES, true, Permissions::none().saved_state());
    let reply = text(registry.call("t", "demo", b"save").unwrap());
    assert!(
        reply.starts_with("nil") && reply.contains("read-only"),
        "{reply}"
    );

    let (registry, _world) = with_saves(SAVES, false, Permissions::none());
    for request in [&b"save"[..], b"load"] {
        let reply = text(registry.call("t", "demo", request).unwrap());
        assert_eq!(reply, "nil unknown-endpoint");
    }
}

#[test]
fn require_refuses_a_cycle_a_drive_and_a_link_out_of_the_folder() {
    let source = "function on_message(topic, sender, module)
        local ok, err = pcall(require, module)
        return tostring(ok) .. ' ' .. tostring(err)
    end";
    let world = world(&[("demo", source)], |host| {
        // Reading files may take longer than a call's budget here.
        host.budgets(Duration::from_secs(5), Duration::from_secs(5))
    });
    write(world.dir(), "demo", "a.lua", "return require('b')");
    write(world.dir(), "demo", "b.lua", "return require('a')");
    let ask = |module: &str| text(world.registry.call("t", "demo", module.as_bytes()).unwrap());
    let cycle = ask("a");
    assert!(
        cycle.starts_with("false") && cycle.contains("cyclic"),
        "{cycle}"
    );
    assert!(ask("C:evil").contains("outside the guest folder"));

    #[cfg(unix)]
    {
        let secret = world.dir().join("secret.lua");
        std::fs::write(&secret, "return 'escaped'").unwrap();
        std::os::unix::fs::symlink(&secret, world.dir().join("demo/link.lua")).unwrap();
        assert!(ask("link").contains("outside the guest folder"));
    }
}
