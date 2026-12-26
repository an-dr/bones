use serde::Deserialize;

/// How many more times a tween runs: a count, or `"forever"`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(untagged)]
pub(crate) enum Repeat {
    Times(u32),
    Always(Forever),
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Forever {
    Forever,
}

impl Default for Repeat {
    fn default() -> Self {
        Self::Times(0)
    }
}

impl Repeat {
    /// Whether there is a pass number `pass`, counting from `0`.
    pub fn allows(self, pass: u32) -> bool {
        match self {
            Self::Times(extra) => pass <= extra,
            Self::Always(_) => true,
        }
    }
}
