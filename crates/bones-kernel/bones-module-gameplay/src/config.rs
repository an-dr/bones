//! The actor format: what an owner sends as `gameplay/actor`'s JSON.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The behaviours of one actor. Every field is optional; an empty object is
/// an actor with one health and no rewards that never moves or attacks.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActorConfig {
    /// Hits it takes before it is defeated.
    #[serde(default = "one")]
    pub health: u8,
    /// Counts granted when it is defeated, such as `{"coins": 2}`.
    #[serde(default)]
    pub rewards: BTreeMap<String, u32>,
    /// Half extents of the box a swing must touch, in world units.
    #[serde(default = "default_half")]
    pub half: [f32; 2],
    /// Seconds it stays in `hurt` after a hit it survives; `0` skips the state.
    #[serde(default)]
    pub hurt: f32,
    /// Seconds `death` lasts before the actor is `gone`.
    #[serde(default)]
    pub death: f32,
    /// Walks toward the target while it is near.
    #[serde(default)]
    pub chase: Option<Chase>,
    /// Attacks the target when it is in range.
    #[serde(default)]
    pub melee: Option<Melee>,
}

fn one() -> u8 {
    1
}

fn default_half() -> [f32; 2] {
    [16.0, 16.0]
}

/// Pursuit of the target.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chase {
    /// Walking speed, in world units per second.
    pub speed: f32,
    /// The target is pursued only within this distance.
    pub awareness: f32,
    /// It stops this close to the target; `0` walks all the way.
    #[serde(default)]
    pub stop: f32,
}

/// A wind-up attack that lands partway through its animation.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Melee {
    /// It starts an attack when the target is this close.
    pub range: f32,
    /// The attack lands if the target is still this close at the impact.
    pub hit_range: f32,
    /// Seconds the attack lasts.
    pub duration: f32,
    /// When the attack lands, as a fraction of `duration`.
    #[serde(default = "half_way")]
    pub impact: f32,
    /// Seconds between attacks.
    #[serde(default)]
    pub cooldown: f32,
    /// Health the target loses.
    #[serde(default = "one")]
    pub damage: u8,
}

fn half_way() -> f32 {
    0.5
}

impl ActorConfig {
    /// Parses `gameplay/actor`'s JSON and checks every number is usable.
    pub fn parse(json: &str) -> Result<Self, String> {
        let config: Self = serde_json::from_str(json).map_err(|err| err.to_string())?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), String> {
        let mut numbers = vec![
            ("half", self.half[0]),
            ("half", self.half[1]),
            ("hurt", self.hurt),
            ("death", self.death),
        ];
        if let Some(chase) = self.chase {
            numbers.extend([
                ("chase.speed", chase.speed),
                ("chase.awareness", chase.awareness),
                ("chase.stop", chase.stop),
            ]);
        }
        if let Some(melee) = self.melee {
            numbers.extend([
                ("melee.range", melee.range),
                ("melee.hit_range", melee.hit_range),
                ("melee.duration", melee.duration),
                ("melee.cooldown", melee.cooldown),
            ]);
            if !(0.0..=1.0).contains(&melee.impact) {
                return Err("melee.impact must be between 0 and 1".into());
            }
        }
        match numbers
            .into_iter()
            .find(|(_, value)| !value.is_finite() || *value < 0.0)
        {
            Some((name, _)) => Err(format!("{name} must be a finite number of at least 0")),
            None if self.health == 0 => Err("health must be at least 1".into()),
            None => Ok(()),
        }
    }
}
