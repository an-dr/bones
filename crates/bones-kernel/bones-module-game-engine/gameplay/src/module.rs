//! The `gameplay` native module: runs [`Actors`] on the bus.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bones_game_engine_components::{ComponentService, QueryService};
use bones_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_kernel_infra::runner::read_tick_dt;
use bones_messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_messages::gameplay::{
    Actor, Attack, Damage, Defeated, Hit, Obstacles, Pause, Projectile, ProjectileEnd, Remove,
    State, Target, Untarget,
};
use bones_messages::tick::{Phase, PhaseKind};
use bones_messages::{DecodeMessage, EncodeMessage, Message};
use serde_json::Value;

use crate::actors::{Actors, Event, Swing};
use crate::behaviour::{Behaviour, BehaviourFactory};
use crate::builtin;
use crate::config::ActorConfig;
use crate::navigation::Obstacle;

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "gameplay";

/// Checks the parameters of one behaviour component, without attaching it.
pub type BehaviourValidator = Box<dyn Fn(&Value) -> Result<(), String> + Send + Sync>;

type SharedFactory = Arc<dyn Fn() -> Box<dyn Behaviour> + Send + Sync>;

/// The native module. Register it next to game-core:
///
/// ```ignore
/// Kernel::new().module(GameCore::new()).module(Gameplay::new())
/// ```
///
/// It moves actors by sending `game-core/entity-op` velocity commands, so an
/// actor's entity should be a game-core body.
pub struct Gameplay {
    actors: Actors,
    bus: Option<Bus>,
    queries: Option<QueryService>,
    factories: BTreeMap<String, SharedFactory>,
    /// Names still bound to the built-in behaviour, which a game may replace.
    builtins: BTreeSet<String>,
    area_obstacles: Vec<Obstacle>,
    effective_obstacles: Vec<Obstacle>,
    phase_ticked: bool,
}

impl Default for Gameplay {
    fn default() -> Self {
        let mut factories = BTreeMap::new();
        let mut builtins = BTreeSet::new();
        for (name, factory) in builtin::factories() {
            factories.insert(name.to_string(), SharedFactory::from(factory));
            builtins.insert(name.to_string());
        }
        Self {
            actors: Actors::new(),
            bus: None,
            queries: None,
            factories,
            builtins,
            area_obstacles: Vec::new(),
            effective_obstacles: Vec::new(),
            phase_ticked: false,
        }
    }
}

impl Gameplay {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a factory for a named component behaviour. A game may
    /// replace a built-in one; registering its own name twice is an error.
    pub fn behaviour(
        &mut self,
        name: impl Into<String>,
        factory: BehaviourFactory,
    ) -> Result<(), String> {
        let name = name.into();
        if !self.builtins.remove(&name) && self.factories.contains_key(&name) {
            return Err(format!("behaviour `{name}` is already registered"));
        }
        self.factories.insert(name, SharedFactory::from(factory));
        Ok(())
    }

    /// A parameter check per behaviour name, for the component store and
    /// offline area checks.
    pub fn validators(&self) -> Vec<(String, BehaviourValidator)> {
        self.factories
            .iter()
            .map(|(name, factory)| {
                let factory = factory.clone();
                let check: BehaviourValidator = Box::new(move |params| factory().configure(params));
                (name.clone(), check)
            })
            .collect()
    }

    /// Walks around the area's rectangles and the map's solid cells.
    fn refresh_obstacles(&mut self) {
        let mut obstacles = self.area_obstacles.clone();
        if let Some(world) = self.queries.as_ref().and_then(|world| world.read().ok()) {
            obstacles.extend(
                world
                    .colliders()
                    .iter()
                    .filter(|body| body.entity.is_none())
                    .map(|body| Obstacle {
                        centre: body.position,
                        half: body.half,
                    }),
            );
        }
        if obstacles != self.effective_obstacles {
            self.actors.set_obstacles(obstacles.clone());
            self.effective_obstacles = obstacles;
        }
    }

    fn run_phase(&mut self, phase: PhaseKind, dt: f32) {
        if phase == PhaseKind::PrePhysics {
            self.refresh_obstacles();
        }
        let events = self.actors.tick_phase(phase, dt);
        self.publish_events(events);
    }

    fn attach(&mut self, entity: u32, name: &str, json: &str, sender: &str) {
        let Some(factory) = self.factories.get(name) else {
            return;
        };
        let configured = serde_json::from_str(json)
            .map_err(|error| error.to_string())
            .and_then(|params| {
                let mut behaviour = factory();
                behaviour.configure(&params)?;
                Ok(behaviour)
            });
        match configured {
            Ok(behaviour) => {
                let events = self.actors.attach(entity, name, behaviour);
                self.publish_events(events);
            }
            Err(error) => {
                eprintln!("gameplay: behaviour `{name}` on entity {entity} from {sender}: {error}")
            }
        }
    }

    fn entity_op(&mut self, op: EntityOp, sender: &str) {
        match op {
            EntityOp::SetComponent {
                entity_id,
                name,
                json,
            } => self.attach(entity_id, &name, &json, sender),
            EntityOp::RemoveComponent { entity_id, name } => self.actors.detach(entity_id, &name),
            EntityOp::Despawn { entity_id } => self.actors.despawned(entity_id),
            EntityOp::Reset => {
                self.actors.clear();
                self.area_obstacles.clear();
                self.effective_obstacles.clear();
            }
            _ => {}
        }
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        self.publish_raw(M::TOPIC, message.encode());
    }

    fn publish_raw(&self, topic: &str, payload: Vec<u8>) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: topic.into(),
                sender: NAME.into(),
                correlation: None,
                payload,
            });
        }
    }

    fn publish_named(&self, name: &str, entity: u32, data: &Value) {
        self.publish(&bones_messages::game::Event {
            name,
            entity,
            data: &data.to_string(),
        });
    }

    fn publish_state(&self, entity_id: u32, state: &str) {
        self.publish(&State { entity_id, state });
        self.publish_named(
            "actor.state",
            entity_id,
            &serde_json::json!({"state": state}),
        );
    }

    fn publish_events(&self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Velocity { entity_id, vx, vy } => {
                    self.publish(&EntityOpMessage(EntityOp::SetVelocity {
                        entity_id,
                        vx,
                        vy,
                    }))
                }
                Event::State { entity_id, state } => self.publish_state(entity_id, state),
                Event::Animation { entity_id, state } => self.publish_state(entity_id, &state),
                Event::Damage {
                    target,
                    amount,
                    source,
                } => self.publish(&Damage {
                    target,
                    amount,
                    source_x: source.0,
                    source_y: source.1,
                }),
                Event::Hit {
                    sequence,
                    entity_id,
                    at,
                } => self.publish(&Hit {
                    sequence,
                    entity_id,
                    x: at.0,
                    y: at.1,
                }),
                Event::Projectile {
                    id,
                    owner,
                    at,
                    velocity,
                    kind,
                    ..
                } => self.publish(&Projectile {
                    id,
                    owner,
                    x: at.0,
                    y: at.1,
                    vx: velocity.0,
                    vy: velocity.1,
                    kind: &kind,
                }),
                Event::ProjectileEnd { id, at } => self.publish(&ProjectileEnd {
                    id,
                    x: at.0,
                    y: at.1,
                }),
                Event::Defeated {
                    entity_id,
                    at,
                    rewards,
                } => {
                    self.publish(&Defeated {
                        entity_id,
                        x: at.0,
                        y: at.1,
                        rewards: &rewards,
                    });
                    self.publish_named(
                        "actor.defeated",
                        entity_id,
                        &serde_json::json!({"x": at.0, "y": at.1, "rewards": rewards}),
                    );
                }
                Event::Named { name, entity, data } => self.publish_named(&name, entity, &data),
                Event::Command { topic, payload } => self.publish_raw(topic, payload),
            }
        }
    }
}

impl Module for Gameplay {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        self.queries = ctx.get_service::<QueryService>().cloned();
        self.actors.set_services(
            ctx.get_service::<ComponentService>().cloned(),
            self.queries.clone(),
        );
        for topic in [
            Actor::TOPIC,
            Remove::TOPIC,
            Target::TOPIC,
            Untarget::TOPIC,
            Obstacles::TOPIC,
            Pause::TOPIC,
            Attack::TOPIC,
            EntityTransform::TOPIC,
            EntityOpMessage::TOPIC,
            bones_messages::game::Event::TOPIC,
            Phase::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Gameplay {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == Phase::TOPIC {
            if let Ok(phase) = Phase::decode(&envelope.payload) {
                if phase.phase == PhaseKind::PrePhysics {
                    self.phase_ticked = true;
                }
                self.run_phase(phase.phase, phase.dt);
            }
            return;
        }
        // A runner without frame phases only ticks.
        if let Some(dt) = read_tick_dt(envelope) {
            if !self.phase_ticked {
                self.run_phase(PhaseKind::PrePhysics, dt);
            }
            self.phase_ticked = false;
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            EntityOpMessage::TOPIC => {
                if let Ok(EntityOpMessage(op)) = EntityOpMessage::decode(payload) {
                    self.entity_op(op, &envelope.sender);
                }
            }
            bones_messages::game::Event::TOPIC => {
                if let Ok(event) = bones_messages::game::Event::decode(payload) {
                    let events = self.actors.event(&event);
                    self.publish_events(events);
                }
            }
            Actor::TOPIC => {
                if let Ok(actor) = Actor::decode(payload) {
                    match ActorConfig::parse(actor.config) {
                        Ok(config) => self.actors.declare(actor.entity_id, config),
                        Err(err) => eprintln!(
                            "gameplay: actor {} from {}: {err}",
                            actor.entity_id, envelope.sender
                        ),
                    }
                }
            }
            Remove::TOPIC => {
                if let Ok(remove) = Remove::decode(payload) {
                    self.actors.remove(remove.entity_id);
                }
            }
            Target::TOPIC => {
                if let Ok(target) = Target::decode(payload) {
                    self.actors.set_target(target.entity_id);
                }
            }
            Untarget::TOPIC => {
                if let Ok(untarget) = Untarget::decode(payload) {
                    self.actors.untarget(untarget.entity_id);
                }
            }
            Obstacles::TOPIC => {
                if let Ok(obstacles) = Obstacles::decode(payload) {
                    match Obstacle::parse_list(obstacles.rects) {
                        Ok(list) => self.area_obstacles = list,
                        Err(err) => {
                            eprintln!("gameplay: obstacles from {}: {err}", envelope.sender)
                        }
                    }
                }
            }
            Pause::TOPIC => {
                if let Ok(pause) = Pause::decode(payload) {
                    self.actors.set_paused(pause.paused);
                }
            }
            Attack::TOPIC => {
                if let Ok(attack) = Attack::decode(payload) {
                    let events = self.actors.attack(Swing {
                        sequence: attack.sequence,
                        origin: (attack.x, attack.y),
                        direction: attack.direction,
                        reach: attack.reach,
                        half_width: attack.half_width,
                        damage: attack.damage,
                    });
                    self.publish_events(events);
                }
            }
            EntityTransform::TOPIC if envelope.sender == "game-core" => {
                if let Ok(transform) = EntityTransform::decode(payload) {
                    self.actors
                        .update_position(transform.entity_id, transform.x, transform.y);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
