use serde::Deserialize;

/// How a tween's progress bends between its ends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Ease {
    #[default]
    Linear,
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    /// Pulls back before leaving.
    BackIn,
    /// Overshoots before arriving.
    BackOut,
    BackInOut,
    ElasticIn,
    /// Springs around the end before settling.
    ElasticOut,
    ElasticInOut,
}

impl Ease {
    /// The eased value of progress `t` in `0..=1`.
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t == 0.0 || t == 1.0 {
            return t;
        }
        match self {
            Self::Linear => t,
            Self::QuadIn => t * t,
            Self::CubicIn => t * t * t,
            Self::BackIn => t * t * (2.701_58 * t - 1.701_58),
            Self::ElasticIn => {
                let angle = (t * 10.0 - 10.75) * std::f32::consts::TAU / 3.0;
                -(2f32.powf(10.0 * t - 10.0)) * angle.sin()
            }
            Self::QuadOut => out(Self::QuadIn, t),
            Self::CubicOut => out(Self::CubicIn, t),
            Self::BackOut => out(Self::BackIn, t),
            Self::ElasticOut => out(Self::ElasticIn, t),
            Self::QuadInOut => in_out(Self::QuadIn, t),
            Self::CubicInOut => in_out(Self::CubicIn, t),
            Self::BackInOut => in_out(Self::BackIn, t),
            Self::ElasticInOut => in_out(Self::ElasticIn, t),
        }
    }
}

/// The mirror image of an "in" curve.
fn out(curve: Ease, t: f32) -> f32 {
    1.0 - curve.apply(1.0 - t)
}

/// An "in" curve for the first half and its mirror for the second.
fn in_out(curve: Ease, t: f32) -> f32 {
    if t < 0.5 {
        curve.apply(t * 2.0) / 2.0
    } else {
        1.0 - curve.apply((1.0 - t) * 2.0) / 2.0
    }
}
