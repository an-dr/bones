//! The kit's logic with no engine attached: actors, the target, ticks, and
//! swings in; [`Event`]s out.

use std::collections::BTreeMap;

use bones_messages::gameplay::Direction;

use crate::config::ActorConfig;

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
}

impl Actor {
    fn moves(&self) -> bool {
        self.config.chase.is_some() || self.config.melee.is_some()
    }

    fn alive(&self) -> bool {
        self.health > 0
    }
}

/// Every actor, the target, and whether the world is paused.
#[derive(Debug, Default)]
pub struct Actors {
    actors: BTreeMap<u32, Actor>,
    target: Option<u32>,
    target_at: Option<(f32, f32)>,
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
            },
        );
    }

    pub fn remove(&mut self, entity_id: u32) {
        self.actors.remove(&entity_id);
    }

    pub fn set_target(&mut self, entity_id: u32) {
        if self.target != Some(entity_id) {
            self.target = Some(entity_id);
            self.target_at = None;
        }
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

    /// Records where game-core put an entity. Defeated actors keep the
    /// position they fell at.
    pub fn update_position(&mut self, entity_id: u32, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if self.target == Some(entity_id) {
            self.target_at = Some((x, y));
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
        let target = self.target.zip(self.target_at);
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
            step(entity_id, actor, target, dt, &mut events);
        }
        events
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
    dt: f32,
    events: &mut Vec<Event>,
) {
    actor.cooldown = (actor.cooldown - dt).max(0.0);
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

    let in_melee_range =
        matches!((actor.config.melee, distance), (Some(m), Some(d)) if d <= m.range);
    let (vx, vy) = match (actor.config.chase, actor.at, target, distance) {
        (Some(chase), Some((x, y)), Some((_, (tx, ty))), Some(d))
            if !in_melee_range && d > chase.stop.max(f32::EPSILON) && d <= chase.awareness =>
        {
            let scale = chase.speed / d;
            ((tx - x) * scale, (ty - y) * scale)
        }
        _ => (0.0, 0.0),
    };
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

#[cfg(test)]
mod tests;
