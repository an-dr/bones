use serde::Deserialize;

/// The `scale` component: how much larger than its presentation a sprite is
/// drawn, around the entity. One factor, or `[x, y]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Scale {
    Both(f32),
    Axes([f32; 2]),
}

impl Scale {
    /// The horizontal and vertical factors; never negative or unusable.
    pub fn factors(self) -> (f32, f32) {
        let usable = |n: f32| if n.is_finite() { n.max(0.0) } else { 1.0 };
        match self {
            Self::Both(n) => (usable(n), usable(n)),
            Self::Axes([x, y]) => (usable(x), usable(y)),
        }
    }
}
