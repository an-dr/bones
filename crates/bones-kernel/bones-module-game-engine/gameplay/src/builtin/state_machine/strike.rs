use serde::Deserialize;

/// Damage a state deals once per visit, to a target that comes within range.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Strike {
    pub range: f32,
    #[serde(default = "one")]
    pub damage: u8,
}

fn one() -> u8 {
    1
}
