//! The kit's logic with no engine attached: actors, the target, ticks, and
//! swings in; [`Event`]s out.

use std::collections::BTreeMap;

use bones_messages::gameplay::Direction;

use crate::config::ActorConfig;
use crate::navigation::{blocked, clear_shot, next_waypoint, Obstacle};

/// Something the module publishes as a result of a tick or a swing.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A moving actor's new velocity, sent to game-core.
    Velocity { entity_id: u32, vx: f32, vy: f32 },
    /// An actor changed state: `idle`, `walk`, `attack`, `hurt`, `death`, or `gone`.
    State { entity_id: u32, state: &'static str },
    /// An actor's attack landed on the target.
    Damage {
        target: u32,
        amount: u8,
        source: (f32, f32),
    },
    /// A swing struck an actor.
    Hit {
        sequence: u32,
        entity_id: u32,
        at: (f32, f32),
    },
    /// An actor fired a projectile; the module moves it from here on.
    Projectile {
        id: u32,
        owner: u32,
        at: (f32, f32),
        velocity: (f32, f32),
        kind: String,
    },
    /// A projectile hit something, ran out of time, or struck a wall.
    ProjectileEnd { id: u32, at: (f32, f32) },
    /// An actor lost its last health; `rewards` is a JSON object of counts.
    Defeated {
        entity_id: u32,
        at: (f32, f32),
        rewards: String,
    },
}

/// One melee swing, as `gameplay/attack` carries it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub sequence: u32,
    pub origin: (f32, f32),
    pub direction: Direction,
    pub reach: f32,
    pub half_width: f32,
    pub damage: u8,
}

/// A box a swing may strike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub entity_id: u32,
    pub at: (f32, f32),
    pub half: [f32; 2],
}

/// The nearest target whose box touches the swing's lane: a rectangle from
/// the origin `reach` long and `2 * half_width` wide. Ties go to the lower id.
pub fn select_target(swing: Swing, targets: impl IntoIterator<Item = Target>) -> Option<Target> {
    let usable = |v: f32| v.is_finite();
    if !(swing.reach > 0.0 && swing.half_width >= 0.0)
        || ![
            swing.origin.0,
            swing.origin.1,
            swing.reach,
            swing.half_width,
        ]
        .into_iter()
        .all(usable)
    {
        return None;
    }
    let mut best: Option<(f32, Target)> = None;
    for target in targets {
        let [half_w, half_h] = target.half;
        if ![target.at.0, target.at.1, half_w, half_h]
            .into_iter()
            .all(usable)
            || half_w < 0.0
            || half_h < 0.0
        {
            continue;
        }
        let dx = target.at.0 - swing.origin.0;
        let dy = target.at.1 - swing.origin.1;
        let (forward, lateral, forward_extent, lateral_extent) = match swing.direction {
            Direction::Up => (-dy, dx, half_h, half_w),
            Direction::Down => (dy, dx, half_h, half_w),
            Direction::Left => (-dx, dy, half_w, half_h),
            Direction::Right => (dx, dy, half_w, half_h),
        };
        let inside = forward + forward_extent >= 0.0
            && forward - forward_extent <= swing.reach
            && lateral.abs() <= swing.half_width + lateral_extent;
        if !inside {
            continue;
        }
        let distance = dx * dx + dy * dy;
        let closer = best.is_none_or(|(best_distance, best_target)| {
            distance < best_distance
                || (distance == best_distance && target.entity_id < best_target.entity_id)
        });
        if closer {
            best = Some((distance, target));
        }
    }
    best.map(|(_, target)| target)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Idle,
    Walk,
    Attack,
    Hurt,
    Death,
    Gone,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Attack => "attack",
            Self::Hurt => "hurt",
            Self::Death => "death",
            Self::Gone => "gone",
        }
    }
}

#[derive(Debug, Clone)]
struct Actor {
    config: ActorConfig,
    /// `None` until game-core reports where the entity is.
    at: Option<(f32, f32)>,
    health: u8,
    mode: Mode,
    /// Seconds left in `attack`, `hurt`, or `death`.
    remaining: f32,
    impact_pending: bool,
    cooldown: f32,
    shot_cooldown: f32,
    patrol_index: usize,
    patrol_wait: f32,
}

impl Actor {
    fn moves(&self) -> bool {
        self.config.chase.is_some()
            || self.config.melee.is_some()
            || self.config.patrol.is_some()
            || self.config.flee.is_some()
    }

    fn alive(&self) -> bool {
        self.health > 0
    }
}

/// A projectile in flight.
#[derive(Debug, Clone)]
struct Shot {
    at: (f32, f32),
    velocity: (f32, f32),
    life: f32,
    radius: f32,
    damage: u8,
}

/// Every actor, the targets, the obstacles, the projectiles in flight, and
/// whether the world is paused.
#[derive(Debug, Default)]
pub struct Actors {
    actors: BTreeMap<u32, Actor>,
    /// Entities actors pursue and attack, with their last known positions.
    targets: BTreeMap<u32, Option<(f32, f32)>>,
    obstacles: Vec<Obstacle>,
    shots: BTreeMap<u32, Shot>,
    next_shot: u32,
    paused: bool,
    last_sequence: Option<u32>,
}

impl Actors {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares, or replaces, an actor. A replaced actor keeps its position.
    pub fn declare(&mut self, entity_id: u32, config: ActorConfig) {
        let at = self.actors.get(&entity_id).and_then(|actor| actor.at);
        self.actors.insert(
            entity_id,
            Actor {
                health: config.health,
                config,
                at,
                mode: Mode::Idle,
                remaining: 0.0,
                impact_pending: false,
                cooldown: 0.0,
                shot_cooldown: 0.0,
                patrol_index: 0,
                patrol_wait: 0.0,
            },
        );
    }

    pub fn remove(&mut self, entity_id: u32) {
        self.actors.remove(&entity_id);
    }

    /// Adds an entity to the targets; each actor goes for the nearest one.
    pub fn set_target(&mut self, entity_id: u32) {
        self.targets.entry(entity_id).or_insert(None);
    }

    /// Removes an entity from the targets.
    pub fn untarget(&mut self, entity_id: u32) {
        self.targets.remove(&entity_id);
    }

    /// Replaces the boxes actors walk around and projectiles stop at.
    pub fn set_obstacles(&mut self, obstacles: Vec<Obstacle>) {
        self.obstacles = obstacles;
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Removes every actor and forgets the target.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn len(&self) -> usize {
        self.actors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.actors.is_empty()
    }

    pub(crate) fn movement_locked(&self, entity_id: u32) -> bool {
        self.actors.get(&entity_id).is_some_and(|actor| {
            matches!(
                actor.mode,
                Mode::Attack | Mode::Hurt | Mode::Death | Mode::Gone
            )
        })
    }

    /// Records where game-core put an entity. Defeated actors keep the
    /// position they fell at.
    pub fn update_position(&mut self, entity_id: u32, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if let Some(at) = self.targets.get_mut(&entity_id) {
            *at = Some((x, y));
        }
        if let Some(actor) = self.actors.get_mut(&entity_id) {
            if actor.alive() {
                actor.at = Some((x, y));
            }
        }
    }

    /// Advances every actor by `dt` seconds.
    pub fn tick(&mut self, dt: f32) -> Vec<Event> {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let mut events = Vec::new();
        let targets: Vec<(u32, (f32, f32))> = self
            .targets
            .iter()
            .filter_map(|(&id, at)| at.map(|at| (id, at)))
            .collect();
        for (&entity_id, actor) in &mut self.actors {
            if actor.mode == Mode::Gone {
                continue;
            }
            if self.paused {
                if actor.alive() && actor.moves() {
                    events.push(Event::Velocity {
                        entity_id,
                        vx: 0.0,
                        vy: 0.0,
                    });
                }
                continue;
            }
            let target = actor.at.and_then(|at| nearest(&targets, at, entity_id));
            step(entity_id, actor, target, &self.obstacles, dt, &mut events);
        }
        if !self.paused {
            self.launch(&mut events);
            self.fly(&targets, dt, &mut events);
        }
        events
    }

    /// Gives every newly fired projectile an id and starts tracking it.
    fn launch(&mut self, events: &mut [Event]) {
        for event in events.iter_mut() {
            if let Event::Projectile {
                id,
                owner,
                at,
                velocity,
                ..
            } = event
            {
                let Some(ranged) = self
                    .actors
                    .get(owner)
                    .and_then(|a| a.config.ranged.as_ref())
                else {
                    continue;
                };
                self.next_shot = self.next_shot.wrapping_add(1);
                *id = self.next_shot;
                self.shots.insert(
                    *id,
                    Shot {
                        at: *at,
                        velocity: *velocity,
                        life: ranged.life,
                        radius: ranged.radius,
                        damage: ranged.damage,
                    },
                );
            }
        }
    }

    /// Moves projectiles; one ends on a target, a wall, or at the end of its life.
    fn fly(&mut self, targets: &[(u32, (f32, f32))], dt: f32, events: &mut Vec<Event>) {
        let mut ended = Vec::new();
        for (&id, shot) in &mut self.shots {
            shot.at.0 += shot.velocity.0 * dt;
            shot.at.1 += shot.velocity.1 * dt;
            shot.life -= dt;
            let struck = targets.iter().find(|(_, (tx, ty))| {
                (tx - shot.at.0).powi(2) + (ty - shot.at.1).powi(2) <= shot.radius.powi(2)
            });
            if let Some(&(target, _)) = struck {
                events.push(Event::Damage {
                    target,
                    amount: shot.damage,
                    source: shot.at,
                });
            }
            if struck.is_some() || shot.life <= 0.0 || blocked(&self.obstacles, shot.at, 0.0) {
                events.push(Event::ProjectileEnd { id, at: shot.at });
                ended.push(id);
            }
        }
        for id in ended {
            self.shots.remove(&id);
        }
    }

    /// Strikes the nearest living actor in the swing's lane. A swing with a
    /// sequence already seen is ignored, so a repeated message hits once.
    pub fn attack(&mut self, swing: Swing) -> Vec<Event> {
        if self.last_sequence == Some(swing.sequence) {
            return Vec::new();
        }
        self.last_sequence = Some(swing.sequence);
        let targets = self.actors.iter().filter_map(|(&entity_id, actor)| {
            let at = actor.at?;
            actor.alive().then_some(Target {
                entity_id,
                at,
                half: actor.config.half,
            })
        });
        let Some(struck) = select_target(swing, targets) else {
            return Vec::new();
        };
        let actor = self
            .actors
            .get_mut(&struck.entity_id)
            .expect("the struck actor was just listed");
        let mut events = vec![Event::Hit {
            sequence: swing.sequence,
            entity_id: struck.entity_id,
            at: struck.at,
        }];
        actor.health = actor.health.saturating_sub(swing.damage.max(1));
        actor.impact_pending = false;
        if let Some(melee) = actor.config.melee {
            actor.cooldown = melee.cooldown;
        }
        if actor.alive() {
            if actor.config.hurt > 0.0 {
                enter(
                    struck.entity_id,
                    actor,
                    Mode::Hurt,
                    actor.config.hurt,
                    &mut events,
                );
            }
        } else {
            events.push(Event::Defeated {
                entity_id: struck.entity_id,
                at: struck.at,
                rewards: serde_json::to_string(&actor.config.rewards)
                    .expect("a map of counts serialises"),
            });
            enter(
                struck.entity_id,
                actor,
                Mode::Death,
                actor.config.death,
                &mut events,
            );
            if actor.config.death <= 0.0 {
                enter(struck.entity_id, actor, Mode::Gone, 0.0, &mut events);
            }
        }
        events
    }
}

/// The nearest target to `at`, never the actor itself. Ties go to the lower id.
fn nearest(targets: &[(u32, (f32, f32))], at: (f32, f32), own: u32) -> Option<(u32, (f32, f32))> {
    targets
        .iter()
        .filter(|(id, _)| *id != own)
        .min_by(|(_, a), (_, b)| {
            let da = (a.0 - at.0).powi(2) + (a.1 - at.1).powi(2);
            let db = (b.0 - at.0).powi(2) + (b.1 - at.1).powi(2);
            da.total_cmp(&db)
        })
        .copied()
}

/// The velocity that walks from `at` toward `goal` at `speed`, around obstacles.
fn steer(
    obstacles: &[Obstacle],
    at: (f32, f32),
    goal: (f32, f32),
    speed: f32,
    margin: f32,
) -> (f32, f32) {
    let Some(point) = next_waypoint(obstacles, at, goal, margin) else {
        return (0.0, 0.0);
    };
    let (dx, dy) = (point.0 - at.0, point.1 - at.1);
    let length = (dx * dx + dy * dy).sqrt();
    if length <= f32::EPSILON {
        (0.0, 0.0)
    } else {
        (dx / length * speed, dy / length * speed)
    }
}

fn enter(entity_id: u32, actor: &mut Actor, mode: Mode, seconds: f32, events: &mut Vec<Event>) {
    actor.mode = mode;
    actor.remaining = seconds;
    if actor.moves() && mode != Mode::Walk {
        events.push(Event::Velocity {
            entity_id,
            vx: 0.0,
            vy: 0.0,
        });
    }
    events.push(Event::State {
        entity_id,
        state: mode.name(),
    });
}

/// One actor's tick: timed states run out, an attack lands at its impact
/// point, then a free actor attacks, walks, or idles.
fn step(
    entity_id: u32,
    actor: &mut Actor,
    target: Option<(u32, (f32, f32))>,
    obstacles: &[Obstacle],
    dt: f32,
    events: &mut Vec<Event>,
) {
    actor.cooldown = (actor.cooldown - dt).max(0.0);
    actor.shot_cooldown = (actor.shot_cooldown - dt).max(0.0);
    let distance = match (actor.at, target) {
        (Some((x, y)), Some((_, (tx, ty)))) => Some(((tx - x).powi(2) + (ty - y).powi(2)).sqrt()),
        _ => None,
    };

    if matches!(actor.mode, Mode::Attack | Mode::Hurt | Mode::Death) {
        actor.remaining = (actor.remaining - dt).max(0.0);
        if let (Mode::Attack, Some(melee)) = (actor.mode, actor.config.melee) {
            let impact_left = melee.duration * (1.0 - melee.impact);
            if actor.impact_pending && actor.remaining <= impact_left {
                actor.impact_pending = false;
                if let (Some(d), Some((target, _)), Some(at)) = (distance, target, actor.at) {
                    if d <= melee.hit_range {
                        events.push(Event::Damage {
                            target,
                            amount: melee.damage,
                            source: at,
                        });
                    }
                }
            }
        }
        if actor.remaining > 0.0 {
            if actor.moves() {
                events.push(Event::Velocity {
                    entity_id,
                    vx: 0.0,
                    vy: 0.0,
                });
            }
            return;
        }
        match actor.mode {
            Mode::Death => {
                enter(entity_id, actor, Mode::Gone, 0.0, events);
                return;
            }
            Mode::Attack => {
                actor.cooldown = actor.config.melee.map_or(0.0, |melee| melee.cooldown);
            }
            _ => {}
        }
    }

    if let (Some(ranged), Some(d), Some(at), Some((_, goal))) =
        (actor.config.ranged.clone(), distance, actor.at, target)
    {
        if d <= ranged.range
            && d > f32::EPSILON
            && actor.shot_cooldown <= 0.0
            && clear_shot(obstacles, at, goal)
        {
            actor.shot_cooldown = ranged.cooldown;
            let scale = ranged.speed / d;
            events.push(Event::Projectile {
                id: 0,
                owner: entity_id,
                at,
                velocity: ((goal.0 - at.0) * scale, (goal.1 - at.1) * scale),
                kind: ranged.kind,
            });
        }
    }

    if !actor.moves() {
        if actor.mode != Mode::Idle {
            enter(entity_id, actor, Mode::Idle, 0.0, events);
        }
        return;
    }

    if let (Some(melee), Some(d)) = (actor.config.melee, distance) {
        if d <= melee.range && actor.cooldown <= 0.0 {
            actor.impact_pending = true;
            enter(entity_id, actor, Mode::Attack, melee.duration, events);
            return;
        }
    }

    let (vx, vy) = wanted_velocity(actor, target, distance, obstacles, dt);
    let wanted = if vx == 0.0 && vy == 0.0 {
        Mode::Idle
    } else {
        Mode::Walk
    };
    if actor.mode != wanted {
        actor.mode = wanted;
        events.push(Event::State {
            entity_id,
            state: wanted.name(),
        });
    }
    events.push(Event::Velocity { entity_id, vx, vy });
}

/// Where a free actor walks: away when fleeing, toward a target it chases,
/// along its patrol when no target is near, or nowhere.
fn wanted_velocity(
    actor: &mut Actor,
    target: Option<(u32, (f32, f32))>,
    distance: Option<f32>,
    obstacles: &[Obstacle],
    dt: f32,
) -> (f32, f32) {
    let Some(at) = actor.at else {
        return (0.0, 0.0);
    };
    let margin = actor.config.half[0]
        .min(actor.config.half[1])
        .min(crate::navigation::CELL);
    if let (Some(flee), Some(d), Some((_, from))) = (actor.config.flee, distance, target) {
        let hurt_enough = flee.health.is_none_or(|limit| actor.health <= limit);
        if hurt_enough && d < flee.distance && d > f32::EPSILON {
            let away = ((at.0 - from.0) / d, (at.1 - from.1) / d);
            let ahead = (at.0 + away.0 * margin * 2.0, at.1 + away.1 * margin * 2.0);
            if !blocked(obstacles, ahead, margin) {
                return (away.0 * flee.speed, away.1 * flee.speed);
            }
            // Cornered: slide along whichever axis is open.
            for side in [(away.0.signum(), 0.0), (0.0, away.1.signum())] {
                let ahead = (at.0 + side.0 * margin * 2.0, at.1 + side.1 * margin * 2.0);
                if side != (0.0, 0.0) && !blocked(obstacles, ahead, margin) {
                    return (side.0 * flee.speed, side.1 * flee.speed);
                }
            }
            return (0.0, 0.0);
        }
    }
    let in_melee_range =
        matches!((actor.config.melee, distance), (Some(m), Some(d)) if d <= m.range);
    if let (Some(chase), Some((_, goal)), Some(d)) = (actor.config.chase, target, distance) {
        if d <= chase.awareness {
            if in_melee_range || d <= chase.stop.max(f32::EPSILON) {
                return (0.0, 0.0);
            }
            return steer(obstacles, at, goal, chase.speed, margin);
        }
    }
    if let Some(patrol) = &actor.config.patrol {
        if actor.patrol_wait > 0.0 {
            actor.patrol_wait = (actor.patrol_wait - dt).max(0.0);
            return (0.0, 0.0);
        }
        let index = actor.patrol_index % patrol.points.len();
        let [px, py] = patrol.points[index];
        let near = (px - at.0).powi(2) + (py - at.1).powi(2)
            <= (patrol.speed * dt.max(1.0 / 60.0)).powi(2) + 1.0;
        if near {
            actor.patrol_index = (index + 1) % patrol.points.len();
            actor.patrol_wait = patrol.wait;
            return (0.0, 0.0);
        }
        return steer(obstacles, at, (px, py), patrol.speed, margin);
    }
    (0.0, 0.0)
}

#[cfg(test)]
mod tests;
