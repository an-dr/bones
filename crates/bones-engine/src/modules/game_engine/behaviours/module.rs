//! The `game-behaviours` native module: runs [`Actors`] on the bus.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use crate::infra::runner::read_tick_dt;
use crate::modules::game_engine::components::{ComponentService, QueryService};
use bones_engine_messages::game_behaviours::{
    Actor, Attack, Damage, Defeated, Gravity, Hit, Obstacles, Pause, Projectile, ProjectileEnd,
    Remove, ScriptBehaviour as ScriptRegistration, State, Target, Timer, Tween, Untarget,
};
use bones_engine_messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_engine_messages::game_input::{Axis, Pressed, Released};
use bones_engine_messages::tick::{Phase, PhaseKind};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};
use serde_json::Value;

use crate::modules::game_engine::behaviours::actors::{Actors, Event, Swing};
use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourFactory};
use crate::modules::game_engine::behaviours::builtin;
use crate::modules::game_engine::behaviours::config::ActorConfig;
use crate::modules::game_engine::behaviours::navigation::Obstacle;
use crate::modules::game_engine::behaviours::script::{ScriptBehaviour, ScriptSpec};

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "game-behaviours";

/// Checks the parameters of one behaviour component, without attaching it.
pub type BehaviourValidator = Box<dyn Fn(&Value) -> Result<(), String> + Send + Sync>;

type SharedFactory = Arc<dyn Fn() -> Box<dyn Behaviour> + Send + Sync>;

/// The native module. Register it next to game-core:
///
/// ```ignore
/// Kernel::new().module(GameCore::new()).module(Behaviours::new())
/// ```
///
/// It moves actors by sending `game-core/entity-op` velocity commands, so an
/// actor's entity should be a game-core body.
pub struct Behaviours {
    actors: Actors,
    bus: Option<Bus>,
    components: Option<ComponentService>,
    queries: Option<QueryService>,
    /// Reaches the owners of script behaviours.
    registry: Option<Registry>,
    scripts: BTreeMap<String, ScriptSpec>,
    /// Script behaviours whose owner stopped answering for them.
    gone: Arc<Mutex<BTreeSet<String>>>,
    factories: BTreeMap<String, SharedFactory>,
    /// Names still bound to the built-in behaviour, which a game may replace.
    builtins: BTreeSet<String>,
    area_obstacles: Vec<Obstacle>,
    effective_obstacles: Vec<Obstacle>,
    phase_ticked: bool,
}

impl Default for Behaviours {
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
            components: None,
            queries: None,
            registry: None,
            scripts: BTreeMap::new(),
            gone: Arc::default(),
            factories,
            builtins,
            area_obstacles: Vec::new(),
            effective_obstacles: Vec::new(),
            phase_ticked: false,
        }
    }
}

impl Behaviours {
    /// A module with the built-in behaviours.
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
        self.forget_gone_scripts();
    }

    /// A new instance of the behaviour a component name stands for.
    fn instance(&self, name: &str) -> Option<Box<dyn Behaviour>> {
        if let Some(factory) = self.factories.get(name) {
            return Some(factory());
        }
        let spec = self.scripts.get(name)?.clone();
        Some(Box::new(ScriptBehaviour::new(
            name,
            spec,
            self.registry.clone()?,
            self.gone.clone(),
        )))
    }

    fn attach(&mut self, entity: u32, name: &str, json: &str, sender: &str) {
        let Some(mut behaviour) = self.instance(name) else {
            return;
        };
        let configured = serde_json::from_str(json)
            .map_err(|error| error.to_string())
            .and_then(|params| behaviour.configure(&params));
        match configured {
            Ok(()) => {
                let events = self.actors.attach(entity, name, behaviour);
                self.publish_events(events);
            }
            Err(error) => {
                eprintln!(
                    "game-behaviours: behaviour `{name}` on entity {entity} from {sender}: {error}"
                )
            }
        }
    }

    /// Takes on a behaviour another endpoint implements, for the entities
    /// that already carry its component as well as later ones.
    fn register_script(&mut self, owner: &str, registration: &ScriptRegistration<'_>) {
        let name = registration.name;
        let spec = if self.factories.contains_key(name) {
            Err("the engine or the game implements that name".to_string())
        } else if self.registry.is_none() {
            Err("this application has no direct-call registry".to_string())
        } else {
            ScriptSpec::from_registration(owner, registration)
        };
        match spec {
            Ok(spec) => {
                self.scripts.insert(name.into(), spec);
                if let Ok(mut gone) = self.gone.lock() {
                    gone.remove(name);
                }
            }
            Err(error) => {
                eprintln!("game-behaviours: behaviour `{name}` from {owner}: {error}");
                return;
            }
        }
        let present: Vec<(u32, String)> = self
            .components
            .as_ref()
            .and_then(|store| store.read().ok())
            .map(|store| {
                store
                    .entities_with(name)
                    .filter_map(|id| store.get(id, name).map(|json| (id, json.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        for (entity, json) in present {
            self.attach(entity, name, &json, owner);
        }
    }

    /// Drops script behaviours nobody implements any more.
    fn forget_gone_scripts(&mut self) {
        let gone = match self.gone.lock() {
            Ok(mut gone) => std::mem::take(&mut *gone),
            Err(_) => return,
        };
        for name in gone {
            self.scripts.remove(&name);
            self.actors.detach_all(&name);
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
        self.publish(&bones_engine_messages::game::Event {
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

impl Module for Behaviours {
    fn name(&self) -> &str {
        NAME
    }

    /// `{"inspect": id}` answers what drives the entity, or `null`.
    fn respond(&mut self, _sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        let query: serde_json::Value = serde_json::from_slice(payload).ok()?;
        let entity = u32::try_from(query.get("inspect")?.as_u64()?).ok()?;
        serde_json::to_vec(&self.actors.inspect(entity)).ok()
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        self.queries = ctx.get_service::<QueryService>().cloned();
        self.components = ctx.get_service::<ComponentService>().cloned();
        self.registry = ctx.get_service::<Registry>().cloned();
        self.actors
            .set_services(self.components.clone(), self.queries.clone());
        for topic in [
            Actor::TOPIC,
            Remove::TOPIC,
            Target::TOPIC,
            Untarget::TOPIC,
            Obstacles::TOPIC,
            Pause::TOPIC,
            Attack::TOPIC,
            ScriptRegistration::TOPIC,
            Tween::TOPIC,
            Timer::TOPIC,
            Gravity::TOPIC,
            Pressed::TOPIC,
            Released::TOPIC,
            Axis::TOPIC,
            EntityTransform::TOPIC,
            EntityOpMessage::TOPIC,
            bones_engine_messages::game::Event::TOPIC,
            Phase::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Behaviours {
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
            bones_engine_messages::game::Event::TOPIC => {
                if let Ok(event) = bones_engine_messages::game::Event::decode(payload) {
                    let events = self.actors.event(&event);
                    self.publish_events(events);
                }
            }
            ScriptRegistration::TOPIC => {
                if let Ok(registration) = ScriptRegistration::decode(payload) {
                    self.register_script(&envelope.sender, &registration);
                }
            }
            Tween::TOPIC => {
                if let Ok(tween) = Tween::decode(payload) {
                    self.attach(tween.entity_id, "tween", tween.spec, &envelope.sender);
                }
            }
            Timer::TOPIC => {
                if let Ok(timer) = Timer::decode(payload) {
                    self.attach(timer.entity_id, "timer", timer.spec, &envelope.sender);
                }
            }
            Gravity::TOPIC => {
                if let Ok(gravity) = Gravity::decode(payload) {
                    self.actors.set_gravity(gravity.y);
                }
            }
            Pressed::TOPIC => {
                if let Ok(action) = Pressed::decode(payload) {
                    self.actors.action(action.action, true);
                }
            }
            Released::TOPIC => {
                if let Ok(action) = Released::decode(payload) {
                    self.actors.action(action.action, false);
                }
            }
            Axis::TOPIC => {
                if let Ok(axis) = Axis::decode(payload) {
                    self.actors.axis(axis.action, (axis.x, axis.y));
                }
            }
            Actor::TOPIC => {
                if let Ok(actor) = Actor::decode(payload) {
                    match ActorConfig::parse(actor.config) {
                        Ok(config) => self.actors.declare(actor.entity_id, config),
                        Err(err) => eprintln!(
                            "game-behaviours: actor {} from {}: {err}",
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
                            eprintln!("game-behaviours: obstacles from {}: {err}", envelope.sender)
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
