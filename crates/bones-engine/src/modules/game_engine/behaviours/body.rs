//! What the host keeps about one entity, shared by all its behaviours:
//! health, the built-in timed states, and what behaviours tell each other.

use std::collections::{BTreeMap, BTreeSet};

use crate::modules::game_engine::behaviours::actors::Event;
use crate::modules::game_engine::behaviours::character::Contacts;
use crate::modules::game_engine::behaviours::config::ActorConfig;

/// The built-in lifecycle of an actor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Idle,
    Walk,
    Attack,
    Hurt,
    Death,
    Gone,
}

impl Mode {
    pub fn name(self) -> &'static str {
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

#[derive(Debug)]
pub(crate) struct Body {
    /// Whether the entity takes hits and reports states: a declared actor.
    pub declared: bool,
    pub health: u8,
    /// Half extents of the box a swing must touch.
    pub half: [f32; 2],
    pub rewards: BTreeMap<String, u32>,
    /// Seconds `hurt` and `death` last.
    pub hurt: f32,
    pub death: f32,
    /// Where it stood when last alive.
    pub at: Option<(f32, f32)>,
    pub mode: Mode,
    /// Seconds left in a timed state.
    pub remaining: f32,
    /// Set by [`Body::enter`], cleared at the start of a tick.
    pub entered: bool,
    /// The timed state that ran out this tick.
    pub ended: Option<Mode>,
    pub hold_range: Option<f32>,
    pub disabled: BTreeSet<String>,
    pub machine_state: Option<String>,
    /// Whether a character resolves this entity's motion.
    pub is_character: bool,
    pub contacts: Contacts,
    /// A vertical speed asked of the character this tick.
    pub launch: Option<f32>,
    /// What to keep of an upward speed, asked this tick.
    pub cut: Option<f32>,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            declared: false,
            health: 1,
            half: [16.0, 16.0],
            rewards: BTreeMap::new(),
            hurt: 0.0,
            death: 0.0,
            at: None,
            mode: Mode::Idle,
            remaining: 0.0,
            entered: false,
            ended: None,
            hold_range: None,
            disabled: BTreeSet::new(),
            machine_state: None,
            is_character: false,
            contacts: Contacts::default(),
            launch: None,
            cut: None,
        }
    }
}

impl Body {
    /// Makes the entity an actor with full health, keeping where it stands
    /// and what its component behaviours told the host.
    pub fn declare(&mut self, config: &ActorConfig) {
        *self = Self {
            declared: true,
            health: config.health,
            half: config.half,
            rewards: config.rewards.clone(),
            hurt: config.hurt,
            death: config.death,
            at: self.at,
            disabled: std::mem::take(&mut self.disabled),
            machine_state: self.machine_state.take(),
            is_character: self.is_character,
            contacts: self.contacts,
            ..Self::default()
        };
    }

    pub fn alive(&self) -> bool {
        !(self.declared && self.health == 0)
    }

    /// Whether a timed state holds the entity.
    pub fn locked(&self) -> bool {
        match self.mode {
            Mode::Attack | Mode::Hurt | Mode::Death => self.remaining > 0.0,
            Mode::Gone => true,
            Mode::Idle | Mode::Walk => false,
        }
    }

    /// Switches state, stopping a walking entity, and reports it.
    pub fn enter(
        &mut self,
        entity_id: u32,
        mode: Mode,
        seconds: f32,
        moves: bool,
        out: &mut Vec<Event>,
    ) {
        self.mode = mode;
        self.remaining = seconds;
        self.entered = true;
        if moves && mode != Mode::Walk {
            out.push(Event::Velocity {
                entity_id,
                vx: 0.0,
                vy: 0.0,
            });
        }
        out.push(Event::State {
            entity_id,
            state: mode.name(),
        });
    }

    /// Runs a timed state down by `dt`.
    pub fn advance(&mut self, dt: f32) {
        self.entered = false;
        self.ended = None;
        if matches!(self.mode, Mode::Attack | Mode::Hurt | Mode::Death) && self.remaining > 0.0 {
            self.remaining = (self.remaining - dt).max(0.0);
            if self.remaining <= 0.0 {
                self.ended = Some(self.mode);
            }
        }
    }
}
