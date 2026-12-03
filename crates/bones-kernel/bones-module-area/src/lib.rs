//! Areas written as data. An area is a folder: `area.json` names a Tiled
//! map, sprites, entity templates (prefabs) with gameplay behaviours, and
//! the entities placed at load; an optional `init.lua` scripts what the
//! data cannot express, through the versioned area API (`area/*`).
//!
//! - [`Areas`] is the native module. Register it with `.module(...)` after
//!   game-core and gameplay.
//! - [`Loader`] is the same logic with no engine attached; tests use it.
//! - [`AreaFile`] is the area format; [`sheet`] reads sprite sheets and asset
//!   pack manifests, for areas and for a game's own native code.
//!
//! The README describes the area format and the area API.

mod format;
mod loader;
mod module;
pub mod sheet;

pub use format::{AreaFile, Body, CameraDef, MapDef, Placement, Prefab, SpriteDef, TilesetDef};
pub use loader::{AreaInfo, Loader, Out, Paths};
pub use module::{Areas, Scripts};
