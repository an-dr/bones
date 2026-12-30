//! Typed `game-behaviours/*` messages: the contract of the `game-behaviours` module, the
//! kit of reusable behaviours (health, chasing, melee, rewards) that a game
//! attaches to game-core entities by configuration instead of code.
//!
//! - An owner declares an actor (`Actor`) for an entity it spawned, names the
//!   entity actors pursue (`Target`), and removes actors (`Remove`).
//! - Anyone may swing at actors (`Attack`); the module confirms the struck
//!   actor (`Hit`), reports a defeat with its rewards (`Defeated`), and
//!   reports what each actor is doing (`State`) so its owner can animate it.
//! - Actors hurt the target with `Damage`; `Pause` freezes every actor.

use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

fn read_bool(reader: &mut Reader<'_>, message: &'static str) -> Result<bool, DecodeError> {
    match reader.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        tag => Err(DecodeError::InvalidTag { message, tag }),
    }
}

/// Declares, or replaces, the behaviours of a game-core entity the sender spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor<'a> {
    /// The game-core entity.
    pub entity_id: u32,
    /// The behaviours as JSON, in the `game-behaviours` actor format.
    pub config: &'a str,
}

impl Message for Actor<'_> {
    const TOPIC: &'static str = "game-behaviours/actor";
}

impl EncodeMessage for Actor<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.entity_id)
            .bytes(self.config.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Actor<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            entity_id: reader.read_u32()?,
            config: reader.read_str_rest()?,
        })
    }
}

macro_rules! entity_message {
    ($(#[$doc:meta])* $name:ident, $topic:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name {
            /// The game-core entity.
            pub entity_id: u32,
        }

        impl Message for $name {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name {
            fn encode(&self) -> Vec<u8> {
                Writer::new().u32(self.entity_id).finish()
            }
        }

        impl<'a> DecodeMessage<'a> for $name {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                let mut reader = Reader::new(payload);
                let entity_id = reader.read_u32()?;
                reader.finish()?;
                Ok(Self { entity_id })
            }
        }
    };
}

entity_message!(
    /// Removes an actor's behaviours; the entity itself stays in game-core.
    Remove,
    "game-behaviours/remove"
);
entity_message!(
    /// Adds an entity that actors pursue and hurt, such as a player; each
    /// actor goes for the nearest target.
    Target,
    "game-behaviours/target"
);
entity_message!(
    /// Removes an entity from the targets.
    Untarget,
    "game-behaviours/untarget"
);

/// Freezes or resumes every actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pause {
    /// `true` freezes, `false` resumes.
    pub paused: bool,
}

impl Message for Pause {
    const TOPIC: &'static str = "game-behaviours/pause";
}

impl EncodeMessage for Pause {
    fn encode(&self) -> Vec<u8> {
        Writer::new().u8(u8::from(self.paused)).finish()
    }
}

impl<'a> DecodeMessage<'a> for Pause {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let paused = read_bool(&mut reader, "game-behaviours pause")?;
        reader.finish()?;
        Ok(Self { paused })
    }
}

/// Cardinal direction of a melee swing; screen y grows downward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums)]
pub enum Direction {
    /// Toward negative y.
    Up,
    /// Toward positive y.
    Down,
    /// Toward negative x.
    Left,
    /// Toward positive x.
    Right,
}

impl Direction {
    fn tag(self) -> u8 {
        match self {
            Self::Up => 0,
            Self::Down => 1,
            Self::Left => 2,
            Self::Right => 3,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, DecodeError> {
        match tag {
            0 => Ok(Self::Up),
            1 => Ok(Self::Down),
            2 => Ok(Self::Left),
            3 => Ok(Self::Right),
            tag => Err(DecodeError::InvalidTag {
                message: "game-behaviours direction",
                tag,
            }),
        }
    }
}

/// One melee swing from a world point. The module strikes at most the
/// nearest living actor in the swing's lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attack {
    /// The swing's number; a repeated number is ignored.
    pub sequence: u32,
    /// The swing's origin.
    pub x: f32,
    /// The swing's origin.
    pub y: f32,
    /// Where the swing points.
    pub direction: Direction,
    /// How far forward the lane reaches.
    pub reach: f32,
    /// Half the lane's width.
    pub half_width: f32,
    /// Health the struck actor loses.
    pub damage: u8,
}

impl Message for Attack {
    const TOPIC: &'static str = "game-behaviours/attack";
}

impl EncodeMessage for Attack {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.sequence)
            .f32(self.x)
            .f32(self.y)
            .u8(self.direction.tag())
            .f32(self.reach)
            .f32(self.half_width)
            .u8(self.damage)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Attack {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            sequence: reader.read_u32()?,
            x: reader.read_f32()?,
            y: reader.read_f32()?,
            direction: Direction::from_tag(reader.read_u8()?)?,
            reach: reader.read_f32()?,
            half_width: reader.read_f32()?,
            damage: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

/// The actor a swing struck, where it stood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// The swing's number.
    pub sequence: u32,
    /// The struck actor.
    pub entity_id: u32,
    /// Where it stood.
    pub x: f32,
    /// Where it stood.
    pub y: f32,
}

impl Message for Hit {
    const TOPIC: &'static str = "game-behaviours/hit";
}

impl EncodeMessage for Hit {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.sequence)
            .u32(self.entity_id)
            .f32(self.x)
            .f32(self.y)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Hit {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            sequence: reader.read_u32()?,
            entity_id: reader.read_u32()?,
            x: reader.read_f32()?,
            y: reader.read_f32()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

/// An actor's attack landed on the target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Damage {
    /// The entity hurt.
    pub target: u32,
    /// Health it loses.
    pub amount: u8,
    /// Where the attacker stood.
    pub source_x: f32,
    /// Where the attacker stood.
    pub source_y: f32,
}

impl Message for Damage {
    const TOPIC: &'static str = "game-behaviours/damage";
}

impl EncodeMessage for Damage {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.target)
            .u8(self.amount)
            .f32(self.source_x)
            .f32(self.source_y)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Damage {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            target: reader.read_u32()?,
            amount: reader.read_u8()?,
            source_x: reader.read_f32()?,
            source_y: reader.read_f32()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

/// What an actor does now: `idle`, `walk`, `attack`, `hurt`, `death`, or
/// `gone` once a defeated actor's death has played out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State<'a> {
    /// The actor.
    pub entity_id: u32,
    /// The state's name.
    pub state: &'a str,
}

impl Message for State<'_> {
    const TOPIC: &'static str = "game-behaviours/state";
}

impl EncodeMessage for State<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.entity_id)
            .bytes(self.state.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for State<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            entity_id: reader.read_u32()?,
            state: reader.read_str_rest()?,
        })
    }
}

/// An actor lost its last health.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Defeated<'a> {
    /// The actor.
    pub entity_id: u32,
    /// Where it stood.
    pub x: f32,
    /// Where it stood.
    pub y: f32,
    /// Its rewards as a JSON object of counts, such as `{"coins":2}`.
    pub rewards: &'a str,
}

impl Message for Defeated<'_> {
    const TOPIC: &'static str = "game-behaviours/defeated";
}

impl EncodeMessage for Defeated<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.entity_id)
            .f32(self.x)
            .f32(self.y)
            .bytes(self.rewards.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Defeated<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            entity_id: reader.read_u32()?,
            x: reader.read_f32()?,
            y: reader.read_f32()?,
            rewards: reader.read_str_rest()?,
        })
    }
}

wire_message!(
    /// The static obstacles actors walk around, replacing earlier ones.
    Obstacles<'a>, "game-behaviours/obstacles",
    {
        /// A JSON list of boxes, each `[centre_x, centre_y, half_w, half_h]`.
        rects: rest,
    }
);

wire_message!(
    /// An actor fired a projectile. The module moves it and resolves what it
    /// hits; its owner may show it, for example as an entity of `kind`.
    Projectile<'a>, "game-behaviours/projectile",
    {
        /// The projectile, unique while it flies.
        id: u32,
        /// The actor that fired it.
        owner: u32,
        /// Where it starts.
        x: f32,
        /// Where it starts.
        y: f32,
        /// Its velocity, in world pixels per second.
        vx: f32,
        /// Its velocity, in world pixels per second.
        vy: f32,
        /// What the actor's configuration calls it.
        kind: rest,
    }
);

wire_message!(
    /// A projectile stopped: it hit a target or an obstacle, or ran out of range.
    ProjectileEnd, "game-behaviours/projectile-end",
    {
        /// The projectile.
        id: u32,
        /// Where it stopped.
        x: f32,
        /// Where it stopped.
        y: f32,
    }
);

wire_message!(
    /// The sender implements behaviours for components of this name: the module
    /// calls it directly for every entity that carries one. Normally sent by
    /// a script through `bones.behaviour`.
    ScriptBehaviour<'a>, "game-behaviours/script-behaviour",
    {
        /// The frame phase it ticks in, as `core/phase` numbers them.
        phase: u8,
        /// Tick order within the phase: higher runs first.
        priority: i32,
        /// Whether its entities walk: stopped when nothing proposes.
        moves: bool,
        /// The component name.
        name: rest,
    }
);

wire_message!(
    /// Attaches tweens to an entity, replacing those this topic set before.
    Tween<'a>, "game-behaviours/tween",
    {
        /// The entity they change; `0` for the camera's zoom or a value.
        entity_id: u32,
        /// One tween, or an array of them, as the `tween` component takes.
        spec: rest,
    }
);

wire_message!(
    /// Attaches timers to an entity, replacing those this topic set before.
    Timer<'a>, "game-behaviours/timer",
    {
        /// The entity the events are about; `0` for none.
        entity_id: u32,
        /// One timer, or an array of them, as the `timer` component takes.
        spec: rest,
    }
);

wire_message!(
    /// The world's gravity for characters, down the screen; `0` is a world
    /// seen from above.
    Gravity, "game-behaviours/gravity",
    { /// World units per second squared.
    y: f32, }
);

#[cfg(test)]
mod tests;
