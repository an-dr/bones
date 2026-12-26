//! How a screen arrives and leaves.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::modules::game_engine::ui::paint::{DrawCommand, Frame};

/// A screen's far end: where it starts from when shown, or goes to when
/// hidden. A transition with only a duration is a fade.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// Seconds it takes.
    pub duration: f32,
    /// Offset at the far end, in canvas pixels.
    #[serde(default)]
    pub offset: [f32; 2],
    /// Opacity at the far end, `0` to `1`.
    #[serde(default)]
    pub alpha: f32,
}

impl Transition {
    /// Draws `frame` as it looks when `shown` of the way to its place.
    pub(crate) fn apply(&self, frame: &mut Frame, shown: f32) {
        let shown = shown.clamp(0.0, 1.0);
        let eased = shown * shown * (3.0 - 2.0 * shown);
        let dx = (self.offset[0] * (1.0 - eased)).round() as i32;
        let dy = (self.offset[1] * (1.0 - eased)).round() as i32;
        let far = self.alpha.clamp(0.0, 1.0);
        let opacity = far + (1.0 - far) * eased;
        let fade = |alpha: &mut u8| *alpha = (f32::from(*alpha) * opacity).round() as u8;
        for command in &mut frame.commands {
            match command {
                DrawCommand::Rect { rect, color } => {
                    rect.x += dx;
                    rect.y += dy;
                    fade(&mut color[3]);
                }
                DrawCommand::Sprite { dst, tint, .. } => {
                    dst.x += dx;
                    dst.y += dy;
                    fade(&mut tint[3]);
                }
            }
        }
    }
}
