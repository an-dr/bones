//! The `gameplay` native module: runs [`Actors`] on the bus.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bones_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_kernel_infra::runner::read_tick_dt;
use bones_messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_messages::gameplay::{
    Actor, Attack, Damage, Defeated, Hit, Obstacles, Pause, Projectile, ProjectileEnd, Remove,
    State, Target, Untarget,
};
use bones_messages::tick::{Phase, PhaseKind};
use bones_messages::{DecodeMessage, EncodeMessage, Message};

use crate::actors::{Actors, Event, Swing};
use crate::behaviour::{Behaviour, BehaviourCtx, BehaviourFactory, VelocityProposal};
use crate::config::ActorConfig;
use crate::navigation::Obstacle;

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "gameplay";

fn nearest_target(
    entity: u32,
    position: Option<(f32, f32)>,
    positions: &HashMap<u32, (f32, f32)>,
    targets: &BTreeSet<u32>,
) -> Option<(u32, (f32, f32))> {
    let at = position?;
    targets
        .iter()
        .filter(|id| **id != entity)
        .filter_map(|id| positions.get(id).copied().map(|pos| (*id, pos)))
        .min_by(|a, b| {
            let distance = |pos: (f32, f32)| (pos.0 - at.0).powi(2) + (pos.1 - at.1).powi(2);
            distance(a.1)
                .total_cmp(&distance(b.1))
                .then_with(|| a.0.cmp(&b.0))
        })
}

/// The native module. Register it next to game-core:
///
/// ```ignore
/// Kernel::new().module(GameCore::new()).module(Gameplay::new())
/// ```
///
/// It moves actors by sending `game-core/entity-op` velocity commands, so an
/// actor's entity should be a game-core body.
#[derive(Default)]
pub struct Gameplay {
    actors: Actors,
    bus: Option<Bus>,
    components: Option<bones_game_engine_components::ComponentService>,
    queries: Option<bones_game_engine_components::QueryService>,
    factories: BTreeMap<String, BehaviourFactory>,
    behaviours: BTreeMap<(u32, String), Box<dyn Behaviour>>,
    positions: HashMap<u32, (f32, f32)>,
    targets: BTreeSet<u32>,
    area_obstacles: Vec<Obstacle>,
    effective_obstacles: Vec<Obstacle>,
    phase_ticked: bool,
    paused: bool,
}

impl Gameplay {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a factory for a named component behavior.
    pub fn behaviour(
        &mut self,
        name: impl Into<String>,
        factory: BehaviourFactory,
    ) -> Result<(), String> {
        let name = name.into();
        if self.factories.contains_key(&name) {
            return Err(format!("behavior `{name}` is already registered"));
        }
        self.factories.insert(name, factory);
        Ok(())
    }

    fn run_phase(&mut self, phase: PhaseKind, dt: f32, legacy: bool) {
        if self.paused {
            return;
        }
        let mut velocities: BTreeMap<u32, VelocityProposal> = BTreeMap::new();
        if legacy {
            let mut obstacles = self.area_obstacles.clone();
            if let Some(queries) = &self.queries {
                if let Ok(world) = queries.read() {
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
            }
            if obstacles != self.effective_obstacles {
                self.actors.set_obstacles(obstacles.clone());
                self.effective_obstacles = obstacles;
            }
            for event in self.actors.tick(dt) {
                match event {
                    Event::Velocity { entity_id, vx, vy } => {
                        velocities.insert(
                            entity_id,
                            VelocityProposal {
                                priority: if self.actors.movement_locked(entity_id) {
                                    i32::MAX
                                } else {
                                    0
                                },
                                vx,
                                vy,
                            },
                        );
                    }
                    other => self.publish_events(vec![other]),
                }
            }
        }
        let mut emitted = Vec::new();
        let mut commands = Vec::new();
        for ((entity, _), behaviour) in &mut self.behaviours {
            if behaviour.phase() != phase {
                continue;
            }
            let mut proposals = Vec::new();
            let position = self.positions.get(entity).copied();
            let target = nearest_target(*entity, position, &self.positions, &self.targets);
            let velocity = self.queries.as_ref().and_then(|service| {
                service
                    .read()
                    .ok()
                    .and_then(|world| world.velocity(*entity))
            });
            let mut ctx = BehaviourCtx {
                entity: *entity,
                position,
                target,
                velocity,
                components: self.components.as_ref(),
                queries: self.queries.as_ref(),
                proposals: &mut proposals,
                events: &mut emitted,
                commands: &mut commands,
            };
            behaviour.tick(*entity, &mut ctx, dt);
            for proposal in proposals {
                if velocities
                    .get(entity)
                    .is_none_or(|old| proposal.priority > old.priority)
                {
                    velocities.insert(*entity, proposal);
                }
            }
        }
        for (entity_id, velocity) in velocities {
            self.publish(&EntityOpMessage(EntityOp::SetVelocity {
                entity_id,
                vx: velocity.vx,
                vy: velocity.vy,
            }));
        }
        self.publish_named_events(emitted);
        self.publish_commands(commands);
    }

    fn publish_commands(&self, commands: Vec<(&'static str, Vec<u8>)>) {
        if let Some(bus) = &self.bus {
            for (topic, payload) in commands {
                bus.publish(Envelope {
                    topic: topic.into(),
                    sender: NAME.into(),
                    correlation: None,
                    payload,
                });
            }
        }
    }

    fn publish_named_events(&self, events: Vec<(String, u32, serde_json::Value)>) {
        for (name, entity, data) in events {
            self.publish(&bones_messages::game::Event {
                name: &name,
                entity,
                data: &data.to_string(),
            });
        }
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: NAME.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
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
                Event::State { entity_id, state } => {
                    self.publish(&State { entity_id, state });
                    self.publish(&bones_messages::game::Event {
                        name: "actor.state",
                        entity: entity_id,
                        data: &serde_json::json!({"state": state}).to_string(),
                    });
                }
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
                    self.publish(&bones_messages::game::Event {
                        name: "actor.defeated",
                        entity: entity_id,
                        data: &serde_json::json!({"x": at.0, "y": at.1, "rewards": rewards})
                            .to_string(),
                    });
                }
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
        self.components = ctx
            .get_service::<bones_game_engine_components::ComponentService>()
            .cloned();
        self.queries = ctx
            .get_service::<bones_game_engine_components::QueryService>()
            .cloned();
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
                let legacy = phase.phase == PhaseKind::PrePhysics;
                if legacy {
                    self.phase_ticked = true;
                }
                self.run_phase(phase.phase, phase.dt, legacy);
            }
            return;
        }
        if let Some(dt) = read_tick_dt(envelope) {
            if !self.phase_ticked {
                self.run_phase(PhaseKind::PrePhysics, dt, true);
            }
            self.phase_ticked = false;
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            EntityOpMessage::TOPIC => {
                if let Ok(EntityOpMessage(op)) = EntityOpMessage::decode(payload) {
                    match op {
                        EntityOp::SetComponent {
                            entity_id,
                            name,
                            json,
                        } => {
                            if let Some(factory) = self.factories.get(&name) {
                                let result = serde_json::from_str(&json)
                                    .map_err(|error| error.to_string())
                                    .and_then(|params| {
                                        let mut behaviour = factory();
                                        behaviour.configure(&params)?;
                                        Ok(behaviour)
                                    });
                                match result {
                                    Ok(behaviour) => { self.behaviours.insert((entity_id, name), behaviour); }
                                    Err(error) => eprintln!("gameplay: behavior `{name}` on entity {entity_id} from {}: {error}", envelope.sender),
                                }
                            }
                        }
                        EntityOp::RemoveComponent { entity_id, name } => {
                            self.behaviours.remove(&(entity_id, name));
                        }
                        EntityOp::Despawn { entity_id } => {
                            self.behaviours.retain(|(id, _), _| *id != entity_id);
                            self.positions.remove(&entity_id);
                            self.targets.remove(&entity_id);
                        }
                        EntityOp::Reset => {
                            self.behaviours.clear();
                            self.positions.clear();
                            self.targets.clear();
                            self.area_obstacles.clear();
                            self.effective_obstacles.clear();
                            self.actors.set_obstacles(Vec::new());
                            self.paused = false;
                        }
                        _ => {}
                    }
                }
            }
            bones_messages::game::Event::TOPIC => {
                if let Ok(event) = bones_messages::game::Event::decode(payload) {
                    let mut emitted = Vec::new();
                    let mut commands = Vec::new();
                    let mut velocities: BTreeMap<u32, VelocityProposal> = BTreeMap::new();
                    for ((entity, _), behaviour) in &mut self.behaviours {
                        let mut proposals = Vec::new();
                        let position = self.positions.get(entity).copied();
                        let target =
                            nearest_target(*entity, position, &self.positions, &self.targets);
                        let velocity = self.queries.as_ref().and_then(|service| {
                            service
                                .read()
                                .ok()
                                .and_then(|world| world.velocity(*entity))
                        });
                        let mut ctx = BehaviourCtx {
                            entity: *entity,
                            position,
                            target,
                            velocity,
                            components: self.components.as_ref(),
                            queries: self.queries.as_ref(),
                            proposals: &mut proposals,
                            events: &mut emitted,
                            commands: &mut commands,
                        };
                        behaviour.on_event(*entity, &event, &mut ctx);
                        for proposal in proposals {
                            if velocities
                                .get(entity)
                                .is_none_or(|old| proposal.priority > old.priority)
                            {
                                velocities.insert(*entity, proposal);
                            }
                        }
                    }
                    self.publish_named_events(emitted);
                    self.publish_commands(commands);
                    for (entity_id, velocity) in velocities {
                        self.publish(&EntityOpMessage(EntityOp::SetVelocity {
                            entity_id,
                            vx: velocity.vx,
                            vy: velocity.vy,
                        }));
                    }
                    if event.name == "actor.defeated" {
                        self.behaviours.retain(|(id, _), _| *id != event.entity);
                    }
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
                    self.targets.insert(target.entity_id);
                    self.actors.set_target(target.entity_id);
                }
            }
            Untarget::TOPIC => {
                if let Ok(untarget) = Untarget::decode(payload) {
                    self.targets.remove(&untarget.entity_id);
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
                    self.paused = pause.paused;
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
                    self.positions
                        .insert(transform.entity_id, (transform.x, transform.y));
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
