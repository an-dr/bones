use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use serde::Deserialize;

use crate::modules::game_engine::behaviours::behaviour::BehaviourCtx;

/// What a tween changes.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Property {
    /// The sprite's opacity, `0` to `255`.
    Alpha,
    /// The sprite's RGBA tint.
    Tint,
    /// The sprite's size, as a factor or `[x, y]` factors.
    Scale,
    /// Where the sprite is drawn, relative to its entity.
    Offset,
    /// The entity's world position.
    Position,
    /// The following camera's zoom.
    Zoom,
    /// A number of the owner's, announced as `tween.value`.
    Value,
}

impl Property {
    /// How many numbers it takes.
    pub fn width(self) -> usize {
        match self {
            Self::Alpha | Self::Zoom | Self::Value => 1,
            Self::Scale | Self::Offset | Self::Position => 2,
            Self::Tint => 4,
        }
    }

    /// The value it starts from when none is given.
    pub fn rest(self, position: Option<(f32, f32)>) -> Vec<f32> {
        match self {
            Self::Alpha => vec![255.0],
            Self::Tint => vec![255.0; 4],
            Self::Scale => vec![1.0, 1.0],
            Self::Offset => vec![0.0, 0.0],
            Self::Position => {
                let (x, y) = position.unwrap_or_default();
                vec![x, y]
            }
            Self::Zoom => vec![1.0],
            Self::Value => vec![0.0],
        }
    }

    pub fn write(self, entity: u32, value: &[f32], name: Option<&str>, ctx: &mut BehaviourCtx<'_>) {
        let byte = |n: f32| n.round().clamp(0.0, 255.0) as u8;
        let tint = |ctx: &mut BehaviourCtx<'_>, tint| {
            ctx.send(&EntityOpMessage(EntityOp::SetSpriteTint {
                entity_id: entity,
                tint,
            }));
        };
        match self {
            Self::Alpha => tint(ctx, (255, 255, 255, byte(value[0]))),
            Self::Tint => tint(
                ctx,
                (
                    byte(value[0]),
                    byte(value[1]),
                    byte(value[2]),
                    byte(value[3]),
                ),
            ),
            Self::Scale => ctx.set_component("scale", &serde_json::json!([value[0], value[1]])),
            Self::Offset => ctx.set_component("offset", &serde_json::json!([value[0], value[1]])),
            Self::Position => ctx.send(&EntityOpMessage(EntityOp::SetPosition {
                entity_id: entity,
                x: value[0],
                y: value[1],
            })),
            Self::Zoom => ctx.send(&EntityOpMessage(EntityOp::SetCameraZoom { zoom: value[0] })),
            Self::Value => ctx.emit(
                "tween.value",
                entity,
                serde_json::json!({"name": name, "value": value[0]}),
            ),
        }
    }
}
