use serde::Deserialize;
use serde_json::Value;

use crate::modules::game_engine::behaviours::actors::Shot;
use crate::modules::game_engine::behaviours::behaviour::{BehaviourCtx, VelocityProposal};

#[derive(Deserialize)]
struct Velocity {
    vx: f32,
    vy: f32,
    #[serde(default)]
    priority: i32,
}

#[derive(Deserialize)]
struct Emit {
    name: String,
    #[serde(default)]
    entity: u32,
    #[serde(default)]
    data: Option<Value>,
}

#[derive(Deserialize)]
struct Set {
    #[serde(default)]
    entity: Option<u32>,
    name: String,
    value: Value,
}

#[derive(Deserialize)]
struct Effect {
    name: String,
    id: u32,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Deserialize)]
struct Sound {
    id: u32,
    volume: f32,
}

#[derive(Deserialize)]
struct Damage {
    target: u32,
    amount: u8,
}

#[derive(Deserialize)]
struct Fire {
    vx: f32,
    vy: f32,
    kind: String,
    life: f32,
    radius: f32,
    damage: u8,
}

/// What the owner asks for in answer to one call.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Reply {
    /// The owner no longer implements the behaviour.
    pub gone: bool,
    /// Why `configure` refused the parameters.
    pub error: Option<String>,
    velocity: Option<Velocity>,
    events: Vec<Emit>,
    components: Vec<Set>,
    effects: Vec<Effect>,
    sounds: Vec<Sound>,
    damage: Vec<Damage>,
    shots: Vec<Fire>,
    attack: Option<f32>,
    animate: Option<String>,
    disable: Vec<String>,
    enable: Vec<String>,
}

fn object() -> Value {
    Value::Object(Default::default())
}

impl Reply {
    /// An owner with nothing to say replies with nothing, or an empty list.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() || bytes == b"[]" {
            return Ok(Self::default());
        }
        serde_json::from_slice(bytes).map_err(|error| error.to_string())
    }

    /// What an owner that no longer exists is taken to say.
    pub fn from_nobody() -> Self {
        Self {
            gone: true,
            ..Self::default()
        }
    }

    pub fn apply(self, ctx: &mut BehaviourCtx<'_>) {
        for name in &self.disable {
            ctx.disable(name);
        }
        for name in &self.enable {
            ctx.enable(name);
        }
        for set in self.components {
            ctx.set_component_of(set.entity.unwrap_or(ctx.entity), &set.name, &set.value);
        }
        for event in self.events {
            let data = event.data.unwrap_or_else(object);
            ctx.emit(event.name, event.entity, data);
        }
        for effect in self.effects {
            let params = effect.params.unwrap_or_else(object);
            ctx.play_effect(&effect.name, effect.id, &params);
        }
        for sound in self.sounds {
            ctx.play_sound(sound.id, sound.volume);
        }
        for damage in self.damage {
            ctx.damage(damage.target, damage.amount);
        }
        for shot in self.shots {
            ctx.shoot(Shot {
                velocity: (shot.vx, shot.vy),
                kind: shot.kind,
                life: shot.life,
                radius: shot.radius,
                damage: shot.damage,
            });
        }
        if let Some(velocity) = self.velocity {
            ctx.propose_velocity(VelocityProposal {
                priority: velocity.priority,
                vx: velocity.vx,
                vy: velocity.vy,
            });
        }
        if let Some(state) = self.animate {
            ctx.animate(&state);
        }
        if let Some(seconds) = self.attack {
            ctx.begin_attack(seconds);
        }
    }
}
