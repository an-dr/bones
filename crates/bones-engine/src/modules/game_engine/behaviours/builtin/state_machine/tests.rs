use serde_json::{json, Value};

use super::config::MachineConfig;
use super::StateMachineBehaviour;
use crate::modules::game_engine::behaviours::behaviour::Behaviour;
use crate::modules::game_engine::behaviours::builtin::SenseBehaviour;
use crate::modules::game_engine::behaviours::{Actors, Event};

const PLAYER: u32 = 1;
const BRUTE: u32 = 2;

/// An enemy that notices the player, winds up, charges, and rests.
fn charger() -> Value {
    json!({
        "initial": "watch",
        "states": {
            "watch": {"animation": "idle", "move": "stop", "on": {"event:target.near": "windup"}},
            "windup": {
                "animation": "windup",
                "move": "stop",
                "enter": [{"emit": "brute.warns"}, {"tint": [255, 90, 90, 255]}],
                "exit": [{"tint": [255, 255, 255, 255]}],
                "after": [0.5, "charge"]
            },
            "charge": {
                "animation": "walk",
                "move": {"charge": 200},
                "strike": {"range": 30},
                "after": [0.4, "rest"]
            },
            "rest": {"animation": "idle", "move": "stop", "after": [1.0, "watch"]}
        }
    })
}

fn boxed(mut behaviour: impl Behaviour + 'static, params: Value) -> Box<dyn Behaviour> {
    behaviour.configure(&params).unwrap();
    Box::new(behaviour)
}

fn arena() -> Actors {
    let mut actors = Actors::new();
    actors.attach(
        BRUTE,
        "state_machine",
        boxed(StateMachineBehaviour::default(), charger()),
    );
    actors.attach(
        BRUTE,
        "sense",
        boxed(SenseBehaviour::default(), json!({"near": 150})),
    );
    actors.set_target(PLAYER);
    actors.update_position(PLAYER, 100.0, 0.0);
    actors.update_position(BRUTE, 0.0, 0.0);
    actors
}

/// Ticks, handing every named event back as the bus would.
fn step(actors: &mut Actors, dt: f32) -> Vec<Event> {
    let mut all = actors.tick(dt);
    let mut index = 0;
    while index < all.len() {
        if let Event::Named { name, entity, data } = all[index].clone() {
            let data = data.to_string();
            all.extend(actors.event(&bones_engine_messages::game::Event {
                name: &name,
                entity,
                data: &data,
            }));
        }
        index += 1;
    }
    all
}

fn animations(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Animation { state, .. } => Some(state.as_str()),
            _ => None,
        })
        .collect()
}

fn velocity(events: &[Event]) -> Option<(f32, f32)> {
    events.iter().rev().find_map(|event| match *event {
        Event::Velocity { vx, vy, .. } => Some((vx, vy)),
        _ => None,
    })
}

#[test]
fn a_telegraphed_charge_is_written_as_data() {
    let mut actors = arena();
    let noticed = step(&mut actors, 0.1);
    assert_eq!(animations(&noticed), ["idle", "windup"]);
    assert_eq!(velocity(&step(&mut actors, 0.3)), Some((0.0, 0.0)));

    let charging = step(&mut actors, 0.3);
    assert_eq!(animations(&charging), ["walk"]);
    assert_eq!(velocity(&charging), Some((200.0, 0.0)));

    // The charge keeps its heading when the player steps aside.
    actors.update_position(PLAYER, 40.0, 80.0);
    assert_eq!(velocity(&step(&mut actors, 0.1)), Some((200.0, 0.0)));

    // It strikes once as it passes within range.
    actors.update_position(PLAYER, 20.0, 0.0);
    let hits = |events: &[Event]| {
        events
            .iter()
            .filter(|event| matches!(event, Event::Damage { target: PLAYER, .. }))
            .count()
    };
    assert_eq!(hits(&step(&mut actors, 0.1)), 1);
    assert_eq!(hits(&step(&mut actors, 0.1)), 0);

    let resting = step(&mut actors, 0.2);
    assert_eq!(animations(&resting), ["idle"]);
    assert_eq!(velocity(&resting), Some((0.0, 0.0)));
}

#[test]
fn a_condition_on_a_component_or_health_moves_the_machine() {
    let mut actors = Actors::new();
    let machine = json!({
        "initial": "calm",
        "states": {
            "calm": {"animation": "idle", "when": [{"near": 50, "to": "angry"}]},
            "angry": {"animation": "attack", "when": [{"far": 50, "to": "calm"}]}
        }
    });
    actors.attach(
        BRUTE,
        "state_machine",
        boxed(StateMachineBehaviour::default(), machine),
    );
    actors.set_target(PLAYER);
    actors.update_position(BRUTE, 0.0, 0.0);
    actors.update_position(PLAYER, 100.0, 0.0);
    assert_eq!(animations(&actors.tick(0.1)), ["idle"]);
    actors.update_position(PLAYER, 20.0, 0.0);
    assert_eq!(animations(&actors.tick(0.1)), ["attack"]);
    actors.update_position(PLAYER, 90.0, 0.0);
    assert_eq!(animations(&actors.tick(0.1)), ["idle"]);
}

#[test]
fn machines_that_lead_nowhere_are_refused() {
    for broken in [
        json!({"initial": "a", "states": {}}),
        json!({"initial": "a", "states": {"a": {"after": [1, "b"]}}}),
        json!({"initial": "a", "states": {"a": {"on": {"poke": "a"}}}}),
        json!({"initial": "a", "states": {"a": {"when": [{"to": "a"}]}}}),
        json!({"initial": "a", "states": {"a": {"surprise": 1}}}),
    ] {
        assert!(MachineConfig::parse(&broken).is_err(), "{broken}");
    }
}
