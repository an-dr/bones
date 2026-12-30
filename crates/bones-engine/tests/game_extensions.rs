//! The game engine extended from outside its crates, natively and from Lua
//! (ADR-061). Headless: the parts here need no window.

#![cfg(all(feature = "lua", feature = "game-behaviours", feature = "game-effects"))]

use std::sync::{Arc, Mutex};

use bones_engine::bus::{Endpoint, Envelope};
use bones_engine::game_engine::behaviours::{Behaviour, BehaviourCtx, VelocityProposal};
use bones_engine::game_engine::GameEngine;
use bones_engine::logging::Logger;
use bones_engine::lua::{LuaHost, Permissions};
use bones_engine::messages::game::Event;
use bones_engine::messages::game_core::{
    BodyKind, EntityOp, EntityOpMessage, PhysicsWorlds, Shape, Sprite,
};
use bones_engine::messages::game_effects::Play;
use bones_engine::messages::gfx::{DrawRect, DrawSprite};
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};
use bones_engine::{BuiltKernel, Kernel};
use serde_json::Value;

const SCRIPT: &str = r#"
function init()
    bones.behaviour("drift", {
        moves = true,
        configure = function(params)
            if type(params.speed) ~= "number" then
                return "speed must be a number"
            end
        end,
        tick = function(ctx, dt)
            ctx:propose(ctx.params.speed, 0, 5)
        end,
        event = function(ctx, event)
            if event.name == "poke" and event.entity == ctx.entity then
                -- Reads the component back through the public query.
                local mine = bones.query({ entity = ctx.entity })
                ctx:emit("poked", ctx.entity, { score = mine.score.value })
            end
        end,
    })
    bones.effect("blink", {
        draw = function(memory)
            return { { x = 1, y = 2, w = 3, h = 4, color = { 9, 8, 7, 6 }, layer = 9, screen = true } }
        end,
    })
end
"#;

/// A behaviour this crate owns, reading a typed component it registered.
#[derive(Default)]
struct Boost;

#[derive(serde::Deserialize)]
struct Score {
    value: u32,
}

impl Behaviour for Boost {
    fn configure(&mut self, _: &Value) -> Result<(), String> {
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, _: f32) {
        let speed = ctx.components.and_then(|store| {
            store
                .read()
                .ok()?
                .get_typed::<Score>(entity, "score")
                .map(|s| s.value)
        });
        if let Some(speed) = speed {
            ctx.propose_velocity(VelocityProposal {
                priority: 1,
                vx: 0.0,
                vy: speed as f32,
            });
        }
    }
}

struct Game {
    kernel: BuiltKernel,
    heard: Arc<Mutex<Vec<Envelope>>>,
    _listener: Endpoint,
    _guests: tempfile::TempDir,
}

fn game() -> Game {
    let guests = tempfile::tempdir().unwrap();
    let guest = guests.path().join("mod");
    std::fs::create_dir(&guest).unwrap();
    std::fs::write(guest.join("init.lua"), SCRIPT).unwrap();
    let engine = GameEngine::new()
        .register_component::<Score>("score")
        .unwrap()
        .behaviours()
        .effects()
        .behaviour("boost", || Box::new(Boost))
        .unwrap();
    let kernel = Kernel::new()
        .game_engine(engine)
        .module(
            LuaHost::new(Logger::default())
                .guests_dir(guests.path())
                .default_permissions(Permissions::all()),
        )
        .build()
        .unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = kernel
        .runner
        .bus()
        .register("listener", move |envelope: &Envelope| {
            sink.lock().unwrap().push(envelope.clone());
        });
    listener.subscribe("game-core/entity-op");
    listener.subscribe("game/event");
    listener.subscribe("gfx/draw-rect");
    listener.subscribe("gfx/draw-sprite");
    Game {
        kernel,
        heard,
        _listener: listener,
        _guests: guests,
    }
}

impl Game {
    fn send<M: EncodeMessage + Message>(&mut self, message: &M) {
        self.kernel.runner.bus().publish(Envelope {
            topic: M::TOPIC.into(),
            sender: "test".into(),
            payload: message.encode(),
        });
    }

    /// Spawns a bare entity: components belong to entities that exist.
    fn spawn(&mut self, entity_id: u32) {
        self.send(&EntityOpMessage(EntityOp::Spawn {
            entity_id,
            x: 0.0,
            y: 0.0,
            sprite: None,
            square_color: (0, 0, 0, 0),
            shape: Shape::Rect,
            collider_half_w: 0.0,
            collider_half_h: 0.0,
            body_kind: BodyKind::Dynamic,
            worlds: PhysicsWorlds::default(),
        }));
    }

    fn component(&mut self, entity_id: u32, name: &str, json: &str) {
        self.send(&EntityOpMessage(EntityOp::SetComponent {
            entity_id,
            name: name.into(),
            json: json.into(),
        }));
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.kernel.step(1.0 / 60.0);
        }
    }

    fn heard(&self) -> Vec<Envelope> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }

    fn velocities(&self) -> Vec<(u32, f32, f32)> {
        self.heard()
            .iter()
            .filter(|envelope| envelope.sender == "game-behaviours")
            .filter_map(
                |envelope| match EntityOpMessage::decode(&envelope.payload) {
                    Ok(EntityOpMessage(EntityOp::SetVelocity { entity_id, vx, vy })) => {
                        Some((entity_id, vx, vy))
                    }
                    _ => None,
                },
            )
            .collect()
    }
}

#[test]
fn a_script_behaviour_moves_its_entity_and_answers_events() {
    let mut game = game();
    game.spawn(7);
    game.frames(2);
    game.component(7, "score", r#"{"value": 3}"#);
    game.component(7, "drift", r#"{"speed": 12}"#);
    game.frames(3);
    assert!(game.velocities().contains(&(7, 12.0, 0.0)));
    game.send(&Event {
        name: "poke",
        entity: 7,
        data: "{}",
    });
    game.frames(3);
    let poked = game
        .heard()
        .into_iter()
        .filter(|envelope| envelope.topic == Event::TOPIC)
        .find_map(|envelope| {
            let event = Event::decode(&envelope.payload).ok()?;
            (event.name == "poked").then(|| event.data.to_string())
        })
        .expect("the script answered the event");
    assert_eq!(poked, r#"{"score":3}"#);
}

#[test]
fn a_native_behaviour_and_a_script_one_arbitrate_by_priority() {
    let mut game = game();
    game.spawn(7);
    game.frames(2);
    game.component(7, "score", r#"{"value": 3}"#);
    game.component(7, "boost", "{}");
    game.frames(3);
    assert!(game.velocities().contains(&(7, 0.0, 3.0)));
    game.component(7, "drift", r#"{"speed": 12}"#);
    game.frames(3);
    assert_eq!(game.velocities().last(), Some(&(7, 12.0, 0.0)));
}

#[test]
fn parameters_a_script_refuses_attach_nothing() {
    let mut game = game();
    game.spawn(7);
    game.frames(2);
    game.component(7, "drift", r#"{"speed": "fast"}"#);
    game.frames(3);
    assert!(game.velocities().is_empty());
}

#[test]
fn a_script_effect_draws_until_stopped() {
    let mut game = game();
    game.frames(2);
    game.send(&Play {
        name: "blink",
        id: 4,
        params: "{}",
    });
    game.frames(3);
    let drawn = game
        .heard()
        .into_iter()
        .find(|envelope| envelope.topic == DrawRect::TOPIC)
        .map(|envelope| DrawRect::decode(&envelope.payload).unwrap())
        .expect("the script effect drew");
    assert_eq!((drawn.x, drawn.color, drawn.layer), (1, (9, 8, 7, 6), 9));
    game.send(&bones_engine::messages::game_effects::Stop { id: 4 });
    game.frames(3);
    game.heard();
    game.frames(2);
    assert!(game
        .heard()
        .iter()
        .all(|envelope| envelope.topic != DrawRect::TOPIC));
}

#[test]
fn a_pickup_bobs_and_fades_in_through_data() {
    let mut game = game();
    game.send(&EntityOpMessage(EntityOp::Spawn {
        entity_id: 8,
        x: 100.0,
        y: 100.0,
        sprite: Some(Sprite {
            sprite_id: 1,
            frame_w: 16,
            frame_h: 16,
            frame_count: 1,
            frame_duration: 0.0,
        }),
        square_color: (0, 0, 0, 0),
        shape: Shape::Rect,
        collider_half_w: 0.0,
        collider_half_h: 0.0,
        body_kind: BodyKind::Dynamic,
        worlds: PhysicsWorlds::default(),
    }));
    game.frames(2);
    game.component(
        8,
        "tween",
        r#"[
            {"property": "alpha", "from": 0, "to": 255, "duration": 0.2},
            {"property": "offset", "to": [0, -8], "duration": 0.2, "repeat": "forever", "yoyo": true},
            {"property": "scale", "from": 2, "to": 2, "duration": 0.2}
        ]"#,
    );
    let mut seen = Vec::new();
    for _ in 0..30 {
        game.frames(1);
        let drawn = game
            .heard()
            .iter()
            .rev()
            .find(|envelope| envelope.topic == DrawSprite::TOPIC)
            .map(|envelope| DrawSprite::decode(&envelope.payload).unwrap());
        seen.extend(drawn.map(|sprite| (sprite.dst_y, sprite.dst_w, sprite.tint.3)));
    }
    assert!(
        seen.iter().any(|&(_, _, alpha)| alpha < 128),
        "starts faint"
    );
    assert_eq!(seen.last().unwrap().2, 255, "ends opaque");
    assert_eq!(seen.last().unwrap().1, 32, "drawn at twice the size");
    let heights: std::collections::BTreeSet<i32> = seen.iter().map(|&(y, _, _)| y).collect();
    assert!(heights.len() > 3, "bobs: {heights:?}");
}

/// A node type this crate owns.
#[cfg(feature = "game-ui")]
struct Radar;

#[cfg(feature = "game-ui")]
impl bones_engine::game_engine::ui::Widget for Radar {
    fn measure(&self, _: &Value) -> (f32, f32) {
        (64.0, 64.0)
    }

    fn draw(&self, _: &Value, canvas: &mut bones_engine::game_engine::ui::Canvas<'_, '_>) {
        canvas.text(0, 0, 12.0, "#ffffff", "radar");
    }
}

#[cfg(feature = "game-ui")]
#[test]
fn a_game_adds_a_widget_node_type() {
    use bones_engine::messages::game_ui::{Frame, Show};

    let engine = GameEngine::new().widget("radar", Radar).unwrap();
    let mut kernel = Kernel::new().game_engine(engine).build().unwrap();
    let heard = Arc::new(Mutex::new(String::new()));
    let sink = heard.clone();
    let listener = kernel
        .runner
        .bus()
        .register("listener", move |envelope: &Envelope| {
            if let Ok(frame) = Frame::decode(&envelope.payload) {
                frame.text.clone_into(&mut sink.lock().unwrap());
            }
        });
    listener.subscribe(Frame::TOPIC);
    let show = Show {
        screen: "hud",
        document: r#"{"root": {"type": "row", "align_items": "start",
            "children": [{"type": "radar"}]}}"#,
    };
    kernel.runner.bus().publish(Envelope {
        topic: Show::TOPIC.into(),
        sender: "test".into(),
        payload: show.encode(),
    });
    for _ in 0..3 {
        kernel.step(1.0 / 60.0);
    }
    let frame = heard.lock().unwrap();
    assert!(frame.contains("widget radar @0,0 64x64"), "{frame}");
}

#[cfg(feature = "game-inspector")]
#[test]
fn the_inspector_shows_a_state_machine_at_work() {
    use bones_engine::game_engine::inspector::Inspector;

    let engine = GameEngine::new().behaviours().inspector(Inspector::new());
    let mut kernel = Kernel::new().game_engine(engine).build().unwrap();
    let mut send = |topic: &str, payload: Vec<u8>| {
        kernel.runner.bus().publish(Envelope {
            topic: topic.into(),
            sender: "test".into(),
            payload,
        });
        for _ in 0..3 {
            kernel.step(1.0 / 60.0);
        }
        let ask = |query: &str| -> Value {
            let reply = kernel
                .registry
                .call("test", "game-inspector", query.as_bytes())
                .unwrap();
            serde_json::from_slice(&reply).unwrap()
        };
        (ask(r#"{"at": [10, 20]}"#), ask("{}"))
    };
    send(
        EntityOpMessage::TOPIC,
        EntityOpMessage(EntityOp::Spawn {
            entity_id: 9,
            x: 10.0,
            y: 20.0,
            sprite: None,
            square_color: (0, 0, 0, 0),
            shape: Shape::Rect,
            collider_half_w: 8.0,
            collider_half_h: 8.0,
            body_kind: BodyKind::Kinematic,
            worlds: PhysicsWorlds::default(),
        })
        .encode(),
    );
    let (seen, all) = send(
        EntityOpMessage::TOPIC,
        EntityOpMessage(EntityOp::SetComponent {
            entity_id: 9,
            name: "state_machine".into(),
            json: r#"{"initial": "rest", "states": {"rest": {}}}"#.into(),
        })
        .encode(),
    );
    assert_eq!(seen["entity"], 9, "{seen}");
    let behaviour = &seen["gameplay"]["behaviours"][0];
    assert_eq!(behaviour["name"], "state_machine", "{seen}");
    assert_eq!(behaviour["detail"]["state"], "rest", "{seen}");
    assert_eq!(all["entities"][0]["components"][0], "state_machine");
}

#[test]
fn a_lua_guest_loads_its_saved_state_in_init() {
    let dir = tempfile::tempdir().unwrap();
    let guest = dir.path().join("counter");
    std::fs::create_dir(&guest).unwrap();
    std::fs::write(
        guest.join("init.lua"),
        r#"function init() bones.publish("counter/loaded", bones.load_state()) end"#,
    )
    .unwrap();
    let saves = dir.path().join("states");
    std::fs::create_dir(&saves).unwrap();
    std::fs::write(saves.join("counter.bin"), "41").unwrap();

    let kernel = Kernel::new()
        .saves_dir(&saves)
        .module(
            LuaHost::new(Logger::default())
                .guests_dir(dir.path())
                .default_permissions(Permissions::none().saved_state()),
        )
        .build()
        .unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = kernel
        .runner
        .bus()
        .register("listener", move |envelope: &Envelope| {
            sink.lock().unwrap().push(envelope.payload.clone());
        });
    listener.subscribe("counter/loaded");
    kernel.runner.bus().dispatch();

    assert_eq!(*heard.lock().unwrap(), [b"41".to_vec()]);
}
