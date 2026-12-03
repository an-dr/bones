//! The loader with no engine attached: it reads area folders and turns
//! loads, gameplay states, and area API requests into the messages to
//! publish.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use bones_messages::area::{Defeated as AreaDefeated, Interacted, Loaded, Unloaded, API_VERSION};
use bones_messages::game_core::{
    EntityOp, EntityOpMessage, LoadTilemap, PhysicsWorlds, Shape, SpritePresentation, TilesetImage,
};
use bones_messages::gameplay::{Actor, Remove};
use bones_messages::gfx::LoadSprite;
use bones_messages::{EncodeMessage, Message};
use serde::Serialize;

use crate::format::{merge, AreaFile, Prefab};
use crate::sheet::{self, AssetPack, SpriteSheet};

/// One message to publish.
#[derive(Debug, Clone, PartialEq)]
pub struct Out {
    pub topic: &'static str,
    pub payload: Vec<u8>,
}

fn out<M: EncodeMessage + Message>(message: &M) -> Out {
    Out {
        topic: M::TOPIC,
        payload: message.encode(),
    }
}

fn op(op: EntityOp) -> Out {
    out(&EntityOpMessage(op))
}

/// One entry of the area list the module answers with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AreaInfo {
    pub name: String,
    pub title: String,
    pub description: String,
    pub order: i32,
}

/// Where the loader finds areas and shared assets, and which ids it may use.
#[derive(Debug, Clone)]
pub struct Paths {
    /// Holds one folder per area.
    pub areas: PathBuf,
    /// Files an area names as `assets:<path>`.
    pub assets: Option<PathBuf>,
}

#[derive(Debug, Clone)]
struct Placed {
    entity_id: u32,
    prefab: String,
    at: (f32, f32),
}

#[derive(Debug)]
struct Current {
    name: String,
    area: AreaFile,
    /// Sprite id and presentation at the frame size, by sprite name.
    sprites: BTreeMap<String, SpritePresentation>,
    /// Living entities by name.
    entities: BTreeMap<String, Placed>,
    names: BTreeMap<u32, String>,
}

/// Loads one area at a time.
pub struct Loader {
    paths: Paths,
    first_sprite_id: u32,
    first_entity_id: u32,
    next_entity_id: u32,
    invisible_loaded: bool,
    camera_target: Option<u32>,
    current: Option<Current>,
}

impl Loader {
    /// Sprite ids from `first_sprite_id` and entity ids from
    /// `first_entity_id` up are the loader's; keep other owners below them.
    /// `first_sprite_id` itself is the transparent pixel that collider-only
    /// entities wear.
    pub fn new(paths: Paths, first_sprite_id: u32, first_entity_id: u32) -> Self {
        Self {
            paths,
            first_sprite_id,
            first_entity_id,
            next_entity_id: first_entity_id,
            invisible_loaded: false,
            camera_target: None,
            current: None,
        }
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Replaces where areas and shared assets are read from.
    pub fn set_paths(&mut self, paths: Paths) {
        self.paths = paths;
    }

    /// The entity the camera follows in every area, usually the player.
    pub fn follow(&mut self, entity_id: u32) {
        self.camera_target = Some(entity_id);
    }

    /// The loaded area's folder name.
    pub fn current(&self) -> Option<&str> {
        self.current.as_ref().map(|current| current.name.as_str())
    }

    /// Whether the loaded area has a script (`init.lua`).
    pub fn has_script(&self, name: &str) -> bool {
        self.area_dir(name)
            .is_some_and(|dir| dir.join("init.lua").is_file())
    }

    /// Every area in the areas folder that parses, by `order` then name;
    /// with the reason for each that does not.
    pub fn list(&self) -> (Vec<AreaInfo>, Vec<String>) {
        let mut areas = Vec::new();
        let mut errors = Vec::new();
        let Ok(entries) = std::fs::read_dir(&self.paths.areas) else {
            return (
                areas,
                vec![format!("{} is not readable", self.paths.areas.display())],
            );
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !entry.path().join("area.json").is_file() {
                continue;
            }
            match self.read(&name) {
                Ok(area) => areas.push(AreaInfo {
                    name,
                    title: area.title,
                    description: area.description,
                    order: area.order,
                }),
                Err(err) => errors.push(err),
            }
        }
        areas.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
        (areas, errors)
    }

    fn area_dir(&self, name: &str) -> Option<PathBuf> {
        let plain = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        plain.then(|| self.paths.areas.join(name))
    }

    fn read(&self, name: &str) -> Result<AreaFile, String> {
        let dir = self
            .area_dir(name)
            .ok_or_else(|| format!("`{name}` is not an area name"))?;
        let text = std::fs::read_to_string(dir.join("area.json"))
            .map_err(|err| format!("{name}/area.json: {err}"))?;
        let area = AreaFile::parse(&text).map_err(|err| format!("{name}/area.json: {err}"))?;
        if area.api != API_VERSION {
            return Err(format!(
                "{name}/area.json is written for area API {}, this engine speaks {API_VERSION}",
                area.api
            ));
        }
        Ok(area)
    }

    /// Resolves a path an area names: `assets:<path>` in the shared assets,
    /// anything else in the area's folder. Absolute paths and `..` are
    /// refused, so an area reads only its own folder and the shared assets.
    fn resolve(&self, area: &str, path: &str) -> Result<PathBuf, String> {
        let (root, relative) = match path.strip_prefix("assets:") {
            Some(rest) => (
                self.paths
                    .assets
                    .clone()
                    .ok_or_else(|| format!("`{path}`: no shared assets folder is set"))?,
                rest,
            ),
            None => (self.area_dir(area).expect("a checked area name"), path),
        };
        let relative = Path::new(relative);
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(format!("`{path}` leaves its folder"));
        }
        Ok(root.join(relative))
    }

    fn read_bytes(&self, area: &str, path: &str) -> Result<Vec<u8>, String> {
        let file = self.resolve(area, path)?;
        std::fs::read(&file).map_err(|err| format!("{}: {err}", file.display()))
    }

    /// Unloads the current area, then loads `name`. On an error nothing of
    /// the new area is published.
    pub fn load(&mut self, name: &str) -> Result<Vec<Out>, String> {
        let area = self.read(name)?;
        let mut outs = Vec::new();
        let mut sprites = BTreeMap::new();
        let mut next_sprite = self.first_sprite_id + 1;
        if !self.invisible_loaded {
            outs.push(out(&LoadSprite {
                id: self.first_sprite_id,
                png_bytes: &sheet::transparent_pixel(),
            }));
        }
        for (sprite_name, def) in &area.sprites {
            let id = next_sprite;
            next_sprite += 1;
            let (png, presentation) = self
                .sprite(name, def, id)
                .map_err(|err| format!("{name}: sprite `{sprite_name}`: {err}"))?;
            outs.push(out(&LoadSprite {
                id,
                png_bytes: &png,
            }));
            sprites.insert(sprite_name.clone(), presentation);
        }
        if let Some(map) = &area.map {
            let tmx = self.read_bytes(name, &map.tmx)?;
            let mut images = Vec::new();
            for (tileset, def) in &map.tilesets {
                let mut png = self.read_bytes(name, &def.image)?;
                if let Some([tile, pad]) = def.extrude {
                    png = sheet::extrude_tiles(&png, tile, pad)
                        .map_err(|err| format!("{name}: tileset `{tileset}`: {err}"))?;
                }
                images.push((tileset.clone(), next_sprite, png));
                next_sprite += 1;
            }
            outs.push(out(&LoadTilemap {
                tmx_bytes: &tmx,
                tileset_images: images
                    .iter()
                    .map(|(name, sprite_id, png)| TilesetImage {
                        name,
                        sprite_id: *sprite_id,
                        png_bytes: png,
                    })
                    .collect(),
            }));
        }

        // Everything read: now it is safe to replace the current area.
        let mut unload = self.unload();
        unload.append(&mut outs);
        let mut outs = unload;
        self.invisible_loaded = true;
        let mut current = Current {
            name: name.to_string(),
            area,
            sprites,
            entities: BTreeMap::new(),
            names: BTreeMap::new(),
        };
        for (index, placement) in current.area.entities.clone().iter().enumerate() {
            let entity_name = placement
                .name
                .clone()
                .unwrap_or_else(|| format!("{}-{index}", placement.prefab));
            let mut actor = current.area.prefabs[&placement.prefab].actor.clone();
            if let (Some(base), Some(over)) = (&mut actor, &placement.actor) {
                merge(base, over);
            } else if placement.actor.is_some() {
                actor = placement.actor.clone();
            }
            self.spawn(
                &mut current,
                &entity_name,
                &placement.prefab,
                (placement.at[0], placement.at[1]),
                placement.collider,
                actor,
                &mut outs,
            );
        }
        if let Some(entity_id) = self.camera_target {
            let camera = current.area.camera;
            outs.push(op(EntityOp::SetCameraFollow {
                entity_id,
                viewport_w: camera.viewport[0],
                viewport_h: camera.viewport[1],
                zoom: camera.zoom,
            }));
            outs.push(op(EntityOp::SetCameraSmoothing {
                responsiveness: camera.smoothing,
            }));
        }
        outs.push(out(&Loaded {
            api: current.area.api,
            spawn_x: current.area.spawn[0],
            spawn_y: current.area.spawn[1],
            area: name,
        }));
        self.current = Some(current);
        Ok(outs)
    }

    fn sprite(
        &self,
        area: &str,
        def: &crate::format::SpriteDef,
        id: u32,
    ) -> Result<(Vec<u8>, SpritePresentation), String> {
        let text = |err: sheet::SheetError| err.to_string();
        let from_sheet = |sheet: &SpriteSheet, image: Vec<u8>| {
            let animation = def.animation.as_deref().expect("validated");
            let shift = def
                .feet
                .map_or((0, 0), |[x, y]| sheet.shift_feet_to((x, y)));
            let png = sheet.cut_strip(&image, animation, shift).map_err(text)?;
            let presentation = sheet
                .presentation(animation, id, sheet.frame_size)
                .map_err(text)?;
            Ok::<_, String>((png, presentation))
        };
        if let Some(path) = &def.sheet {
            let sheet = SpriteSheet::parse(&String::from_utf8_lossy(&self.read_bytes(area, path)?))
                .map_err(text)?;
            let image = def
                .image
                .clone()
                .unwrap_or_else(|| sibling(path, &sheet.image));
            return from_sheet(&sheet, self.read_bytes(area, &image)?);
        }
        if let (Some(path), Some(asset)) = (&def.pack, &def.asset) {
            let pack = AssetPack::parse(&String::from_utf8_lossy(&self.read_bytes(area, path)?))
                .map_err(text)?;
            let sheet = pack.sheet(asset).map_err(text)?;
            let image = self.read_bytes(area, &sibling(path, &sheet.image))?;
            return from_sheet(sheet, image);
        }
        let path = def.image.as_deref().expect("validated");
        let png = self.read_bytes(area, path)?;
        let (width, height) = sheet::image_size(&png).map_err(text)?;
        let frame_w = width / def.frames;
        let frame_duration = if def.fps > 0.0 { 1.0 / def.fps } else { 0.0 };
        let presentation = SpritePresentation {
            sprite: bones_messages::game_core::Sprite {
                sprite_id: id,
                frame_w,
                frame_h: height,
                frame_count: def.frames,
                frame_duration,
            },
            frames_per_row: def.frames,
            draw_w: frame_w,
            draw_h: height,
            looping: def.looping && def.frames > 1,
            advance_while_stopped: true,
            flip_h: false,
            flip_v: false,
        };
        Ok((png, presentation))
    }

    fn presentation(&self, current: &Current, prefab: &Prefab, sprite: &str) -> SpritePresentation {
        let mut presentation = current.sprites[sprite];
        if let Some([w, h]) = prefab.draw {
            presentation.draw_w = w;
            presentation.draw_h = h;
        }
        presentation
    }

    fn invisible(&self) -> SpritePresentation {
        SpritePresentation {
            sprite: bones_messages::game_core::Sprite {
                sprite_id: self.first_sprite_id,
                frame_w: 1,
                frame_h: 1,
                frame_count: 1,
                frame_duration: 0.0,
            },
            frames_per_row: 1,
            draw_w: 1,
            draw_h: 1,
            looping: false,
            advance_while_stopped: false,
            flip_h: false,
            flip_v: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(
        &mut self,
        current: &mut Current,
        name: &str,
        prefab_name: &str,
        at: (f32, f32),
        collider: Option<[f32; 2]>,
        actor: Option<serde_json::Value>,
        outs: &mut Vec<Out>,
    ) {
        let prefab = current.area.prefabs[prefab_name].clone();
        let entity_id = self.next_entity_id;
        self.next_entity_id += 1;
        let presentation = match &prefab.sprite {
            Some(sprite) => self.presentation(current, &prefab, sprite),
            None => self.invisible(),
        };
        let [half_w, half_h] = collider.unwrap_or(prefab.collider);
        outs.push(op(EntityOp::Spawn {
            entity_id,
            x: at.0,
            y: at.1,
            sprite: Some(presentation.sprite),
            square_color: (0, 0, 0, 0),
            shape: Shape::Rect,
            collider_half_w: half_w,
            collider_half_h: half_h,
            body_kind: prefab.body.kind(),
            worlds: PhysicsWorlds::RETRO,
        }));
        outs.push(op(EntityOp::SetSprite {
            entity_id,
            presentation,
        }));
        if let Some(actor) = actor {
            outs.push(out(&Actor {
                entity_id,
                config: &actor.to_string(),
            }));
        }
        current.names.insert(entity_id, name.to_string());
        current.entities.insert(
            name.to_string(),
            Placed {
                entity_id,
                prefab: prefab_name.to_string(),
                at,
            },
        );
    }

    /// Removes everything the current area placed or spawned.
    pub fn unload(&mut self) -> Vec<Out> {
        let Some(current) = self.current.take() else {
            return Vec::new();
        };
        let mut outs = Vec::new();
        for placed in current.entities.values() {
            outs.push(out(&Remove {
                entity_id: placed.entity_id,
            }));
            outs.push(op(EntityOp::Despawn {
                entity_id: placed.entity_id,
            }));
        }
        outs.push(out(&Unloaded {
            area: &current.name,
        }));
        self.next_entity_id = self.first_entity_id;
        outs
    }

    /// Area API: spawns a prefab under a new name.
    pub fn spawn_named(
        &mut self,
        name: &str,
        prefab: &str,
        at: (f32, f32),
    ) -> Result<Vec<Out>, String> {
        let mut current = self.current.take().ok_or("no area is loaded")?;
        let result = if current.entities.contains_key(name) {
            Err(format!("an entity named `{name}` exists"))
        } else if let Some(definition) = current.area.prefabs.get(prefab) {
            let mut outs = Vec::new();
            let actor = definition.actor.clone();
            self.spawn(&mut current, name, prefab, at, None, actor, &mut outs);
            Ok(outs)
        } else {
            Err(format!("no prefab `{prefab}`"))
        };
        self.current = Some(current);
        result
    }

    /// Area API: removes a named entity.
    pub fn despawn_named(&mut self, name: &str) -> Vec<Out> {
        let Some(current) = &mut self.current else {
            return Vec::new();
        };
        let Some(placed) = current.entities.remove(name) else {
            return Vec::new();
        };
        current.names.remove(&placed.entity_id);
        vec![
            out(&Remove {
                entity_id: placed.entity_id,
            }),
            op(EntityOp::Despawn {
                entity_id: placed.entity_id,
            }),
        ]
    }

    /// Records where game-core put one of the area's entities.
    pub fn moved(&mut self, entity_id: u32, x: f32, y: f32) {
        if let Some(current) = &mut self.current {
            if let Some(name) = current.names.get(&entity_id) {
                if let Some(placed) = current.entities.get_mut(name) {
                    placed.at = (x, y);
                }
            }
        }
    }

    /// Shows the sprite the prefab gives a gameplay state. At `death` the
    /// entity loses its collider; at `gone` it is removed.
    pub fn state(&mut self, entity_id: u32, state: &str) -> Vec<Out> {
        let Some(current) = &self.current else {
            return Vec::new();
        };
        let Some(name) = current.names.get(&entity_id).cloned() else {
            return Vec::new();
        };
        if state == "gone" {
            return self.despawn_named(&name);
        }
        let placed = &current.entities[&name];
        let prefab = &current.area.prefabs[&placed.prefab];
        let sprite = prefab.states.get(state).or(prefab.sprite.as_ref());
        let Some(sprite) = sprite else {
            return Vec::new();
        };
        let presentation = self.presentation(current, prefab, sprite);
        let mut outs = Vec::new();
        if state == "death" && prefab.collider != [0.0, 0.0] {
            outs.push(op(EntityOp::Despawn { entity_id }));
            outs.push(op(EntityOp::Spawn {
                entity_id,
                x: placed.at.0,
                y: placed.at.1,
                sprite: Some(presentation.sprite),
                square_color: (0, 0, 0, 0),
                shape: Shape::Rect,
                collider_half_w: 0.0,
                collider_half_h: 0.0,
                body_kind: bones_messages::game_core::BodyKind::Fixed,
                worlds: PhysicsWorlds::RETRO,
            }));
        }
        outs.push(op(EntityOp::SetSprite {
            entity_id,
            presentation,
        }));
        outs
    }

    /// Tells scripts a named entity was defeated.
    pub fn defeated(&self, entity_id: u32) -> Vec<Out> {
        let Some(current) = &self.current else {
            return Vec::new();
        };
        match current.names.get(&entity_id) {
            Some(name) => vec![out(&AreaDefeated {
                name,
                prefab: &current.entities[name].prefab,
            })],
            None => Vec::new(),
        }
    }

    /// The nearest entity the player can interact with, within `reach` of
    /// its centre.
    pub fn interact(&self, at: (f32, f32), reach: f32) -> Vec<Out> {
        let Some(current) = &self.current else {
            return Vec::new();
        };
        let nearest = current
            .entities
            .iter()
            .filter(|(_, placed)| current.area.prefabs[&placed.prefab].interact)
            .map(|(name, placed)| {
                let distance = (placed.at.0 - at.0).hypot(placed.at.1 - at.1);
                (distance, name)
            })
            .filter(|(distance, _)| *distance <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest {
            Some((_, name)) => vec![out(&Interacted { name })],
            None => Vec::new(),
        }
    }
}

/// `file` next to `document`: the path of `file` relative to the folder
/// that holds `document`.
fn sibling(document: &str, file: &str) -> String {
    match document.rfind('/') {
        Some(slash) => format!("{}/{file}", &document[..slash]),
        None => match document.split_once(':') {
            Some((prefix, _)) => format!("{prefix}:{file}"),
            None => file.to_string(),
        },
    }
}

#[cfg(test)]
mod tests;
