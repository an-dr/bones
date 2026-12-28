use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use bones_engine_messages::tick::PhaseKind;
use bones_engine_messages::DecodeMessage;
use serde_json::{json, Value};

use super::ease::Ease;
use super::TweenBehaviour;
use crate::modules::game_engine::behaviours::behaviour::Behaviour;
use crate::modules::game_engine::behaviours::builtin::TimerBehaviour;
use crate::modules::game_engine::behaviours::{Actors, Event};

const COIN: u32 = 7;

fn attached(name: &str, mut behaviour: impl Behaviour + 'static, params: Value) -> Actors {
    behaviour.configure(&params).unwrap();
    let mut actors = Actors::new();
    actors.attach(COIN, name, Box::new(behaviour));
    actors
}

fn ops(events: &[Event]) -> Vec<EntityOp> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Command { payload, .. } => EntityOpMessage::decode(payload)
                .ok()
                .map(|message| message.0),
            _ => None,
        })
        .collect()
}

fn alpha(events: &[Event]) -> Option<u8> {
    ops(events).into_iter().find_map(|op| match op {
        EntityOp::SetSpriteTint { tint, .. } => Some(tint.3),
        _ => None,
    })
}

fn offset(events: &[Event]) -> Option<f64> {
    ops(events).into_iter().find_map(|op| match op {
        EntityOp::SetComponent { name, json, .. } if name == "offset" => {
            serde_json::from_str::<Value>(&json).ok()?[1].as_f64()
        }
        _ => None,
    })
}

#[test]
fn a_pickup_fades_in_once_and_bobs_forever() {
    let mut actors = attached(
        "tween",
        TweenBehaviour::default(),
        json!([
            {"property": "alpha", "from": 0, "to": 200, "duration": 0.5},
            {"property": "offset", "to": [0, -8], "duration": 0.5, "repeat": "forever", "yoyo": true}
        ]),
    );
    let mut at = |dt| actors.tick_phase(PhaseKind::Presentation, dt);
    let half = at(0.25);
    assert_eq!((alpha(&half), offset(&half)), (Some(100), Some(-4.0)));
    let full = at(0.25);
    assert_eq!((alpha(&full), offset(&full)), (Some(200), Some(-8.0)));
    let back = at(0.25);
    assert_eq!(alpha(&back), None, "the last value is written once");
    assert_eq!(offset(&back), Some(-4.0));
    let after = at(0.25);
    assert_eq!((alpha(&after), offset(&after)), (None, Some(0.0)));
}

#[test]
fn every_curve_starts_at_nothing_and_ends_at_the_target() {
    for curve in [
        Ease::Linear,
        Ease::QuadInOut,
        Ease::CubicOut,
        Ease::BackOut,
        Ease::ElasticInOut,
    ] {
        assert_eq!((curve.apply(0.0), curve.apply(1.0)), (0.0, 1.0));
    }
    assert!(Ease::BackIn.apply(0.3) < 0.0, "pulls back first");
    assert!(Ease::BackOut.apply(0.7) > 1.0, "overshoots");
}

#[test]
fn a_repeating_timer_announces_itself_each_period() {
    let mut actors = attached(
        "timer",
        TimerBehaviour::default(),
        json!({"name": "puff", "after": 0.5, "repeat": true}),
    );
    let fired = (0..8)
        .flat_map(|_| actors.tick(0.25))
        .filter(|event| matches!(event, Event::Named { name, .. } if name == "timer.puff"))
        .count();
    assert_eq!(fired, 4);
}

#[test]
fn unusable_tweens_and_timers_are_refused() {
    for broken in [
        json!({"property": "alpha", "to": 1, "duration": 0}),
        json!({"property": "tint", "to": 1, "duration": 1}),
        json!({"property": "offset", "to": [1], "duration": 1}),
        json!({"property": "alpha", "to": 1, "duration": 1, "ease": "wobbly"}),
    ] {
        assert!(
            TweenBehaviour::default().configure(&broken).is_err(),
            "{broken}"
        );
    }
    let endless = json!({"name": "x", "after": 0, "repeat": true});
    assert!(TimerBehaviour::default().configure(&endless).is_err());
}
