use serde::Deserialize;

/// The `offset` component: `[x, y]` world units a sprite is drawn away from
/// its entity, leaving the body where it is.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Offset(pub [f32; 2]);

impl Offset {
    pub fn world(self) -> (f32, f32) {
        let usable = |n: f32| if n.is_finite() { n } else { 0.0 };
        (usable(self.0[0]), usable(self.0[1]))
    }
}
