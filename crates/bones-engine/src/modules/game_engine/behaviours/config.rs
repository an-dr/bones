//! The actor format: what an owner sends as `game-behaviours/actor`'s JSON.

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
    /// Shoots projectiles at the target when it is in range.
    #[serde(default)]
    pub ranged: Option<Ranged>,
    /// Walks a loop of points while no target is near.
    #[serde(default)]
    pub patrol: Option<Patrol>,
    /// Runs from the target when it is close, optionally only when hurt.
    #[serde(default)]
    pub flee: Option<Flee>,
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

/// A projectile attack.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ranged {
    /// It shoots when the target is this close.
    pub range: f32,
    /// Projectile speed, in world units per second.
    pub speed: f32,
    /// Seconds between shots.
    #[serde(default)]
    pub cooldown: f32,
    /// Health the target loses on a hit.
    #[serde(default = "one")]
    pub damage: u8,
    /// Seconds a projectile flies before it ends.
    #[serde(default = "two")]
    pub life: f32,
    /// Distance from the target's centre that counts as a hit.
    #[serde(default = "default_radius")]
    pub radius: f32,
    /// What the owner shows for the projectile, passed on in `game-behaviours/projectile`.
    #[serde(default)]
    pub kind: String,
}

/// A loop of points walked while no target is near.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patrol {
    /// The points, in world units, visited in order and then from the first again.
    pub points: Vec<[f32; 2]>,
    /// Walking speed, in world units per second.
    pub speed: f32,
    /// Seconds it waits at each point.
    #[serde(default)]
    pub wait: f32,
}

/// Running away from the target.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flee {
    /// Running speed, in world units per second.
    pub speed: f32,
    /// It runs while the target is closer than this.
    pub distance: f32,
    /// It runs only at this much health or less; absent means always.
    #[serde(default)]
    pub health: Option<u8>,
}

fn two() -> f32 {
    2.0
}

fn default_radius() -> f32 {
    16.0
}

fn half_way() -> f32 {
    0.5
}

impl ActorConfig {
    /// Parses `game-behaviours/actor`'s JSON and checks every number is usable.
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
        if let Some(ranged) = &self.ranged {
            numbers.extend([
                ("ranged.range", ranged.range),
                ("ranged.speed", ranged.speed),
                ("ranged.cooldown", ranged.cooldown),
                ("ranged.life", ranged.life),
                ("ranged.radius", ranged.radius),
            ]);
        }
        if let Some(patrol) = &self.patrol {
            numbers.extend([("patrol.speed", patrol.speed), ("patrol.wait", patrol.wait)]);
            for point in &patrol.points {
                numbers.extend([("patrol.points", point[0]), ("patrol.points", point[1])]);
            }
            if patrol.points.is_empty() {
                return Err("patrol.points needs at least one point".into());
            }
        }
        if let Some(flee) = self.flee {
            numbers.extend([("flee.speed", flee.speed), ("flee.distance", flee.distance)]);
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
