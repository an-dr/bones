//! The kit's logic with no engine attached: actors, behaviours, targets,
//! ticks, and swings in; [`Event`]s out.

mod event;

use std::collections::{BTreeMap, HashMap};

use crate::modules::game_engine::components::{ComponentService, QueryService};
use bones_engine_messages::game::Event as GameEvent;
use bones_engine_messages::tick::PhaseKind;

pub use event::Event;

use crate::modules::game_engine::behaviours::actions::Actions;
use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};
use crate::modules::game_engine::behaviours::body::{Body, Mode};
use crate::modules::game_engine::behaviours::builtin::{
    ChaseBehaviour, FleeBehaviour, MeleeBehaviour, PatrolBehaviour, RangedBehaviour,
};
use crate::modules::game_engine::behaviours::config::ActorConfig;
use crate::modules::game_engine::behaviours::navigation::Obstacle;
use crate::modules::game_engine::behaviours::projectiles::Projectiles;
pub use crate::modules::game_engine::behaviours::projectiles::Shot;
pub use crate::modules::game_engine::behaviours::swing::{select_target, Swing, Target};

struct Slot {
    name: String,
    /// Made from the actor format rather than attached by a component.
    from_config: bool,
    behaviour: Box<dyn Behaviour>,
}

#[derive(Default)]
struct Host {
    body: Body,
    /// In tick order: highest priority first, then by name.
    slots: Vec<Slot>,
}

impl Host {
    fn moves(&self) -> bool {
        self.slots.iter().any(|slot| slot.behaviour.moves())
    }

    fn insert(&mut self, slot: Slot) {
        self.slots.retain(|existing| existing.name != slot.name);
        self.slots.push(slot);
        self.slots.sort_by(|a, b| {
            b.behaviour
                .priority()
                .cmp(&a.behaviour.priority())
                .then_with(|| a.name.cmp(&b.name))
        });
    }
}

/// What every invocation reads, apart from the entity itself.
struct World<'a> {
    positions: &'a HashMap<u32, (f32, f32)>,
    targets: &'a BTreeMap<u32, Option<(f32, f32)>>,
    obstacles: &'a [Obstacle],
    components: Option<&'a ComponentService>,
    queries: Option<&'a QueryService>,
    actions: &'a Actions,
    gravity: f32,
}

/// Runs `call` on each slot of one entity with a context, and returns the
/// velocity they agreed on.
fn invoke(
    entity: u32,
    host: &mut Host,
    world: &World<'_>,
    out: &mut Vec<Event>,
    mut call: impl FnMut(&str, &mut dyn Behaviour, &mut BehaviourCtx<'_>),
) -> Option<VelocityProposal> {
    let moves = host.moves();
    let position = world.positions.get(&entity).copied().or(host.body.at);
    let target = position.and_then(|at| nearest(world.targets, at, entity));
    let velocity = world
        .queries
        .and_then(|service| service.read().ok()?.velocity(entity));
    let mut best = None;
    for slot in &mut host.slots {
        let mut ctx = BehaviourCtx {
            entity,
            position,
            target,
            velocity,
            components: world.components,
            queries: world.queries,
            body: &mut host.body,
            actions: world.actions,
            gravity: world.gravity,
            obstacles: world.obstacles,
            moves,
            best: &mut best,
            out,
        };
        call(&slot.name, slot.behaviour.as_mut(), &mut ctx);
    }
    best
}

/// The nearest target to `at`, never the entity itself. Ties go to the lower id.
fn nearest(
    targets: &BTreeMap<u32, Option<(f32, f32)>>,
    at: (f32, f32),
    own: u32,
) -> Option<(u32, (f32, f32))> {
    targets
        .iter()
        .filter(|(&id, _)| id != own)
        .filter_map(|(&id, at)| at.map(|at| (id, at)))
        .min_by(|(_, a), (_, b)| {
            let da = (a.0 - at.0).powi(2) + (a.1 - at.1).powi(2);
            let db = (b.0 - at.0).powi(2) + (b.1 - at.1).powi(2);
            da.total_cmp(&db)
        })
}

/// Every entity with behaviours, the targets, the obstacles, the projectiles
/// in flight, and whether the world is paused.
#[derive(Default)]
pub struct Actors {
    hosts: BTreeMap<u32, Host>,
    positions: HashMap<u32, (f32, f32)>,
    /// Entities actors pursue and attack, with their last known positions.
    targets: BTreeMap<u32, Option<(f32, f32)>>,
    obstacles: Vec<Obstacle>,
    projectiles: Projectiles,
    paused: bool,
    last_sequence: Option<u32>,
    components: Option<ComponentService>,
    queries: Option<QueryService>,
    actions: Actions,
    gravity: f32,
}

/// Borrows everything a context reads, leaving the hosts free to change.
macro_rules! world {
    ($actors:ident) => {
        World {
            positions: &$actors.positions,
            targets: &$actors.targets,
            obstacles: &$actors.obstacles,
            components: $actors.components.as_ref(),
            queries: $actors.queries.as_ref(),
            actions: &$actors.actions,
            gravity: $actors.gravity,
        }
    };
}

impl Actors {
    /// No actors yet, and the built-in behaviours.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives behaviours the shared components and world queries.
    pub fn set_services(
        &mut self,
        components: Option<ComponentService>,
        queries: Option<QueryService>,
    ) {
        self.components = components;
        self.queries = queries;
    }

    /// Declares, or replaces, an actor: the built-in behaviours its
    /// configuration names. A replaced actor keeps its position, and a
    /// behaviour attached by a component of the same name wins over it.
    pub fn declare(&mut self, entity_id: u32, config: ActorConfig) {
        let host = self.hosts.entry(entity_id).or_default();
        host.slots.retain(|slot| !slot.from_config);
        host.body.declare(&config);
        let mut built: Vec<(&str, Box<dyn Behaviour>)> = Vec::new();
        if let Some(chase) = config.chase {
            built.push(("chase", Box::new(ChaseBehaviour::new(chase))));
        }
        if let Some(melee) = config.melee {
            built.push(("melee", Box::new(MeleeBehaviour::new(melee))));
        }
        if let Some(ranged) = config.ranged {
            built.push(("ranged", Box::new(RangedBehaviour::new(ranged))));
        }
        if let Some(patrol) = config.patrol {
            built.push(("patrol", Box::new(PatrolBehaviour::new(patrol))));
        }
        if let Some(flee) = config.flee {
            built.push(("flee", Box::new(FleeBehaviour::new(flee))));
        }
        for (name, behaviour) in built {
            let host = self.hosts.entry(entity_id).or_default();
            if !host.slots.iter().any(|slot| slot.name == name) {
                self.add(entity_id, name.into(), true, behaviour);
            }
        }
        // A component behaviour attached earlier sets up the new body again.
        self.reattach(entity_id);
    }

    fn reattach(&mut self, entity_id: u32) {
        let world = world!(self);
        let Some(host) = self.hosts.get_mut(&entity_id) else {
            return;
        };
        let own: Vec<String> = host
            .slots
            .iter()
            .filter(|slot| !slot.from_config)
            .map(|slot| slot.name.clone())
            .collect();
        let mut ignored = Vec::new();
        invoke(
            entity_id,
            host,
            &world,
            &mut ignored,
            |name, behaviour, ctx| {
                if own.iter().any(|slot| slot == name) {
                    behaviour.attach(entity_id, ctx);
                }
            },
        );
    }

    /// Attaches a behaviour under a component name, replacing one of that name.
    pub fn attach(
        &mut self,
        entity_id: u32,
        name: &str,
        behaviour: Box<dyn Behaviour>,
    ) -> Vec<Event> {
        self.add(entity_id, name.into(), false, behaviour)
    }

    fn add(
        &mut self,
        entity_id: u32,
        name: String,
        from_config: bool,
        behaviour: Box<dyn Behaviour>,
    ) -> Vec<Event> {
        let world = world!(self);
        let host = self.hosts.entry(entity_id).or_default();
        host.insert(Slot {
            name: name.clone(),
            from_config,
            behaviour,
        });
        let mut out = Vec::new();
        invoke(entity_id, host, &world, &mut out, |slot, behaviour, ctx| {
            if slot == name {
                behaviour.attach(entity_id, ctx);
            }
        });
        out
    }

    /// Detaches the behaviour a component of this name attached.
    pub fn detach(&mut self, entity_id: u32, name: &str) {
        if let Some(host) = self.hosts.get_mut(&entity_id) {
            host.slots
                .retain(|slot| slot.from_config || slot.name != name);
            self.prune(entity_id);
        }
    }

    /// Detaches a component behaviour from every entity that has it.
    pub fn detach_all(&mut self, name: &str) {
        let ids: Vec<u32> = self.hosts.keys().copied().collect();
        for id in ids {
            self.detach(id, name);
        }
    }

    /// What drives an entity: its mode, health, and behaviours in tick
    /// order, each with what it shows of itself.
    pub fn inspect(&self, entity_id: u32) -> Option<serde_json::Value> {
        let host = self.hosts.get(&entity_id)?;
        let behaviours: Vec<_> = host
            .slots
            .iter()
            .map(|slot| {
                serde_json::json!({
                    "name": slot.name,
                    "priority": slot.behaviour.priority(),
                    "detail": slot.behaviour.inspect(),
                })
            })
            .collect();
        let mut seen = serde_json::json!({"behaviours": behaviours});
        if host.body.declared {
            seen["mode"] = host.body.mode.name().into();
            seen["health"] = host.body.health.into();
        }
        Some(seen)
    }

    /// Drops a declared actor: its configured behaviours and its health.
    pub fn remove(&mut self, entity_id: u32) {
        if let Some(host) = self.hosts.get_mut(&entity_id) {
            host.slots.retain(|slot| !slot.from_config);
            host.body = Body {
                at: host.body.at,
                ..Body::default()
            };
            self.prune(entity_id);
        }
    }

    /// The entity left the world: its component behaviours and position go.
    pub fn despawned(&mut self, entity_id: u32) {
        self.positions.remove(&entity_id);
        if let Some(at) = self.targets.get_mut(&entity_id) {
            *at = None;
        }
        if let Some(host) = self.hosts.get_mut(&entity_id) {
            host.slots.retain(|slot| slot.from_config);
            self.prune(entity_id);
        }
    }

    fn prune(&mut self, entity_id: u32) {
        if self
            .hosts
            .get(&entity_id)
            .is_some_and(|host| host.slots.is_empty() && !host.body.declared)
        {
            self.hosts.remove(&entity_id);
        }
    }

    /// Adds an entity to the targets; each actor goes for the nearest one.
    pub fn set_target(&mut self, entity_id: u32) {
        let at = self.positions.get(&entity_id).copied();
        self.targets.entry(entity_id).or_insert(at);
    }

    /// Removes an entity from the targets.
    pub fn untarget(&mut self, entity_id: u32) {
        self.targets.remove(&entity_id);
    }

    /// An input action went down or came up.
    pub fn action(&mut self, name: &str, down: bool) {
        if down {
            self.actions.press(name);
        } else {
            self.actions.release(name);
        }
    }

    /// A two-way input action moved.
    pub fn axis(&mut self, name: &str, vector: (f32, f32)) {
        self.actions.turn(name, vector);
    }

    /// The gravity characters fall under, down the screen.
    pub fn set_gravity(&mut self, gravity: f32) {
        self.gravity = if gravity.is_finite() { gravity } else { 0.0 };
    }

    /// Replaces the boxes actors walk around and projectiles stop at.
    pub fn set_obstacles(&mut self, obstacles: Vec<Obstacle>) {
        self.obstacles = obstacles;
    }

    /// Holds or resumes every actor and projectile.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Removes every entity, target, obstacle, and projectile.
    pub fn clear(&mut self) {
        *self = Self {
            components: self.components.take(),
            queries: self.queries.take(),
            // Keys stay down across an area change.
            actions: std::mem::take(&mut self.actions),
            ..Self::default()
        };
    }

    /// The number of declared actors.
    pub fn len(&self) -> usize {
        self.hosts
            .values()
            .filter(|host| host.body.declared)
            .count()
    }

    /// Whether no actor is declared.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Records where game-core put an entity. Defeated actors keep the
    /// position they fell at.
    pub fn update_position(&mut self, entity_id: u32, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.positions.insert(entity_id, (x, y));
        if let Some(at) = self.targets.get_mut(&entity_id) {
            *at = Some((x, y));
        }
        if let Some(host) = self.hosts.get_mut(&entity_id) {
            if host.body.alive() {
                host.body.at = Some((x, y));
            } else if let Some(at) = host.body.at {
                self.positions.insert(entity_id, at);
            }
        }
    }

    /// Advances every entity by one frame's update before physics.
    pub fn tick(&mut self, dt: f32) -> Vec<Event> {
        self.tick_phase(PhaseKind::PrePhysics, dt)
    }

    /// Ticks the behaviours of one frame phase. Timed states and projectiles
    /// advance before physics.
    pub fn tick_phase(&mut self, phase: PhaseKind, dt: f32) -> Vec<Event> {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let leading = phase == PhaseKind::PrePhysics;
        let mut events = Vec::new();
        let world = world!(self);
        for (&entity_id, host) in &mut self.hosts {
            if host.body.mode == Mode::Gone {
                continue;
            }
            if self.paused {
                if leading && host.body.alive() && host.moves() {
                    events.push(stop(entity_id));
                }
                continue;
            }
            if leading {
                host.body.advance(dt);
                if host.body.ended == Some(Mode::Death) {
                    let moves = host.moves();
                    host.body
                        .enter(entity_id, Mode::Gone, 0.0, moves, &mut events);
                    continue;
                }
            }
            if !host.body.alive() {
                if leading && host.moves() {
                    events.push(stop(entity_id));
                }
                continue;
            }
            let disabled = host.body.disabled.clone();
            let best = invoke(
                entity_id,
                host,
                &world,
                &mut events,
                |name, behaviour, ctx| {
                    if behaviour.phase() == phase && !disabled.contains(name) {
                        behaviour.tick(entity_id, ctx, dt);
                    }
                },
            );
            if leading {
                settle(entity_id, host, best, &mut events);
            } else if let Some(velocity) = best.filter(|_| !host.body.locked()) {
                events.push(Event::Velocity {
                    entity_id,
                    vx: velocity.vx,
                    vy: velocity.vy,
                });
            }
        }
        if !self.paused && leading {
            self.projectiles.launch(&mut events);
            let targets: Vec<_> = self
                .targets
                .iter()
                .filter_map(|(&id, at)| at.map(|at| (id, at)))
                .collect();
            self.projectiles
                .fly(&targets, &self.obstacles, dt, &mut events);
        }
        if leading {
            self.actions.settle();
        }
        events
    }

    /// Hands a named event to every living entity's behaviours.
    pub fn event(&mut self, event: &GameEvent<'_>) -> Vec<Event> {
        if self.paused {
            return Vec::new();
        }
        let mut out = Vec::new();
        let world = world!(self);
        for (&entity_id, host) in &mut self.hosts {
            // The dead hear only of their own defeat.
            let own_defeat = event.name == "actor.defeated" && event.entity == entity_id;
            if !host.body.alive() && !own_defeat {
                continue;
            }
            let disabled = host.body.disabled.clone();
            let best = invoke(entity_id, host, &world, &mut out, |name, behaviour, ctx| {
                if !disabled.contains(name) {
                    behaviour.on_event(entity_id, event, ctx);
                }
            });
            if let Some(velocity) = best.filter(|_| !host.body.locked()) {
                out.push(Event::Velocity {
                    entity_id,
                    vx: velocity.vx,
                    vy: velocity.vy,
                });
            }
        }
        self.projectiles.launch(&mut out);
        out
    }

    /// Strikes the nearest living actor in the swing's lane. A swing with a
    /// sequence already seen is ignored, so a repeated message hits once.
    pub fn attack(&mut self, swing: Swing) -> Vec<Event> {
        if self.last_sequence == Some(swing.sequence) {
            return Vec::new();
        }
        self.last_sequence = Some(swing.sequence);
        let targets = self.hosts.iter().filter_map(|(&entity_id, host)| {
            let at = host.body.at?;
            (host.body.declared && host.body.alive()).then_some(Target {
                entity_id,
                at,
                half: host.body.half,
            })
        });
        let Some(struck) = select_target(swing, targets) else {
            return Vec::new();
        };
        let id = struck.entity_id;
        let mut events = vec![Event::Hit {
            sequence: swing.sequence,
            entity_id: id,
            at: struck.at,
        }];
        let world = world!(self);
        let host = self
            .hosts
            .get_mut(&id)
            .expect("the struck actor was just listed");
        host.body.health = host.body.health.saturating_sub(swing.damage.max(1));
        invoke(id, host, &world, &mut events, |_, behaviour, ctx| {
            behaviour.on_hit(id, ctx);
        });
        let moves = host.moves();
        if host.body.alive() {
            if host.body.hurt > 0.0 {
                let seconds = host.body.hurt;
                host.body.enter(id, Mode::Hurt, seconds, moves, &mut events);
            }
            events.push(Event::Named {
                name: "actor.hurt".into(),
                entity: id,
                data: serde_json::json!({"health": host.body.health}),
            });
        } else {
            events.push(Event::Defeated {
                entity_id: id,
                at: struck.at,
                rewards: serde_json::to_string(&host.body.rewards)
                    .expect("a map of counts serialises"),
            });
            let seconds = host.body.death;
            host.body
                .enter(id, Mode::Death, seconds, moves, &mut events);
            if seconds <= 0.0 {
                host.body.enter(id, Mode::Gone, 0.0, moves, &mut events);
            }
        }
        events
    }
}

fn stop(entity_id: u32) -> Event {
    Event::Velocity {
        entity_id,
        vx: 0.0,
        vy: 0.0,
    }
}

/// Turns what the behaviours proposed into the entity's velocity and its
/// `idle` or `walk` state.
fn settle(
    entity_id: u32,
    host: &mut Host,
    best: Option<VelocityProposal>,
    events: &mut Vec<Event>,
) {
    let moves = host.moves();
    // A character keeps falling whatever state holds it.
    let character = host.body.is_character;
    if character && (host.body.entered || host.body.locked()) {
        if let Some(best) = best {
            events.push(Event::Velocity {
                entity_id,
                vx: best.vx,
                vy: best.vy,
            });
        }
        return;
    }
    if host.body.entered {
        return;
    }
    if host.body.locked() {
        if moves {
            events.push(stop(entity_id));
        }
        return;
    }
    if !moves && best.is_none() {
        if host.body.declared && host.body.mode != Mode::Idle {
            host.body.enter(entity_id, Mode::Idle, 0.0, false, events);
        }
        return;
    }
    let (vx, vy) = best.map_or((0.0, 0.0), |best| (best.vx, best.vy));
    if host.body.declared {
        // A character's resting jitter is not walking.
        let still = if character {
            vx.abs() < 1.0
        } else {
            vx == 0.0 && vy == 0.0
        };
        let wanted = if still { Mode::Idle } else { Mode::Walk };
        if host.body.mode != wanted {
            host.body.mode = wanted;
            // A state machine animates its entity itself.
            if host.body.machine_state.is_none() {
                events.push(Event::State {
                    entity_id,
                    state: wanted.name(),
                });
            }
        }
    }
    events.push(Event::Velocity { entity_id, vx, vy });
}

#[cfg(test)]
mod tests;
