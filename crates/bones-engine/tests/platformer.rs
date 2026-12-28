//! The platformer example played headlessly: its area and nothing but key
//! presses.

#![cfg(all(feature = "game-area", feature = "game-input"))]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bones_engine::bus::{Endpoint, Envelope};
use bones_engine::game_engine::area::Areas;
use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::GameEngine;
use bones_engine::messages::game::Event;
use bones_engine::messages::game_area::{LoadSlot, SaveSlot};
use bones_engine::messages::game_core::EntityTransform;
use bones_engine::messages::gfx::{SetCamera, SetView};
use bones_engine::messages::input::{GamepadButtonDown, KeyDown, KeyUp};
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};
use bones_engine::{BuiltKernel, Kernel};

const BINDINGS: &str = r#"{
    "move": {"left": ["A", "pad:DPadLeft"], "right": ["D", "pad:DPadRight"]},
    "run": ["Left Shift"], "jump": ["Space"], "dash": ["J"]
}"#;

/// The player, the first entity the area loader spawns after its placements.
const PLAYER: u32 = 100_005;

/// In the two-player area: the placed second player, then the area's own.
const SECOND: u32 = 100_005;
const FIRST: u32 = 100_006;

#[derive(Default)]
struct Heard {
    at: BTreeMap<u32, (f32, f32)>,
    events: Vec<String>,
    camera: f32,
    views: BTreeMap<u8, (u32, f32)>,
}

struct Game {
    kernel: BuiltKernel,
    heard: Arc<Mutex<Heard>>,
    _listener: Endpoint,
}

fn game() -> Game {
    start("hills", InputActions::new(BINDINGS).unwrap())
}

fn start(area: &str, actions: InputActions) -> Game {
    let areas = Areas::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/platformer/areas"
    ))
    .start(area);
    assert!(areas.check().iter().all(|(_, result)| result.is_ok()));
    let engine = GameEngine::new().actions(actions).areas(areas);
    let kernel = Kernel::new().game_engine(engine).build().unwrap();
    let heard = Arc::new(Mutex::new(Heard::default()));
    let sink = heard.clone();
    let listener = kernel
        .runner
        .bus()
        .register("listener", move |envelope: &Envelope| {
            let mut heard = sink.lock().unwrap();
            if let Ok(at) = EntityTransform::decode(&envelope.payload) {
                if envelope.topic == EntityTransform::TOPIC {
                    heard.at.insert(at.entity_id, (at.x, at.y));
                }
            }
            if envelope.topic == SetCamera::TOPIC {
                if let Ok(camera) = SetCamera::decode(&envelope.payload) {
                    heard.camera = camera.x;
                }
            }
            if envelope.topic == SetView::TOPIC {
                if let Ok(view) = SetView::decode(&envelope.payload) {
                    heard.views.insert(view.view, (view.w, view.camera_x));
                }
            }
            if envelope.topic == Event::TOPIC {
                if let Ok(event) = Event::decode(&envelope.payload) {
                    heard.events.push(event.name.to_string());
                }
            }
        });
    listener.subscribe(EntityTransform::TOPIC);
    listener.subscribe(Event::TOPIC);
    listener.subscribe(SetCamera::TOPIC);
    listener.subscribe(SetView::TOPIC);
    Game {
        kernel,
        heard,
        _listener: listener,
    }
}

impl Game {
    fn send<M: EncodeMessage + Message>(&self, message: &M) {
        self.kernel.runner.bus().publish(Envelope {
            topic: M::TOPIC.into(),
            sender: "test".into(),
            correlation: None,
            payload: message.encode(),
        });
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.kernel.step(1.0 / 60.0);
        }
    }

    fn at(&self) -> (f32, f32) {
        self.of(PLAYER)
    }

    fn of(&self, entity: u32) -> (f32, f32) {
        let heard = self.heard.lock().unwrap();
        heard.at.get(&entity).copied().unwrap_or_default()
    }

    fn events(&self) -> Vec<String> {
        std::mem::take(&mut self.heard.lock().unwrap().events)
    }
}

/// Standing on the ground: its top is at 184 and the player is 24 tall.
const STANDING: f32 = 172.0;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.5
}

#[test]
fn the_player_falls_walks_over_the_hill_and_stops_at_the_wall() {
    let mut game = game();
    game.frames(60);
    assert!(near(game.at().1, STANDING), "landed at {:?}", game.at());
    assert!(game.events().contains(&"character.landed".to_string()));

    game.send(&KeyDown { key: "D" });
    let mut highest = STANDING;
    while game.at().0 < -20.0 {
        game.frames(1);
        highest = highest.min(game.at().1);
    }
    assert!(highest < STANDING - 30.0, "went over the hill: {highest}");
    game.frames(300);
    assert!(
        near(game.at().0, 244.0),
        "against the wall: {:?}",
        game.at()
    );
    assert!(game.events().contains(&"character.hit_wall".to_string()));
}

#[test]
fn a_jump_rises_higher_the_longer_the_key_is_held_and_a_dash_is_fast() {
    let mut game = game();
    game.frames(60);
    let height = |game: &mut Game, held: usize| {
        game.send(&KeyDown { key: "Space" });
        let mut top = STANDING;
        for frame in 0..80 {
            if frame == held {
                game.send(&KeyUp { key: "Space" });
            }
            game.frames(1);
            top = top.min(game.at().1);
        }
        assert!(near(game.at().1, STANDING), "back down: {:?}", game.at());
        STANDING - top
    };
    let tap = height(&mut game, 3);
    let held = height(&mut game, 70);
    assert!(held > 45.0 && tap < held * 0.7, "tap {tap}, held {held}");
    assert!(game.events().contains(&"character.jumped".to_string()));

    let from = game.at().0;
    game.send(&KeyDown { key: "J" });
    game.frames(12);
    assert!(
        game.at().0 - from > 50.0,
        "dashed from {from} to {:?}",
        game.at()
    );
}

#[test]
fn two_pads_move_two_players() {
    let actions = InputActions::new(BINDINGS)
        .unwrap()
        .player(1, r#"{"device": "pad:1"}"#)
        .unwrap()
        .player(2, r#"{"device": "pad:2"}"#)
        .unwrap();
    let mut game = start("duo", actions);
    game.frames(60);
    let (first, second) = (game.of(FIRST).0, game.of(SECOND).0);
    // Pads take their slots in the order they first speak.
    game.send(&GamepadButtonDown {
        id: 30,
        button: "DPadLeft",
    });
    game.send(&GamepadButtonDown {
        id: 12,
        button: "DPadRight",
    });
    game.frames(20);
    assert!(game.of(FIRST).0 < first - 20.0, "{:?}", game.of(FIRST));
    assert!(game.of(SECOND).0 > second + 20.0, "{:?}", game.of(SECOND));
}

#[test]
fn the_camera_stops_at_the_edge_and_a_minimap_follows_along() {
    let mut game = game();
    game.frames(60);
    // The area is 800 wide and the camera shows 640: it cannot centre a
    // player near the left edge.
    assert_eq!(game.heard.lock().unwrap().camera, -400.0);
    game.send(&KeyDown { key: "D" });
    game.frames(400);
    let heard = game.heard.lock().unwrap();
    assert_eq!(heard.camera, -240.0, "nor past the right one");
    assert_eq!(heard.views[&1].0, 256, "the minimap is drawn");
}

#[test]
fn a_save_slot_brings_the_player_back() {
    let mut game = game();
    game.frames(60);
    let spawn = game.at();
    game.send(&KeyDown { key: "D" });
    game.frames(30);
    game.send(&KeyUp { key: "D" });
    game.frames(30);
    // Saved away from the spawn, so a respawn alone would not pass.
    let saved = game.at();
    assert!(saved.0 > spawn.0 + 30.0);
    game.send(&SaveSlot { slot: 7, data: "" });
    game.frames(2);
    game.send(&KeyDown { key: "D" });
    game.frames(40);
    game.send(&KeyUp { key: "D" });
    game.frames(30);
    assert!(game.at().0 > saved.0 + 50.0);
    game.send(&LoadSlot { slot: 7 });
    game.frames(30);
    assert!(near(game.at().0, saved.0), "back at {:?}", game.at());
}
