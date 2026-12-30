//! The area format: an area is a folder holding `area.json`, the files it
//! names, and optionally `init.lua`, the area's script.

use std::collections::BTreeMap;

use bones_engine_messages::game_core::{BodyKind, Shape};
use schemars::JsonSchema;
use serde::Deserialize;

/// `area.json`.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Area")]
pub struct AreaFile {
    /// The area API version it is written for, `1`; another is refused.
    pub api: u32,
    /// The name players see.
    pub title: String,
    /// One line about the area.
    #[serde(default)]
    pub description: String,
    /// Where the area sorts in a list; lower first, then by folder name.
    /// `title`, `description`, and `order` are what the area list shows.
    #[serde(default)]
    pub order: i32,
    /// A Tiled map and an image per tileset, if the area has one.
    #[serde(default)]
    pub map: Option<MapDef>,
    /// Where the player starts, in world units.
    pub spawn: [f32; 2],
    /// A prefab spawned at `spawn` and followed, for a game with no player
    /// entity of its own.
    #[serde(default)]
    pub player: Option<String>,
    /// What characters fall under, in world units per second squared, down
    /// the screen; `0` is a world seen from above.
    #[serde(default)]
    pub gravity: f32,
    /// How far sounds carry from the camera's centre; `0` plays them in
    /// full anywhere.
    #[serde(default)]
    pub hearing: f32,
    /// More viewports: a split-screen half following a named entity, or a
    /// minimap.
    #[serde(default)]
    pub views: Vec<ViewDef>,
    /// How the camera follows the player and what it shows.
    #[serde(default)]
    pub camera: CameraDef,
    /// Images and animations, by name: a still image or strip, a sheet
    /// animation, or a pack entry.
    #[serde(default)]
    pub sprites: BTreeMap<String, SpriteDef>,
    /// Entity templates, by name. A prefab may `extends` another, whose
    /// fields and components it merges over.
    #[serde(default)]
    pub prefabs: BTreeMap<String, Prefab>,
    /// What the area places when it loads.
    #[serde(default)]
    pub entities: Vec<Placement>,
    /// Sound files, by name.
    #[serde(default)]
    pub sounds: BTreeMap<String, String>,
    /// The sound that loops while the area is loaded.
    #[serde(default)]
    pub music: Option<Music>,
    /// Regions the followed entity can enter and leave: doors, camera
    /// confines, one-off events.
    #[serde(default)]
    pub triggers: Vec<Trigger>,
}

/// Looping background music.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Music {
    /// A name from `sounds`.
    pub sound: String,
    /// From `0` to `1`.
    #[serde(default = "full")]
    pub volume: f32,
}

fn full() -> f32 {
    1.0
}

/// A named region of the area.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    /// Reported in `game-area/entered` and `game-area/exited`.
    pub name: String,
    /// The region's centre, in world units.
    pub at: [f32; 2],
    /// The region's half extents.
    pub half: [f32; 2],
    /// Fires once, then never again; the saved flags remember it.
    #[serde(default)]
    pub once: bool,
    /// An area to load on entering: a door.
    #[serde(default)]
    pub load: Option<String>,
    /// Keeps the camera inside the region while the followed entity is.
    #[serde(default)]
    pub confine: bool,
}

/// A Tiled map and the images of its tilesets.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Map")]
pub struct MapDef {
    /// The `.tmx` file.
    pub tmx: String,
    /// Each tileset the map draws from, by its `.tmx` name.
    #[serde(default)]
    pub tilesets: BTreeMap<String, TilesetDef>,
}

/// A tileset's image.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Tileset")]
pub struct TilesetDef {
    /// The tileset image.
    pub image: String,
    /// `[tile, pad]`: pad every `tile`-sized cell with `pad` pixels of its own
    /// edge, for a `.tmx` tileset with margin `pad` and spacing `2 * pad`.
    #[serde(default)]
    pub extrude: Option<[u32; 2]>,
}

/// A further viewport: a split screen half, or a minimap.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "View")]
pub struct ViewDef {
    /// The placed entity it follows; the camera's own target when absent.
    #[serde(default)]
    pub follow: Option<String>,
    /// `[x, y, width, height]` on screen.
    pub rect: [u32; 4],
    /// World magnification.
    #[serde(default = "unit")]
    pub zoom: f32,
}

fn unit() -> f32 {
    1.0
}

/// How the camera follows the player.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
#[schemars(rename = "Camera")]
pub struct CameraDef {
    /// The world size it shows at zoom `1`.
    pub viewport: [f32; 2],
    /// World magnification.
    pub zoom: f32,
    /// How quickly it catches up; `0` follows without easing.
    pub smoothing: f32,
    /// What it may show, `[left, top, right, bottom]`; the map when absent.
    pub bounds: Option<[f32; 4]>,
    /// World units shown ahead of the followed entity as it moves.
    pub look_ahead: f32,
    /// The part of the screen it draws, `[x, y, width, height]`.
    pub rect: Option<[u32; 4]>,
}

impl Default for CameraDef {
    fn default() -> Self {
        Self {
            viewport: [800.0, 600.0],
            zoom: 1.0,
            smoothing: 0.0,
            bounds: None,
            look_ahead: 0.0,
            rect: None,
        }
    }
}

/// An image or an animation. One of three sources:
///
/// - `image` alone: a still image, or a strip of `frames` equal frames left
///   to right;
/// - `sheet` and `animation`: one animation of a sprite-sheet document;
/// - `pack`, `asset`, and `animation`: one animation of a sheet in an asset
///   pack's manifest.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Sprite")]
pub struct SpriteDef {
    /// A still image, or a strip of `frames` equal frames left to right.
    #[serde(default)]
    pub image: Option<String>,
    /// Frames in an `image` strip.
    #[serde(default = "one")]
    pub frames: u32,
    /// Frames per second of an `image` strip.
    #[serde(default)]
    pub fps: f32,
    /// Whether an `image` strip loops.
    #[serde(rename = "loop", default = "yes")]
    pub looping: bool,
    /// A sprite-sheet document; with `animation`, one of its animations.
    #[serde(default)]
    pub sheet: Option<String>,
    /// An asset pack's manifest; with `asset` and `animation`, one
    /// animation of one of its sheets.
    #[serde(default)]
    pub pack: Option<String>,
    /// The sheet in `pack`.
    #[serde(default)]
    pub asset: Option<String>,
    /// The animation of `sheet`, or of `asset` in `pack`.
    #[serde(default)]
    pub animation: Option<String>,
    /// Moves a sheet's `origin_feet` to this frame point, so feet land where
    /// the entity's collider ends.
    #[serde(default)]
    pub feet: Option<[i32; 2]>,
}

fn one() -> u32 {
    1
}

fn yes() -> bool {
    true
}

/// How an entity's body behaves in game-core.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Body {
    /// Never moves; blocks others.
    #[default]
    Fixed,
    /// Pushed by others.
    Dynamic,
    /// Moves only as commanded; pushes others.
    Kinematic,
    /// Pushed by others, but stops as soon as nothing pushes it.
    Frictionless,
}

impl Body {
    /// The same kind as game-core's message spells it.
    pub fn kind(self) -> BodyKind {
        match self {
            Self::Fixed => BodyKind::Fixed,
            Self::Dynamic => BodyKind::Dynamic,
            Self::Kinematic => BodyKind::Kinematic,
            Self::Frictionless => BodyKind::Frictionless,
        }
    }
}

/// The outline of a prefab's collider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(rename = "Shape")]
#[non_exhaustive]
pub enum Outline {
    /// The box itself.
    #[default]
    Rect,
    /// The isosceles triangle inscribed in the box, apex up: a hill.
    Triangle,
}

impl Outline {
    pub fn shape(self) -> Shape {
        match self {
            Self::Rect => Shape::Rect,
            Self::Triangle => Shape::Triangle,
        }
    }
}

/// An entity template.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Prefab {
    /// A prefab whose fields and components this one merges over, object by
    /// object.
    // Resolved before the file is read into these types, so always `None`
    // here; declared so the schema allows it.
    #[serde(default)]
    pub extends: Option<String>,
    /// Components a save slot keeps for each placed entity of this prefab.
    #[serde(default)]
    pub save: Vec<String>,
    /// The collider's outline; `rect` when absent.
    #[serde(default)]
    pub shape: Outline,
    /// Attached child prefabs, spawned recursively.
    #[serde(default)]
    pub children: Vec<ChildPrefab>,
    /// Named values attached when the prefab spawns; a behaviour's name
    /// attaches the behaviour.
    #[serde(default)]
    pub components: BTreeMap<String, serde_json::Value>,
    /// The sprite it shows; none is an invisible entity.
    #[serde(default)]
    pub sprite: Option<String>,
    /// Drawn size; the sprite's frame size when left out.
    #[serde(default)]
    pub draw: Option<[u32; 2]>,
    /// Collider half extents; `[0, 0]` has no collider.
    #[serde(default)]
    pub collider: [f32; 2],
    /// How its body moves and blocks; `fixed` when absent.
    #[serde(default)]
    pub body: Body,
    /// The sprite to show for each `game-behaviours/state`, such as `{"walk": "slime_walk"}`.
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    /// Behaviours in the older `game-behaviours` actor format.
    #[serde(default)]
    pub actor: Option<serde_json::Value>,
    /// Whether the player can interact with it.
    #[serde(default)]
    pub interact: bool,
    /// The sound to play at each `game-behaviours/state`, such as `{"hurt": "squish"}`.
    #[serde(default)]
    pub sounds: BTreeMap<String, String>,
    /// Picked up when the followed entity touches it.
    #[serde(default)]
    pub pickup: Option<Pickup>,
    /// A prefab spawned where it is defeated.
    #[serde(default)]
    pub drops: Option<String>,
    /// Spawns another prefab over time.
    #[serde(default)]
    pub spawner: Option<Spawner>,
}

/// A prefab spawned at an offset from its parent.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Child")]
pub struct ChildPrefab {
    /// Name of the child prefab.
    pub prefab: String,
    /// World-space offset from its parent.
    pub offset: [f32; 2],
}

/// What touching a pickup grants.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pickup {
    /// Sent as `game-area/reward`'s kind, such as `coins`.
    pub kind: String,
    /// Sent as `game-area/reward`'s amount.
    #[serde(default = "one")]
    pub amount: u32,
    /// Distance from the pickup's centre that counts as touching it.
    #[serde(default = "default_reach")]
    pub reach: f32,
    /// A placed pickup taken once stays taken: the saved flags remember it.
    #[serde(default)]
    pub once: bool,
}

fn default_reach() -> f32 {
    24.0
}

/// A spawner: it keeps up to `max` of a prefab alive near itself.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spawner {
    /// What it spawns.
    pub prefab: String,
    /// Seconds between spawns.
    pub every: f32,
    /// Most spawned entities alive at once.
    #[serde(default = "one")]
    pub max: u32,
    /// Spawns stop after this many in total; absent means never.
    #[serde(default)]
    pub total: Option<u32>,
}

/// One placed entity.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    /// Named values merged over prefab components.
    #[serde(default)]
    pub components: BTreeMap<String, serde_json::Value>,
    /// What it is: a name from `prefabs`.
    pub prefab: String,
    /// Where its centre stands.
    pub at: [f32; 2],
    /// Its name for scripts; `<prefab>-<index>` when left out.
    #[serde(default)]
    pub name: Option<String>,
    /// Replaces the prefab's collider.
    #[serde(default)]
    pub collider: Option<[f32; 2]>,
    /// Merged over the prefab's actor, object by object.
    #[serde(default)]
    pub actor: Option<serde_json::Value>,
}

impl AreaFile {
    /// Reads an `area.json`; the error says what is wrong.
    pub fn parse(json: &str) -> Result<Self, String> {
        let mut document: serde_json::Value =
            serde_json::from_str(json).map_err(|err| err.to_string())?;
        resolve_prefabs(&mut document)?;
        let area: Self = serde_json::from_value(document).map_err(|err| err.to_string())?;
        area.validate()?;
        Ok(area)
    }

    /// Checks every name the file uses refers to something it defines.
    fn validate(&self) -> Result<(), String> {
        fn visit(
            name: &str,
            prefabs: &BTreeMap<String, Prefab>,
            visiting: &mut Vec<String>,
            done: &mut std::collections::BTreeSet<String>,
        ) -> Result<(), String> {
            if done.contains(name) {
                return Ok(());
            }
            if visiting.iter().any(|entry| entry == name) {
                return Err(format!("prefab child cycle involving `{name}`"));
            }
            let prefab = prefabs
                .get(name)
                .ok_or_else(|| format!("unknown child prefab `{name}`"))?;
            visiting.push(name.to_owned());
            for child in &prefab.children {
                if !child.offset.iter().all(|value| value.is_finite()) {
                    return Err(format!("prefab `{name}` child offset must be finite"));
                }
                visit(&child.prefab, prefabs, visiting, done)?;
            }
            visiting.pop();
            done.insert(name.to_owned());
            Ok(())
        }
        let mut done = std::collections::BTreeSet::new();
        for name in self.prefabs.keys() {
            visit(name, &self.prefabs, &mut Vec::new(), &mut done)?;
        }
        for (name, prefab) in &self.prefabs {
            for sprite in prefab.sprite.iter().chain(prefab.states.values()) {
                if !self.sprites.contains_key(sprite) {
                    return Err(format!("prefab `{name}` names unknown sprite `{sprite}`"));
                }
            }
        }
        for (name, prefab) in &self.prefabs {
            for sound in prefab.sounds.values() {
                if !self.sounds.contains_key(sound) {
                    return Err(format!("prefab `{name}` names unknown sound `{sound}`"));
                }
            }
            let spawned = prefab.spawner.as_ref().map(|s| &s.prefab);
            for other in prefab.drops.iter().chain(spawned) {
                if !self.prefabs.contains_key(other) {
                    return Err(format!("prefab `{name}` names unknown prefab `{other}`"));
                }
            }
            if let Some(spawner) = &prefab.spawner {
                if !(spawner.every.is_finite() && spawner.every > 0.0) {
                    return Err(format!("prefab `{name}`: spawner.every must be above 0"));
                }
            }
        }
        if let Some(music) = &self.music {
            if !self.sounds.contains_key(&music.sound) {
                return Err(format!("music names unknown sound `{}`", music.sound));
            }
        }
        let mut trigger_names = std::collections::BTreeSet::new();
        for trigger in &self.triggers {
            if !trigger_names.insert(&trigger.name) {
                return Err(format!("trigger `{}` is defined twice", trigger.name));
            }
        }
        if let Some(player) = &self.player {
            if !self.prefabs.contains_key(player) {
                return Err(format!("player names unknown prefab `{player}`"));
            }
        }
        if !self.gravity.is_finite() {
            return Err("gravity must be a number".into());
        }
        for (index, placement) in self.entities.iter().enumerate() {
            if !self.prefabs.contains_key(&placement.prefab) {
                return Err(format!(
                    "entity {index} names unknown prefab `{}`",
                    placement.prefab
                ));
            }
        }
        for (name, sprite) in &self.sprites {
            let sources = [
                sprite.image.is_some() && sprite.sheet.is_none() && sprite.pack.is_none(),
                sprite.sheet.is_some() && sprite.pack.is_none(),
                sprite.pack.is_some() && sprite.asset.is_some(),
            ];
            if sources.iter().filter(|&&source| source).count() != 1 {
                return Err(format!(
                    "sprite `{name}` needs exactly one of `image`, `sheet`, or `pack` + `asset`"
                ));
            }
            if sprite.image.is_none() && sprite.animation.is_none() {
                return Err(format!("sprite `{name}` needs an `animation`"));
            }
            if sprite.frames == 0 {
                return Err(format!("sprite `{name}` needs at least one frame"));
            }
        }
        Ok(())
    }
}

fn resolve_prefabs(document: &mut serde_json::Value) -> Result<(), String> {
    let Some(prefabs) = document.get_mut("prefabs") else {
        return Ok(());
    };
    let Some(definitions) = prefabs.as_object() else {
        return Err("prefabs must be an object".into());
    };
    let definitions = definitions.clone();
    fn resolve(
        name: &str,
        definitions: &serde_json::Map<String, serde_json::Value>,
        visiting: &mut Vec<String>,
        done: &mut BTreeMap<String, serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        if let Some(value) = done.get(name) {
            return Ok(value.clone());
        }
        if visiting.iter().any(|entry| entry == name) {
            return Err(format!("prefab inheritance cycle involving `{name}`"));
        }
        let mut value = definitions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown prefab `{name}`"))?;
        let object = value
            .as_object_mut()
            .ok_or_else(|| format!("prefab `{name}` must be an object"))?;
        let parent = object.remove("extends");
        visiting.push(name.to_owned());
        if let Some(parent) = parent {
            let parent = parent
                .as_str()
                .ok_or_else(|| format!("prefab `{name}`: extends must be a name"))?;
            let mut base = resolve(parent, definitions, visiting, done)?;
            merge(&mut base, &value);
            value = base;
        }
        visiting.pop();
        done.insert(name.to_owned(), value.clone());
        Ok(value)
    }
    let mut resolved = BTreeMap::new();
    for name in definitions.keys() {
        resolve(name, &definitions, &mut Vec::new(), &mut resolved)?;
    }
    *prefabs = serde_json::to_value(resolved).map_err(|err| err.to_string())?;
    Ok(())
}

/// Merges `over` into `base`: objects merge key by key, anything else replaces.
pub fn merge(base: &mut serde_json::Value, over: &serde_json::Value) {
    match (base, over) {
        (serde_json::Value::Object(base), serde_json::Value::Object(over)) => {
            for (key, value) in over {
                merge(
                    base.entry(key.clone()).or_insert(serde_json::Value::Null),
                    value,
                );
            }
        }
        (base, over) => *base = over.clone(),
    }
}

#[cfg(test)]
mod tests;
