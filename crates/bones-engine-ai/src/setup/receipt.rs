use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Written into every copy: proof of who placed it, and what it held then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub format: u32,
    pub plugin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub skill: String,
    pub source: String,
    pub hash: String,
}

impl Receipt {
    pub const FILE: &'static str = ".bones-ai.json";
    pub const FORMAT: u32 = 1;

    /// `None` when there is none this version understands; the folder then
    /// counts as someone else's.
    pub fn read(skill: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(skill.join(Self::FILE)).ok()?;
        let receipt: Self = serde_json::from_str(&text).ok()?;
        (receipt.format == Self::FORMAT).then_some(receipt)
    }

    pub fn write(&self, skill: &Path) -> Result<()> {
        let path = skill.join(Self::FILE);
        let text = serde_json::to_string_pretty(self).expect("a receipt is plain data");
        std::fs::write(&path, text + "\n").map_err(Error::io(&path, "writing"))
    }
}
