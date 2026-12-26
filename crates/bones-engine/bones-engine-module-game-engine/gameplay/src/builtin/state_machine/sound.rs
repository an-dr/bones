use serde::Deserialize;

/// A sound by its loaded id, or by the name its owner knows it by.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(crate) enum Sound {
    Id(u32),
    Name(String),
}
