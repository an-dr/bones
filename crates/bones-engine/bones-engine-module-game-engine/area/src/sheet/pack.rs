use std::collections::BTreeMap;

use serde::Deserialize;

use super::{SheetError, SpriteSheet};

/// Our manifest around a third-party asset pack. The pack's own files stay
/// byte-identical under `upstream/`; this document records where they came
/// from, their license, and the assets a game uses, by stable id. Paths
/// are relative to the manifest.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssetPack {
    pub name: String,
    pub author: String,
    pub source: String,
    /// Path to the license text, or the license URL when the pack ships none.
    pub license: String,
    /// Static images, by asset id.
    #[serde(default)]
    pub images: BTreeMap<String, String>,
    /// Animated sheets, by asset id, in the [`SpriteSheet`] format.
    #[serde(default)]
    pub sheets: BTreeMap<String, SpriteSheet>,
}

impl AssetPack {
    pub fn parse(json: &str) -> Result<Self, SheetError> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn image(&self, id: &str) -> Result<&str, SheetError> {
        self.images
            .get(id)
            .map(String::as_str)
            .ok_or_else(|| SheetError::UnknownAsset(id.to_string()))
    }

    pub fn sheet(&self, id: &str) -> Result<&SpriteSheet, SheetError> {
        self.sheets
            .get(id)
            .ok_or_else(|| SheetError::UnknownAsset(id.to_string()))
    }

    /// Every file the manifest references.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.images
            .values()
            .map(String::as_str)
            .chain(self.sheets.values().map(|sheet| sheet.image.as_str()))
    }
}
