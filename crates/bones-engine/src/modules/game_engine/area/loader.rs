//! The loader with no engine attached: it reads area folders and turns
//! loads, actor states, and area API requests into the messages to
//! publish.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use crate::modules::game_engine::components::ComponentService;
use bones_engine_messages::audio::{LoadSound, PlayAt, PlayMusic, PlaySound, StopMusic};
use bones_engine_messages::game_area::{
    Defeated as AreaDefeated, Entered, Exited, Flags, Interacted, Loaded, Picked, Reward, Unloaded,
    API_VERSION,
};
use bones_engine_messages::game_behaviours::{Actor, Gravity, Obstacles, Remove};
use bones_engine_messages::game_core::{
    EntityOp, EntityOpMessage, LoadTilemap, PhysicsWorlds, SpritePresentation, TilesetImage,
};
use bones_engine_messages::gfx::LoadSprite;
use bones_engine_messages::{EncodeMessage, Message};
use serde::Serialize;

use crate::modules::game_engine::area::format::{merge, AreaFile, Body, Prefab};
use crate::modules::game_engine::area::sheet::{self, AssetPack, Source, SpriteSheet};

/// One message to publish.
#[derive(Debug, Clone, PartialEq)]
pub struct Out {
    /// The bus topic it goes out on.
    pub topic: &'static str,
    /// The encoded message.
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
    /// The name of its folder.
    pub name: String,
    /// What the player reads.
    pub title: String,
    /// More about it, for the player.
    pub description: String,
    /// Its place in the list, lowest first.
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
    /// Names of the attached entities, removed with this one.
    children: Vec<String>,
}

#[derive(Debug)]
struct Current {
    name: String,
    area: AreaFile,
    /// Sprite id and presentation at the frame size, and where in a shared
    /// sheet it plays, by sprite name.
    sprites: BTreeMap<String, (SpritePresentation, Option<Source>)>,
    /// Living entities by name.
    entities: BTreeMap<String, Placed>,
    names: BTreeMap<u32, String>,
    /// Sound ids by sound name.
    sounds: BTreeMap<String, u32>,
    /// Triggers the followed entity stands in.
    inside: BTreeSet<String>,
    /// Each spawner's clock and what it spawned, by the spawner's name.
    spawners: BTreeMap<String, SpawnerState>,
    /// The entity showing each projectile in flight, by projectile id.
    shots: BTreeMap<u32, String>,
    /// Numbers names of drops and spawns.
    serial: u32,
}

#[derive(Debug, Default)]
struct SpawnerState {
    clock: f32,
    spawned: u32,
    children: Vec<String>,
}

/// What a move of the followed entity caused.
#[derive(Debug, Default)]
pub struct Moved {
    pub outs: Vec<Out>,
    /// An area a door trigger asks to load.
    pub load: Option<String>,
}

/// Sound ids from here up are the loader's.
const FIRST_SOUND_ID: u32 = 10_000;

/// Loads one area at a time.
pub struct Loader {
    components: Option<ComponentService>,
    paths: Paths,
    first_sprite_id: u32,
    first_entity_id: u32,
    next_entity_id: u32,
    invisible_loaded: bool,
    camera_target: Option<u32>,
    /// The followed entity is the loaded area's own player.
    own_player: bool,
    current: Option<Current>,
    /// Saved flags of every area, by area name.
    flags: slots::Flags,
    slots: BTreeMap<u32, slots::Slot>,
    /// Where the followed entity last was.
    target_at: (f32, f32),
    /// Whether the flags changed since [`Loader::take_flags_changed`].
    flags_changed: bool,
}

impl Loader {
    /// Sprite ids from `first_sprite_id` and entity ids from
    /// `first_entity_id` up are the loader's; keep other owners below them.
    /// `first_sprite_id` itself is the transparent pixel that collider-only
    /// entities wear.
    pub fn new(paths: Paths, first_sprite_id: u32, first_entity_id: u32) -> Self {
        Self {
            components: None,
            paths,
            first_sprite_id,
            first_entity_id,
            next_entity_id: first_entity_id,
            invisible_loaded: false,
            camera_target: None,
            own_player: false,
            current: None,
            flags: BTreeMap::new(),
            slots: BTreeMap::new(),
            target_at: (0.0, 0.0),
            flags_changed: false,
        }
    }

    /// Sets the component registry used to validate area values.
    pub fn set_components(&mut self, components: ComponentService) {
        self.components = Some(components);
    }

    /// Whether the flags or slots changed since the last call; the owner
    /// saves them.
    pub fn take_flags_changed(&mut self) -> bool {
        std::mem::take(&mut self.flags_changed)
    }

    fn save_flags(&mut self) {
        self.flags_changed = true;
    }

    fn flag(&self, area: &str, key: &str) -> bool {
        self.flags
            .get(area)
            .is_some_and(|flags| flags.contains_key(key))
    }

    /// Area API: sets, or with an empty value clears, one of the current
    /// area's flags. The value is JSON when it parses, else a string.
    pub fn set_flag(&mut self, key: &str, value: &str) -> Vec<Out> {
        let Some(area) = self.current().map(str::to_string) else {
            return Vec::new();
        };
        let flags = self.flags.entry(area).or_default();
        if value.is_empty() {
            flags.remove(key);
        } else {
            let value = serde_json::from_str(value)
                .unwrap_or_else(|_| serde_json::Value::String(value.to_string()));
            flags.insert(key.to_string(), value);
        }
        self.save_flags();
        self.flags_out()
    }

    /// `game-area/flags` for the current area.
    pub fn flags_out(&self) -> Vec<Out> {
        let Some(area) = self.current() else {
            return Vec::new();
        };
        let flags = self.flags.get(area).cloned().unwrap_or_default();
        vec![out(&Flags {
            area,
            flags: &serde_json::Value::Object(flags).to_string(),
        })]
    }

    /// Where it finds areas and assets.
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

    /// Loads every area into a throwaway loader and reports each one's
    /// problem: unreadable files, bad sheets, unknown names. Publishes nothing.
    pub fn check_all(&self) -> Vec<(String, Result<(), String>)> {
        let (areas, errors) = self.list();
        let mut results: Vec<_> = areas
            .into_iter()
            .map(|info| {
                let mut scratch = Loader::new(
                    self.paths.clone(),
                    self.first_sprite_id,
                    self.first_entity_id,
                );
                scratch.components = self.components.clone();
                let result = scratch.load(&info.name).map(|_| ());
                (info.name, result)
            })
            .collect();
        results.extend(errors.into_iter().map(|err| (String::new(), Err(err))));
        results
    }

    /// The newest modification time of any file in the loaded area's folder
    /// and below; it changes when the area is edited.
    pub fn stamp(&self) -> Option<std::time::SystemTime> {
        fn newest(dir: &Path, depth: u32) -> Option<std::time::SystemTime> {
            let mut best = None;
            for entry in std::fs::read_dir(dir).ok()?.flatten() {
                let path = entry.path();
                let time = if path.is_dir() && depth < 4 {
                    newest(&path, depth + 1)
                } else {
                    entry.metadata().and_then(|m| m.modified()).ok()
                };
                best = best.max(time);
            }
            best
        }
        newest(&self.area_dir(self.current()?)?, 0)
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
        if let Some(service) = &self.components {
            let registry = service.read().map_err(|error| error.to_string())?;
            for (prefab_name, prefab) in &area.prefabs {
                for (component, value) in &prefab.components {
                    registry.validate(component, value).map_err(|error| {
                        format!("{name}: prefab `{prefab_name}` component `{component}`: {error}")
                    })?;
                }
            }
            for (index, placement) in area.entities.iter().enumerate() {
                let mut values = area.prefabs[&placement.prefab].components.clone();
                for (component, value) in &placement.components {
                    merge(
                        values
                            .entry(component.clone())
                            .or_insert(serde_json::Value::Null),
                        value,
                    );
                }
                for (component, value) in &values {
                    registry.validate(component, value).map_err(|error| {
                        format!("{name}: placement {index} component `{component}`: {error}")
                    })?;
                }
            }
        }
        let mut outs = Vec::new();
        let mut sprites = BTreeMap::new();
        let mut next_sprite = self.first_sprite_id + 1;
        if !self.invisible_loaded {
            outs.push(out(&LoadSprite {
                id: self.first_sprite_id,
                png_bytes: &sheet::transparent_pixel(),
            }));
        }
        // A sheet several sprites play from is loaded once.
        let mut sheets: BTreeMap<String, u32> = BTreeMap::new();
        for (sprite_name, def) in &area.sprites {
            let loaded = self
                .sprite(name, def, next_sprite)
                .map_err(|err| format!("{name}: sprite `{sprite_name}`: {err}"))?;
            let mut presentation = loaded.presentation;
            match loaded.sheet.as_ref().and_then(|key| sheets.get(key)) {
                Some(&id) => presentation.sprite.sprite_id = id,
                None => {
                    outs.push(out(&LoadSprite {
                        id: next_sprite,
                        png_bytes: &loaded.png,
                    }));
                    if let Some(key) = loaded.sheet {
                        sheets.insert(key, next_sprite);
                    }
                    next_sprite += 1;
                }
            }
            sprites.insert(sprite_name.clone(), (presentation, loaded.source));
        }
        let mut sounds = BTreeMap::new();
        for (index, (sound_name, path)) in area.sounds.iter().enumerate() {
            let bytes = self
                .read_bytes(name, path)
                .map_err(|err| format!("{name}: sound `{sound_name}`: {err}"))?;
            let id = FIRST_SOUND_ID + index as u32;
            outs.push(out(&LoadSound { id, bytes: &bytes }));
            sounds.insert(sound_name.clone(), id);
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
        self.target_at = (area.spawn[0], area.spawn[1]);
        let mut current = Current {
            name: name.to_string(),
            area,
            sprites,
            entities: BTreeMap::new(),
            names: BTreeMap::new(),
            sounds,
            inside: BTreeSet::new(),
            spawners: BTreeMap::new(),
            shots: BTreeMap::new(),
            serial: 0,
        };
        for (index, placement) in current.area.entities.clone().iter().enumerate() {
            let entity_name = placement
                .name
                .clone()
                .unwrap_or_else(|| format!("{}-{index}", placement.prefab));
            let prefab = &current.area.prefabs[&placement.prefab];
            if prefab.pickup.as_ref().is_some_and(|p| p.once)
                && self.flag(name, &picked_flag(&entity_name))
            {
                continue;
            }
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
                Some(&placement.components),
                &mut outs,
            );
        }
        // An area brings its player only to a game that follows nobody.
        if let Some(prefab) = current.area.player.clone() {
            if self.camera_target.is_none() {
                self.camera_target = Some(self.next_entity_id);
                self.own_player = true;
                let at = (current.area.spawn[0], current.area.spawn[1]);
                let actor = current.area.prefabs[&prefab].actor.clone();
                self.spawn(
                    &mut current,
                    "player",
                    &prefab,
                    at,
                    None,
                    actor,
                    None,
                    &mut outs,
                );
            }
        }
        outs.push(out(&Gravity {
            y: current.area.gravity,
        }));
        outs.push(obstacles_out(&current));
        if let Some(music) = &current.area.music {
            outs.push(out(&PlayMusic {
                id: current.sounds[&music.sound],
                volume: music.volume,
            }));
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
            outs.push(bounds_out(camera.bounds));
            outs.push(op(EntityOp::SetCameraLookAhead {
                distance: camera.look_ahead,
            }));
            if let Some(rect) = camera.rect {
                outs.push(view_out(0, entity_id, rect, camera.zoom));
            }
            for (index, view) in current.area.views.iter().enumerate() {
                let followed = match &view.follow {
                    None => Some(entity_id),
                    Some(name) => current.entities.get(name).map(|placed| placed.entity_id),
                };
                match followed {
                    Some(followed) => {
                        outs.push(view_out(index as u8 + 1, followed, view.rect, view.zoom))
                    }
                    None => eprintln!("area: {name}: view {index} follows no placed entity"),
                }
            }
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
        def: &crate::modules::game_engine::area::format::SpriteDef,
        id: u32,
    ) -> Result<LoadedSprite, String> {
        let text = |err: sheet::SheetError| err.to_string();
        let from_sheet = |sheet: &SpriteSheet, image_path: String| {
            let animation = def.animation.as_deref().expect("validated");
            let feet = def.feet.map(|[x, y]| (x, y));
            let image = self.read_bytes(area, &image_path)?;
            let presentation = sheet
                .presentation(animation, id, sheet.frame_size)
                .map_err(text)?;
            if let Some(source) = sheet.source(animation, feet).map_err(text)? {
                return Ok::<_, String>(LoadedSprite {
                    png: image,
                    presentation,
                    source: Some(source),
                    sheet: Some(image_path),
                });
            }
            let shift = feet.map_or((0, 0), |target| sheet.shift_feet_to(target));
            Ok(LoadedSprite {
                png: sheet.cut_strip(&image, animation, shift).map_err(text)?,
                presentation,
                source: None,
                sheet: None,
            })
        };
        if let Some(path) = &def.sheet {
            let sheet = SpriteSheet::parse(&String::from_utf8_lossy(&self.read_bytes(area, path)?))
                .map_err(text)?;
            let image = def
                .image
                .clone()
                .unwrap_or_else(|| sibling(path, &sheet.image));
            return from_sheet(&sheet, image);
        }
        if let (Some(path), Some(asset)) = (&def.pack, &def.asset) {
            let pack = AssetPack::parse(&String::from_utf8_lossy(&self.read_bytes(area, path)?))
                .map_err(text)?;
            let sheet = pack.sheet(asset).map_err(text)?;
            return from_sheet(sheet, sibling(path, &sheet.image));
        }
        let path = def.image.as_deref().expect("validated");
        let png = self.read_bytes(area, path)?;
        let (width, height) = sheet::image_size(&png).map_err(text)?;
        let frame_w = width / def.frames;
        let frame_duration = if def.fps > 0.0 { 1.0 / def.fps } else { 0.0 };
        let presentation = SpritePresentation {
            sprite: bones_engine_messages::game_core::Sprite {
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
        Ok(LoadedSprite {
            png,
            presentation,
            source: None,
            sheet: None,
        })
    }

    fn presentation(
        &self,
        current: &Current,
        prefab: &Prefab,
        sprite: &str,
    ) -> (SpritePresentation, Option<Source>) {
        let (mut presentation, source) = current.sprites[sprite];
        if let Some([w, h]) = prefab.draw {
            presentation.draw_w = w;
            presentation.draw_h = h;
        }
        (presentation, source)
    }

    fn invisible(&self) -> SpritePresentation {
        SpritePresentation {
            sprite: bones_engine_messages::game_core::Sprite {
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
        components: Option<&BTreeMap<String, serde_json::Value>>,
        outs: &mut Vec<Out>,
    ) {
        let prefab = current.area.prefabs[prefab_name].clone();
        let entity_id = self.next_entity_id;
        self.next_entity_id += 1;
        let (presentation, source) = match &prefab.sprite {
            Some(sprite) => self.presentation(current, &prefab, sprite),
            None => (self.invisible(), None),
        };
        let [half_w, half_h] = collider.unwrap_or(prefab.collider);
        outs.push(op(EntityOp::Spawn {
            entity_id,
            x: at.0,
            y: at.1,
            sprite: Some(presentation.sprite),
            square_color: (0, 0, 0, 0),
            shape: prefab.shape.shape(),
            collider_half_w: half_w,
            collider_half_h: half_h,
            body_kind: prefab.body.kind(),
            worlds: PhysicsWorlds::RETRO,
        }));
        let mut values = prefab.components.clone();
        if let Some(overrides) = components {
            for (name, value) in overrides {
                merge(
                    values
                        .entry(name.clone())
                        .or_insert(serde_json::Value::Null),
                    value,
                );
            }
        }
        for (name, value) in values {
            outs.push(op(EntityOp::SetComponent {
                entity_id,
                name,
                json: value.to_string(),
            }));
        }
        outs.push(op(EntityOp::SetSprite {
            entity_id,
            presentation,
        }));
        push_source(outs, entity_id, source);
        if let Some(actor) = actor {
            outs.push(out(&Actor {
                entity_id,
                config: &actor.to_string(),
            }));
        }
        if prefab.spawner.is_some() {
            current
                .spawners
                .insert(name.to_string(), SpawnerState::default());
        }
        current.names.insert(entity_id, name.to_string());
        let children: Vec<String> = (0..prefab.children.len())
            .map(|index| format!("{name}.{index}"))
            .collect();
        current.entities.insert(
            name.to_string(),
            Placed {
                entity_id,
                prefab: prefab_name.to_string(),
                at,
                children: children.clone(),
            },
        );
        for (child, child_name) in prefab.children.iter().zip(children) {
            let actor = current.area.prefabs[&child.prefab].actor.clone();
            let child_at = (at.0 + child.offset[0], at.1 + child.offset[1]);
            let child_id = self.next_entity_id;
            self.spawn(
                current,
                &child_name,
                &child.prefab,
                child_at,
                None,
                actor,
                None,
                outs,
            );
            outs.push(op(EntityOp::SetComponent {
                entity_id: child_id,
                name: "parent".into(),
                json: serde_json::json!({"entity": entity_id, "offset": child.offset}).to_string(),
            }));
        }
    }

    /// Removes everything the current area placed or spawned.
    pub fn unload(&mut self) -> Vec<Out> {
        let Some(current) = self.current.take() else {
            return Vec::new();
        };
        if std::mem::take(&mut self.own_player) {
            self.camera_target = None;
        }
        let mut outs = Vec::new();
        if current.area.camera.rect.is_some() {
            outs.push(view_out(0, 0, [0; 4], 1.0));
        }
        for index in 0..current.area.views.len() {
            outs.push(view_out(index as u8 + 1, 0, [0; 4], 1.0));
        }
        for placed in current.entities.values() {
            outs.push(out(&Remove {
                entity_id: placed.entity_id,
            }));
            outs.push(op(EntityOp::Despawn {
                entity_id: placed.entity_id,
            }));
        }
        if current.area.map.is_some() {
            outs.push(op(EntityOp::ClearTilemap));
        }
        if current.area.music.is_some() {
            outs.push(out(&StopMusic));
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
            self.spawn(&mut current, name, prefab, at, None, actor, None, &mut outs);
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
        current.spawners.remove(name);
        let mut outs: Vec<Out> = placed
            .children
            .iter()
            .flat_map(|child| self.despawn_named(child))
            .collect();
        outs.push(out(&Remove {
            entity_id: placed.entity_id,
        }));
        outs.push(op(EntityOp::Despawn {
            entity_id: placed.entity_id,
        }));
        outs
    }

    /// Records where game-core put one of the area's entities. A move of the
    /// followed entity enters and leaves triggers and takes pickups.
    pub fn moved(&mut self, entity_id: u32, x: f32, y: f32) -> Moved {
        let mut moved = Moved::default();
        let Some(current) = &mut self.current else {
            return moved;
        };
        if let Some(name) = current.names.get(&entity_id) {
            if let Some(placed) = current.entities.get_mut(name) {
                placed.at = (x, y);
            }
        }
        if self.camera_target != Some(entity_id) {
            return moved;
        }
        self.target_at = (x, y);
        let area = current.name.clone();
        let mut new_flags = Vec::new();
        let confined = confinement(current);
        for trigger in &current.area.triggers {
            let within = (x - trigger.at[0]).abs() <= trigger.half[0]
                && (y - trigger.at[1]).abs() <= trigger.half[1];
            let was = current.inside.contains(&trigger.name);
            let flag = trigger_flag(&trigger.name);
            let spent = trigger.once
                && (self.flags.get(&area).is_some_and(|f| f.contains_key(&flag))
                    || new_flags.contains(&flag));
            if within && !was {
                current.inside.insert(trigger.name.clone());
                if spent {
                    continue;
                }
                moved.outs.push(out(&Entered {
                    name: &trigger.name,
                }));
                moved.outs.push(out(&bones_engine_messages::game::Event {
                    name: "area.entered",
                    entity: entity_id,
                    data: &serde_json::json!({"name": trigger.name}).to_string(),
                }));
                if trigger.once {
                    new_flags.push(flag);
                }
                if moved.load.is_none() {
                    moved.load = trigger.load.clone();
                }
            } else if !within && was {
                current.inside.remove(&trigger.name);
                if !spent || new_flags.contains(&flag) {
                    moved.outs.push(out(&Exited {
                        name: &trigger.name,
                    }));
                    moved.outs.push(out(&bones_engine_messages::game::Event {
                        name: "area.exited",
                        entity: entity_id,
                        data: &serde_json::json!({"name": trigger.name}).to_string(),
                    }));
                }
            }
        }
        if confinement(current) != confined {
            moved.outs.push(bounds_out(confinement(current)));
        }
        let touched: Vec<_> = current
            .entities
            .iter()
            .filter(|(_, placed)| placed.entity_id != entity_id)
            .filter_map(|(name, placed)| {
                let pickup = current.area.prefabs[&placed.prefab].pickup.clone()?;
                ((placed.at.0 - x).hypot(placed.at.1 - y) <= pickup.reach).then(|| {
                    (
                        name.clone(),
                        placed.prefab.clone(),
                        placed.entity_id,
                        pickup,
                    )
                })
            })
            .collect();
        for (name, prefab_name, picked_id, pickup) in touched {
            moved.outs.push(out(&Picked {
                name: &name,
                prefab: &prefab_name,
            }));
            moved.outs.push(out(&bones_engine_messages::game::Event {
                name: "area.picked",
                entity: picked_id,
                data: &serde_json::json!({"name": name, "prefab": prefab_name}).to_string(),
            }));
            moved.outs.push(out(&Reward {
                amount: pickup.amount,
                kind: &pickup.kind,
            }));
            if pickup.once {
                new_flags.push(picked_flag(&name));
            }
            moved.outs.extend(self.despawn_named(&name));
        }
        if !new_flags.is_empty() {
            let flags = self.flags.entry(area).or_default();
            for flag in new_flags {
                flags.insert(flag, serde_json::Value::Bool(true));
            }
            self.save_flags();
            moved.outs.extend(self.flags_out());
        }
        moved
    }

    /// Advances spawners by `dt` seconds.
    pub fn tick(&mut self, dt: f32) -> Vec<Out> {
        let Some(mut current) = self.current.take() else {
            return Vec::new();
        };
        let mut outs = Vec::new();
        let names: Vec<String> = current.spawners.keys().cloned().collect();
        for name in names {
            let placed = current.entities[&name].clone();
            let spawner = current.area.prefabs[&placed.prefab]
                .spawner
                .clone()
                .expect("registered spawners have one");
            let living: BTreeSet<String> = current.entities.keys().cloned().collect();
            let state = current.spawners.get_mut(&name).expect("listed");
            state.children.retain(|child| living.contains(child));
            state.clock += dt.max(0.0);
            let exhausted = spawner.total.is_some_and(|total| state.spawned >= total);
            if state.clock < spawner.every
                || state.children.len() as u32 >= spawner.max
                || exhausted
            {
                continue;
            }
            state.clock = 0.0;
            state.spawned += 1;
            current.serial += 1;
            let child = format!("{name}-spawn-{}", current.serial);
            state.children.push(child.clone());
            let actor = current.area.prefabs[&spawner.prefab].actor.clone();
            self.spawn(
                &mut current,
                &child,
                &spawner.prefab,
                placed.at,
                None,
                actor,
                None,
                &mut outs,
            );
        }
        self.current = Some(current);
        outs
    }

    /// Shows a projectile as an entity of the prefab its kind names, if any.
    pub fn projectile(
        &mut self,
        id: u32,
        at: (f32, f32),
        velocity: (f32, f32),
        kind: &str,
    ) -> Vec<Out> {
        let Some(mut current) = self.current.take() else {
            return Vec::new();
        };
        let mut outs = Vec::new();
        if current.area.prefabs.contains_key(kind) {
            let name = format!("shot-{id}");
            if !current.entities.contains_key(&name) {
                self.spawn(
                    &mut current,
                    &name,
                    kind,
                    at,
                    Some([0.0, 0.0]),
                    None,
                    None,
                    &mut outs,
                );
                let entity_id = current.entities[&name].entity_id;
                outs.push(op(EntityOp::SetVelocity {
                    entity_id,
                    vx: velocity.0,
                    vy: velocity.1,
                }));
                current.shots.insert(id, name);
            }
        }
        self.current = Some(current);
        outs
    }

    /// Removes a projectile's entity.
    pub fn projectile_end(&mut self, id: u32) -> Vec<Out> {
        let name = self
            .current
            .as_mut()
            .and_then(|current| current.shots.remove(&id));
        match name {
            Some(name) => self.despawn_named(&name),
            None => Vec::new(),
        }
    }

    /// Plays the current area's sound of this name, if it has one, from
    /// where `entity_id` is when the area placed it.
    pub fn named_sound(&self, name: &str, entity_id: u32) -> Vec<Out> {
        let Some(current) = &self.current else {
            return Vec::new();
        };
        let at = current
            .names
            .get(&entity_id)
            .map(|name| current.entities[name].at);
        current
            .sounds
            .get(name)
            .map(|&id| sound(current, id, at))
            .into_iter()
            .collect()
    }

    /// Shows the sprite the prefab gives an actor state. At `death` the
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
        let mut outs = Vec::new();
        if let Some(name) = prefab.sounds.get(state) {
            outs.push(sound(current, current.sounds[name], Some(placed.at)));
        }
        let sprite = prefab.states.get(state).or(prefab.sprite.as_ref());
        let Some(sprite) = sprite else {
            return outs;
        };
        let (presentation, source) = self.presentation(current, prefab, sprite);
        if state == "death" && prefab.collider != [0.0, 0.0] {
            outs.push(op(EntityOp::RemoveCollider { entity_id }));
        }
        outs.push(op(EntityOp::SetSprite {
            entity_id,
            presentation,
        }));
        push_source(&mut outs, entity_id, source);
        outs
    }

    /// Tells scripts a named entity was defeated and spawns what it drops.
    pub fn defeated(&mut self, entity_id: u32) -> Vec<Out> {
        let Some(mut current) = self.current.take() else {
            return Vec::new();
        };
        let mut outs = Vec::new();
        if let Some(name) = current.names.get(&entity_id).cloned() {
            let placed = current.entities[&name].clone();
            outs.push(out(&AreaDefeated {
                name: &name,
                prefab: &placed.prefab,
            }));
            if let Some(drop) = current.area.prefabs[&placed.prefab].drops.clone() {
                current.serial += 1;
                let child = format!("{name}-drop-{}", current.serial);
                let actor = current.area.prefabs[&drop].actor.clone();
                self.spawn(
                    &mut current,
                    &child,
                    &drop,
                    placed.at,
                    None,
                    actor,
                    None,
                    &mut outs,
                );
            }
        }
        self.current = Some(current);
        outs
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

fn picked_flag(name: &str) -> String {
    format!("picked:{name}")
}

/// What the camera may show now: the last confining region the followed
/// entity is in, else the area's own bounds.
fn confinement(current: &Current) -> Option<[f32; 4]> {
    current
        .area
        .triggers
        .iter()
        .rfind(|trigger| trigger.confine && current.inside.contains(&trigger.name))
        .map(|trigger| {
            let ([x, y], [w, h]) = (trigger.at, trigger.half);
            [x - w, y - h, x + w, y + h]
        })
        .or(current.area.camera.bounds)
}

/// A sound in full, or from its place in an area that sets how far sounds
/// carry.
fn sound(current: &Current, id: u32, at: Option<(f32, f32)>) -> Out {
    let range = current.area.hearing;
    match at {
        Some((x, y)) if range > 0.0 => out(&PlayAt {
            id,
            volume: 1.0,
            x,
            y,
            range,
        }),
        _ => out(&PlaySound { id, volume: 1.0 }),
    }
}

fn bounds_out(bounds: Option<[f32; 4]>) -> Out {
    let [min_x, min_y, max_x, max_y] = bounds.unwrap_or_default();
    op(EntityOp::SetCameraBounds {
        min_x,
        min_y,
        max_x,
        max_y,
    })
}

fn view_out(view: u8, entity_id: u32, [left, top, width, height]: [u32; 4], zoom: f32) -> Out {
    op(EntityOp::SetCameraView {
        view,
        entity_id,
        left,
        top,
        width,
        height,
        zoom,
    })
}

fn trigger_flag(name: &str) -> String {
    format!("trigger:{name}")
}

/// `game-behaviours/obstacles` from the placed fixed bodies with a collider.
fn obstacles_out(current: &Current) -> Out {
    let rects: Vec<[f32; 4]> = current
        .area
        .entities
        .iter()
        .filter_map(|placement| {
            let prefab = &current.area.prefabs[&placement.prefab];
            let [hw, hh] = placement.collider.unwrap_or(prefab.collider);
            (prefab.body == Body::Fixed && hw > 0.0 && hh > 0.0 && prefab.pickup.is_none())
                .then_some([placement.at[0], placement.at[1], hw, hh])
        })
        .collect();
    out(&Obstacles {
        rects: &serde_json::to_string(&rects).expect("numbers serialise"),
    })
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

mod slots;

#[cfg(test)]
mod tests;

/// One sprite read for an area, before it is given its final sprite id.
struct LoadedSprite {
    png: Vec<u8>,
    presentation: SpritePresentation,
    /// Where in a shared sheet it plays; `None` for a whole image or a strip.
    source: Option<Source>,
    /// The sheet image's path, when the image is the whole sheet and other
    /// sprites may share it.
    sheet: Option<String>,
}

fn push_source(outs: &mut Vec<Out>, entity_id: u32, source: Option<Source>) {
    if let Some(source) = source {
        outs.push(op(EntityOp::SetSpriteSource {
            entity_id,
            source_x: source.x,
            source_y: source.y,
            pivot_x: source.pivot.0,
            pivot_y: source.pivot.1,
        }));
    }
}
