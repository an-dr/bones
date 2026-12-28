use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use serde::Deserialize;
use serde_json::Value;

use super::sound::Sound;
use crate::modules::game_engine::behaviours::behaviour::BehaviourCtx;

/// Something a state does once, on entering or leaving it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Action {
    /// Shows the sprite the owner gives a state of this name.
    Animate(String),
    /// Plays a loaded sound; a name is announced as `sound.play`.
    Sound(Sound),
    /// Plays a registered effect.
    Effect {
        name: String,
        id: u32,
        #[serde(default)]
        params: Option<Value>,
    },
    /// Announces a named event about this entity.
    Emit(String),
    /// Lets a disabled behaviour of this entity tick again.
    Enable(String),
    /// Stops a behaviour of this entity from ticking.
    Disable(String),
    /// Tints the entity's sprite; white restores it.
    Tint([u8; 4]),
    /// Sets one of this entity's components.
    Set { name: String, value: Value },
}

impl Action {
    pub fn run(&self, entity: u32, ctx: &mut BehaviourCtx<'_>) {
        let empty = || Value::Object(Default::default());
        match self {
            Self::Animate(state) => ctx.animate(state),
            Self::Sound(Sound::Id(id)) => ctx.play_sound(*id, 1.0),
            Self::Sound(Sound::Name(name)) => {
                ctx.emit("sound.play", entity, serde_json::json!({ "sound": name }))
            }
            Self::Effect { name, id, params } => {
                let params = params.clone().unwrap_or_else(empty);
                ctx.play_effect(name, *id, &params);
            }
            Self::Emit(name) => ctx.emit(name.clone(), entity, empty()),
            Self::Enable(name) => ctx.enable(name),
            Self::Disable(name) => ctx.disable(name),
            Self::Tint([r, g, b, a]) => {
                ctx.send(&EntityOpMessage(EntityOp::SetSpriteTint {
                    entity_id: entity,
                    tint: (*r, *g, *b, *a),
                }));
            }
            Self::Set { name, value } => ctx.set_component(name, value),
        }
    }
}
