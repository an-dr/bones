use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Module, ModuleContext, ServiceRegistry};
use bones_engine_messages::game_behaviours::{
    Actor, Attack, Defeated, Direction, Hit, State, Target,
};
use bones_engine_messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use super::*;

struct Harness {
    module: Behaviours,
    bus: Bus,
    heard: Arc<Mutex<Vec<Envelope>>>,
    _listener: crate::infra::bus::Endpoint,
}

fn harness() -> Harness {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut module = Behaviours::new();
    module.init(&mut ModuleContext::new(&mut services)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = bus.register("listener", move |e: &Envelope| {
        sink.lock().unwrap().push(e.clone())
    });
    listener.subscribe("game-behaviours/*");
    listener.subscribe("game-core/*");
    Harness {
        module,
        bus,
        heard,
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

    fn heard(&self, topic: &str) -> Vec<Vec<u8>> {
        self.bus.dispatch();
        let mut heard = self.heard.lock().unwrap();
        let (matched, rest) = heard.drain(..).partition(|e| e.topic == topic);
        *heard = rest;
        matched.into_iter().map(|e: Envelope| e.payload).collect()
    }
}

#[test]
fn registered_behaviour_runs_from_component_and_is_removed_with_it() {
    use crate::modules::game_engine::behaviours::{Behaviour, BehaviourCtx, VelocityProposal};
    use bones_engine_messages::tick::{Phase, PhaseKind};
    #[derive(Default)]
    struct Dash {
        speed: f32,
    }
    impl Behaviour for Dash {
        fn configure(&mut self, value: &serde_json::Value) -> Result<(), String> {
            self.speed = value
                .get("speed")
                .and_then(|v| v.as_f64())
                .ok_or("missing speed")? as f32;
            Ok(())
        }
        fn tick(&mut self, _: u32, ctx: &mut BehaviourCtx<'_>, _: f32) {
            ctx.propose_velocity(VelocityProposal {
                priority: 10,
                vx: self.speed,
                vy: 0.0,
            });
        }
    }
    let mut h = harness();
    h.module
        .behaviour("dash", Box::new(|| Box::new(Dash::default())))
        .unwrap();
    h.send(
        "game-area",
        &Actor {
            entity_id: 9,
            config: r#"{"chase":{"speed":10,"awareness":100}}"#,
        },
    );
    h.send("game-area", &Target { entity_id: 1 });
    h.send(
        "game-core",
        &EntityTransform {
            entity_id: 1,
            x: 50.0,
            y: 0.0,
        },
    );
    h.send(
        "game-core",
        &EntityTransform {
            entity_id: 9,
            x: 0.0,
            y: 0.0,
        },
    );
    h.send(
        "game-area",
        &EntityOpMessage(EntityOp::SetComponent {
            entity_id: 9,
            name: "dash".into(),
            json: "{\"speed\":20}".into(),
        }),
    );
    h.send(
        "runner",
        &Phase {
            phase: PhaseKind::PrePhysics,
            dt: 0.1,
        },
    );
    let ops = h.heard(EntityOpMessage::TOPIC);
    assert_eq!(
        EntityOpMessage::decode(&ops[0]).unwrap().0,
        EntityOp::SetVelocity {
            entity_id: 9,
            vx: 20.0,
            vy: 0.0
        }
    );
    h.send(
        "game-area",
        &bones_engine_messages::game_behaviours::Pause { paused: true },
    );
    h.send(
        "runner",
        &Phase {
            phase: PhaseKind::PrePhysics,
            dt: 0.1,
        },
    );
    // A paused walker is only ever told to stop.
    assert!(h.heard(EntityOpMessage::TOPIC).iter().all(|bytes| matches!(
        EntityOpMessage::decode(bytes).unwrap().0,
        EntityOp::SetVelocity { vx, vy, .. } if vx == 0.0 && vy == 0.0
    )));
    h.send(
        "game-area",
        &bones_engine_messages::game_behaviours::Pause { paused: false },
    );
    h.send(
        "game-area",
        &EntityOpMessage(EntityOp::RemoveComponent {
            entity_id: 9,
            name: "dash".into(),
        }),
    );
    h.send(
        "runner",
        &Phase {
            phase: PhaseKind::PrePhysics,
            dt: 0.1,
        },
    );
    let remaining = h.heard(EntityOpMessage::TOPIC);
    assert!(remaining.iter().all(|bytes| !matches!(EntityOpMessage::decode(bytes).unwrap().0, EntityOp::SetVelocity { vx, .. } if vx == 20.0)));
}

#[test]
fn map_collision_rectangles_block_ranged_actors() {
    use crate::modules::game_engine::components::{ColliderSnapshot, QueryShape, WorldQuery};
    let mut h = harness();
    let mut world = WorldQuery::default();
    world.replace(
        vec![ColliderSnapshot {
            entity: None,
            position: (50.0, 0.0),
            half: (5.0, 20.0),
            velocity: (0.0, 0.0),
            shape: QueryShape::Rect,
            layer: 1,
            solid: true,
        }],
        Vec::new(),
    );
    h.module.queries = Some(Arc::new(std::sync::RwLock::new(world)));
    h.send(
        "game-area",
        &Actor {
            entity_id: 9,
            config: r#"{"ranged":{"range":200,"speed":100}}"#,
        },
    );
    h.send("game-area", &Target { entity_id: 1 });
    h.send(
        "game-core",
        &EntityTransform {
            entity_id: 1,
            x: 100.0,
            y: 0.0,
        },
    );
    h.send(
        "game-core",
        &EntityTransform {
            entity_id: 9,
            x: 0.0,
            y: 0.0,
        },
    );
    h.send("core", &Tick { dt: 0.1 });
    assert!(h
        .heard(bones_engine_messages::game_behaviours::Projectile::TOPIC)
        .is_empty());
}

#[test]
fn a_declared_chaser_walks_toward_the_target_through_game_core() {
    let mut h = harness();
    h.send(
        "game-area",
        &Actor {
            entity_id: 9,
            config: r#"{"chase": {"speed": 10, "awareness": 100}}"#,
        },
    );
    h.send("game-area", &Target { entity_id: 1 });
    for (entity_id, x) in [(1, 50.0), (9, 0.0)] {
        h.send(
            "game-core",
            &EntityTransform {
                entity_id,
                x,
                y: 0.0,
            },
        );
    }
    // A transform from anyone but game-core is ignored.
    h.send(
        "rogue",
        &EntityTransform {
            entity_id: 9,
            x: 49.0,
            y: 0.0,
        },
    );
    h.send("core", &Tick { dt: 0.1 });
    let ops = h.heard(EntityOpMessage::TOPIC);
    assert_eq!(
        EntityOpMessage::decode(&ops[0]).unwrap().0,
        EntityOp::SetVelocity {
            entity_id: 9,
            vx: 10.0,
            vy: 0.0
        }
    );
    let states = h.heard(State::TOPIC);
    assert_eq!(State::decode(&states[0]).unwrap().state, "walk");
}

#[test]
fn a_swing_reports_the_hit_and_the_defeat_with_its_rewards() {
    let mut h = harness();
    h.send(
        "game-area",
        &Actor {
            entity_id: 4,
            config: r#"{"rewards": {"coins": 3}}"#,
        },
    );
    h.send(
        "game-core",
        &EntityTransform {
            entity_id: 4,
            x: 30.0,
            y: 0.0,
        },
    );
    h.send(
        "will",
        &Attack {
            sequence: 1,
            x: 0.0,
            y: 0.0,
            direction: Direction::Right,
            reach: 56.0,
            half_width: 24.0,
            damage: 1,
        },
    );
    let hits = h.heard(Hit::TOPIC);
    assert_eq!(Hit::decode(&hits[0]).unwrap().entity_id, 4);
    let defeats = h.heard(Defeated::TOPIC);
    assert_eq!(
        Defeated::decode(&defeats[0]).unwrap().rewards,
        r#"{"coins":3}"#
    );
}

#[test]
fn an_invalid_actor_is_refused_and_declares_nothing() {
    let mut h = harness();
    h.send(
        "game-area",
        &Actor {
            entity_id: 4,
            config: r#"{"health": 0}"#,
        },
    );
    assert!(h.module.actors.is_empty());
}
