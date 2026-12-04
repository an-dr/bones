//! Node types a game adds to documents without editing the engine.

mod canvas;
mod registry;

pub use canvas::Canvas;
pub use registry::Widgets;

/// A node type of the game's own, such as a minimap or a radial gauge. A
/// document names it as a node `type` and passes it `params`, whose strings
/// take bindings like any text. With an `action` the node is focusable and
/// sends it like a button.
pub trait Widget: Send + Sync {
    /// The size it takes where the layout gives it none.
    fn measure(&self, _params: &serde_json::Value) -> (f32, f32) {
        (0.0, 0.0)
    }

    /// Draws into its content box. Whatever falls outside is cut off.
    fn draw(&self, params: &serde_json::Value, canvas: &mut Canvas<'_, '_>);
}
