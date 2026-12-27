use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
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
    pub fn read(host: &dyn Host, skill: &Path) -> Option<Self> {
        let path_s = portable_path::join(&path_str(skill), Self::FILE, host.path_style());
        let text = host::read_to_string(host, &path_s).ok()?;
        let receipt: Self = serde_json::from_str(&text).ok()?;
        (receipt.format == Self::FORMAT).then_some(receipt)
    }

    pub fn write(&self, host: &dyn Host, skill: &Path) -> Result<()> {
        let path_s = portable_path::join(&path_str(skill), Self::FILE, host.path_style());
        let path = PathBuf::from(&path_s);
        let text = serde_json::to_string_pretty(self).expect("a receipt is plain data");
        host.write_bytes(&path_s, (text + "\n").as_bytes())
            .map_err(Error::host(&path, "writing"))
    }
}
