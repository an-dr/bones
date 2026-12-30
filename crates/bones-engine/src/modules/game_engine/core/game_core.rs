//! The `GameCore` native module (Docs: Native modules design, ADR-011, ADR-019): a
//! 2D entity/component simulation — ECS, collision, tilemap loading,
//! sprite-animation timing — composed from bought, engine-agnostic crates
//! (`hecs`, `glam`, `tiled`; physics comes from this crate's own
//! `physics::PhysicsBackend`, ADR-021/ADR-022). Renders by turning
//! simulated state into `gfx/*` draw-command batches, same as any other
//! module — no rendering authority of its own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine_messages::audio::SetListener;
use bones_engine_messages::game_core::{
    BodyKind as WireBodyKind, Collision, EntityOp, EntityOpMessage, EntityTransform, LoadTilemap,
    PhysicsWorlds, Shape as WireShape,
};
use bones_engine_messages::gfx::{Clear, DrawRect, DrawSprite, DrawTriangle, LoadSprite, SetView};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};
use glam::Vec2;

use crate::modules::game_engine::components::{
    ColliderSnapshot, ComponentService, ComponentStore, QueryService, QueryShape, WorldQuery,
};
use crate::modules::game_engine::core::camera::Camera;
use crate::modules::game_engine::core::collision_filter::CollisionFilter;
use crate::modules::game_engine::core::graphics::{
    Offset, Scale, SpriteAnimation, SpriteTint, SquareColor, Transform,
};
use crate::modules::game_engine::core::parent_link::ParentLink;
use crate::modules::game_engine::core::physics::{
    self, BodyHandle, Collider, ColliderHandle, PhysicsBackend, PhysicsWorldKind, Rapier2dBackend,
    RetroBackend, Shape, WorldBody,
};
use crate::modules::game_engine::core::tiles::{
    load_collision_rects, load_tile_draws, map_pixel_size, CollisionRect, TileDraw,
};
use crate::modules::game_engine::core::view::View;

/// The `gfx/*` layer game-core draws its entities on.
const ENTITY_LAYER: u8 = 1;

/// The `gfx/*` layer `load_tilemap`'s own `"Ground"` tile draws publish
/// on — deliberately `0`, one below `ENTITY_LAYER`, so the ground always
/// renders underneath every entity regardless of publish order (both
/// come from this same module, same tick, so publish order alone
/// wouldn't otherwise guarantee it). This is also the layer number a
/// caller with its *own* background content (no `"Ground"` layer, or a
/// caller not using `load_tilemap` at all) should use, for the same
/// reason.
const BACKGROUND_LAYER: u8 = 0;

/// Fixed color for every collider `load_tilemap` creates — visually
/// distinct from `EntityOp::Spawn`'s caller-chosen `square_color`, so a
/// tilemap wall reads differently from a spawned obstacle. Discovered as a
/// real need, not speculative: an invisible tilemap collider reads as a
/// bug ("invisible wall") rather than an intentional obstacle.
const TILEMAP_COLLIDER_COLOR: (u8, u8, u8, u8) = (90, 90, 100, 255);

/// Below this squared linear speed, an entity counts as "at rest" for
/// sprite-animation gating — guards against floating-point residue (a
/// stopped body's velocity settles near, not exactly, zero) rather than
/// requiring an exact `0.0`.
const MOVING_SPEED_THRESHOLD_SQUARED: f32 = 0.01;

/// Color for `EntityOp::SetDebugHitboxes`'s outline — distinct from every
/// other color this module draws (sprite tint, obstacle/tilemap
/// `square_color`), so it reads unambiguously as a debug overlay.
const DEBUG_HITBOX_COLOR: (u8, u8, u8, u8) = (255, 255, 0, 255);

/// The `game-core` module: entities, collision, tilemaps, and sprite
/// animation (ADR-019), driven by `game-core/*` messages.
pub struct GameCore {
    world: hecs::World,
    components: ComponentService,
    queries: QueryService,
    tile_colliders: Vec<CollisionRect>,
    tile_entities: Vec<hecs::Entity>,
    parents: HashMap<u32, ParentLink>,
    rapier2d: Rapier2dBackend,
    retro: RetroBackend,
    bus: Option<Bus>,
    // Maps the caller's own `EntityOp`-carried `entity_id` to the
    // `hecs::Entity` it became — the caller's addressing scheme never sees
    // a raw `hecs::Entity`, which is this module's own internal handle.
    entities: HashMap<u32, hecs::Entity>,
    // The inverse of `entities`, restricted to `EntityOp::Spawn`-created
    // colliders (tilemap colliders never appear here) — lets a
    // `PhysicsBackend` collision event's `(world, ColliderHandle)` pair
    // translate back into the caller-assigned `entity_id` pair a
    // `game-core/collision` event names. Keyed by world too: each backend
    // instance mints its own `ColliderHandle`s independently, so the same
    // numeric handle can exist in both worlds at once, naming two
    // different entities (or the same one, in the multi-world case).
    entity_ids_by_collider: HashMap<(PhysicsWorldKind, ColliderHandle), u32>,
    // Global toggle for `EntityOp::SetDebugHitboxes` — not per-entity, so
    // it lives here rather than as a component.
    debug_hitboxes: bool,
    // Global toggle for `EntityOp::SetPaused` — see `tick`'s early return.
    paused: bool,
    // Resolved once per `load_tilemap` call (not re-parsed every tick) and
    // replayed as `gfx::DrawSprite` every `publish_gfx` — the same
    // "publish every tick regardless" contract every other `gfx/*` output
    // here follows, just sourced from a one-time parse instead of live
    // simulation state, since a loaded tilemap's ground never changes.
    // Replaced wholesale by a later `load_tilemap` call, the same
    // replace-on-reload semantics collision rects already have.
    tile_draws: Vec<TileDraw>,
    // The loaded tilemap's total pixel extent, for `camera_position`'s
    // clamp — `None` before any `load_tilemap` call, or if the `.tmx`
    // couldn't be parsed, in which case a camera-follow centers on its
    // target unclamped rather than pinning to `(0, 0)`.
    level_size_px: Option<(f32, f32)>,
    camera: Camera,
    /// The part of the screen the main camera draws, when not all of it.
    main_rect: Option<[u32; 4]>,
    views: BTreeMap<u8, View>,
    /// Entities spawned with a fixed body.
    fixed: HashSet<u32>,
}

/// A sprite's scale factors and drawing offset.
type Adjustment = ((f32, f32), (f32, f32));

impl GameCore {
    /// An empty world.
    pub fn new() -> Self {
        let mut components = ComponentStore::default();
        components
            .register::<CollisionFilter>("collision")
            .expect("collision is registered once");
        components
            .register::<ParentLink>("parent")
            .expect("parent is registered once");
        components
            .register::<Scale>("scale")
            .expect("scale is registered once");
        components
            .register::<Offset>("offset")
            .expect("offset is registered once");
        Self {
            world: hecs::World::new(),
            components: Arc::new(RwLock::new(components)),
            queries: Arc::new(RwLock::new(WorldQuery::default())),
            tile_colliders: Vec::new(),
            tile_entities: Vec::new(),
            parents: HashMap::new(),
            rapier2d: Rapier2dBackend::new(),
            retro: RetroBackend::new(),
            bus: None,
            entities: HashMap::new(),
            entity_ids_by_collider: HashMap::new(),
            debug_hitboxes: false,
            tile_draws: Vec::new(),
            level_size_px: None,
            camera: Camera::new(),
            main_rect: None,
            views: BTreeMap::new(),
            fixed: HashSet::new(),
            paused: false,
        }
    }

    /// Queries named components attached to the current session.
    pub fn components(&self) -> RwLockReadGuard<'_, ComponentStore> {
        self.components
            .read()
            .expect("component store lock poisoned")
    }

    /// Returns the shared service used by other native modules.
    pub fn component_service(&self) -> ComponentService {
        self.components.clone()
    }

    /// Returns the shared read-only world query snapshot.
    pub fn query_service(&self) -> QueryService {
        self.queries.clone()
    }

    /// Registers or updates named components.
    pub fn components_mut(&mut self) -> RwLockWriteGuard<'_, ComponentStore> {
        self.components
            .write()
            .expect("component store lock poisoned")
    }

    fn backend_mut(&mut self, world: PhysicsWorldKind) -> &mut dyn PhysicsBackend {
        match world {
            PhysicsWorldKind::Rapier2d => &mut self.rapier2d,
            PhysicsWorldKind::Retro => &mut self.retro,
        }
    }

    fn backend(&self, world: PhysicsWorldKind) -> &dyn PhysicsBackend {
        match world {
            PhysicsWorldKind::Rapier2d => &self.rapier2d,
            PhysicsWorldKind::Retro => &self.retro,
        }
    }

    fn publish<M: EncodeMessage>(&self, message: M) {
        let Some(bus) = &self.bus else {
            return;
        };
        bus.publish_message("game-core", &message);
    }

    fn apply_entity_op(&mut self, op: EntityOp) {
        match op {
            EntityOp::Spawn {
                entity_id,
                x,
                y,
                sprite,
                square_color,
                shape,
                collider_half_w,
                collider_half_h,
                body_kind,
                worlds,
            } => self.spawn_entity(
                entity_id,
                x,
                y,
                sprite,
                square_color,
                shape,
                collider_half_w,
                collider_half_h,
                body_kind,
                worlds,
            ),
            EntityOp::SetVelocity { entity_id, vx, vy } => self.set_velocity(entity_id, vx, vy),
            EntityOp::Despawn { entity_id } => self.despawn(entity_id),
            EntityOp::SetColor { entity_id, color } => self.set_color(entity_id, color),
            EntityOp::SetDebugHitboxes { enabled } => self.debug_hitboxes = enabled,
            EntityOp::SetPaused { paused } => self.paused = paused,
            EntityOp::SetCameraFollow {
                entity_id,
                viewport_w,
                viewport_h,
                zoom,
            } => self
                .camera
                .set_follow(entity_id, viewport_w, viewport_h, zoom),
            EntityOp::SetSprite {
                entity_id,
                presentation,
            } => self.set_sprite(entity_id, presentation),
            EntityOp::SetSpriteTint { entity_id, tint } => self.set_sprite_tint(entity_id, tint),
            EntityOp::SetSpriteSource {
                entity_id,
                source_x,
                source_y,
                pivot_x,
                pivot_y,
            } => self.set_sprite_source(entity_id, (source_x, source_y), (pivot_x, pivot_y)),
            EntityOp::ShakeCamera {
                amplitude,
                duration,
            } => self.camera.shake(amplitude, duration),
            EntityOp::SetCameraSmoothing { responsiveness } => {
                self.camera.set_responsiveness(responsiveness)
            }
            EntityOp::Reset => self.reset_session(),
            EntityOp::ClearTilemap => self.clear_tilemap(),
            EntityOp::RemoveCollider { entity_id } => self.remove_collider(entity_id),
            EntityOp::SetPosition { entity_id, x, y } => self.set_position(entity_id, x, y),
            EntityOp::SetCameraZoom { zoom } => self.camera.set_zoom(zoom),
            EntityOp::SetCameraBounds {
                min_x,
                min_y,
                max_x,
                max_y,
            } => self
                .camera
                .set_bounds(Vec2::new(min_x, min_y), Vec2::new(max_x, max_y)),
            EntityOp::SetCameraLookAhead { distance } => self.camera.set_look_ahead(distance),
            EntityOp::SetCameraView {
                view,
                entity_id,
                left,
                top,
                width,
                height,
                zoom,
            } => self.set_view(view, entity_id, [left, top, width, height], zoom),
            EntityOp::SetComponent {
                entity_id,
                name,
                json,
            } => {
                if !self.entities.contains_key(&entity_id) {
                    eprintln!("game-core: cannot set component `{name}`: entity {entity_id} does not exist");
                } else {
                    let result = serde_json::from_str::<serde_json::Value>(&json)
                        .map_err(|error| error.to_string())
                        .and_then(|value| {
                            if name == "parent" {
                                let link: ParentLink = serde_json::from_value(value.clone())
                                    .map_err(|error| error.to_string())?;
                                self.validate_parent(entity_id, link)?;
                            }
                            self.components_mut().set(entity_id, &name, value)
                        });
                    if let Err(error) = result {
                        eprintln!("game-core: cannot set component `{name}` on entity {entity_id}: {error}");
                    } else if name == "collision" {
                        let filter = self
                            .components()
                            .get_typed::<CollisionFilter>(entity_id, &name)
                            .copied();
                        if let Some(filter) = filter {
                            self.set_collision_filter(entity_id, filter);
                        }
                    } else if name == "parent" {
                        let parent = self
                            .components()
                            .get_typed::<ParentLink>(entity_id, &name)
                            .copied();
                        if let Some(parent) = parent {
                            self.parents.insert(entity_id, parent);
                            self.sync_children();
                        }
                    }
                }
            }
            EntityOp::RemoveComponent { entity_id, name } => {
                self.components_mut().remove(entity_id, &name);
                if name == "collision" {
                    self.set_collision_filter(entity_id, CollisionFilter::default());
                }
                if name == "parent" {
                    self.parents.remove(&entity_id);
                }
            }
            _ => eprintln!("game-core: ignored an operation it does not know"),
        }
    }

    /// Places the main camera (view `0`) or adds, moves, or removes
    /// another one.
    fn set_view(&mut self, view: u8, entity_id: u32, rect: [u32; 4], zoom: f32) {
        let present = rect[2] > 0 && rect[3] > 0;
        if view == 0 {
            if self.main_rect.is_some() && !present {
                self.remove_view(0);
            }
            self.main_rect = present.then_some(rect);
        } else if present {
            let mut camera = Camera::new();
            camera.set_follow(entity_id, rect[2] as f32, rect[3] as f32, 1.0);
            camera.set_zoom(zoom);
            self.views.insert(view, View { camera, rect });
        } else if self.views.remove(&view).is_some() {
            self.remove_view(view);
        }
    }

    /// Tells the renderer a view is gone: it keeps the last it heard.
    fn remove_view(&self, view: u8) {
        self.publish(SetView {
            view,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            camera_x: 0.0,
            camera_y: 0.0,
            zoom: 1.0,
        });
    }

    fn publish_views(&self) {
        let main = self.main_rect.map(|rect| (0, rect, &self.camera));
        let others = self
            .views
            .iter()
            .map(|(&id, view)| (id, view.rect, &view.camera));
        for (view, [x, y, w, h], camera) in main.into_iter().chain(others) {
            let (position, zoom) = camera.view();
            self.publish(SetView {
                view,
                x,
                y,
                w,
                h,
                camera_x: position.x,
                camera_y: position.y,
                zoom,
            });
        }
    }

    /// Restores session state without disconnecting the module from its bus.
    fn reset_session(&mut self) {
        if self.main_rect.is_some() {
            self.remove_view(0);
        }
        for &view in self.views.keys() {
            self.remove_view(view);
        }
        let bus = self.bus.take();
        self.components_mut().clear();
        let components = self.components.clone();
        let queries = self.queries.clone();
        *self = Self::new();
        self.bus = bus;
        self.components = components;
        self.queries = queries;
        self.refresh_queries();
    }

    /// A no-op if `entity_id` names no entity, or one with no
    /// `SquareColor` — a sprite entity has none to overwrite.
    fn set_color(&mut self, entity_id: u32, color: (u8, u8, u8, u8)) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        if let Ok(mut square_color) = self.world.get::<&mut SquareColor>(entity) {
            square_color.0 = color;
        }
    }

    /// A no-op if `entity_id` names no entity, or one with no sprite.
    fn set_sprite_source(&mut self, entity_id: u32, origin: (u32, u32), pivot: (f32, f32)) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        if let Ok(mut animation) = self.world.get::<&mut SpriteAnimation>(entity) {
            animation.origin = origin;
            animation.pivot = (pivot.0.is_finite() && pivot.1.is_finite()).then_some(pivot);
        }
    }

    /// A no-op if `entity_id` names no entity, or one with no sprite.
    fn set_sprite_tint(&mut self, entity_id: u32, tint: (u8, u8, u8, u8)) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        if let Ok(mut sprite_tint) = self.world.get::<&mut SpriteTint>(entity) {
            sprite_tint.0 = tint;
        }
    }

    fn set_sprite(
        &mut self,
        entity_id: u32,
        presentation: bones_engine_messages::game_core::SpritePresentation,
    ) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        let animation = SpriteAnimation::from_presentation(presentation);
        if let Ok(mut current) = self.world.get::<&mut SpriteAnimation>(entity) {
            *current = animation;
            return;
        }
        if self.world.insert_one(entity, animation).is_ok() {
            let _ = self.world.remove_one::<SquareColor>(entity);
            let _ = self.world.insert_one(entity, SpriteTint::default());
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_entity(
        &mut self,
        entity_id: u32,
        x: f32,
        y: f32,
        sprite: Option<bones_engine_messages::game_core::Sprite>,
        square_color: (u8, u8, u8, u8),
        shape: WireShape,
        collider_half_w: f32,
        collider_half_h: f32,
        body_kind: WireBodyKind,
        worlds: PhysicsWorlds,
    ) {
        // Replaces any entity already spawned under this id — the same
        // replace-on-republish semantics `gfx::DrawSprite` batches use.
        self.despawn(entity_id);
        if matches!(body_kind, WireBodyKind::Fixed) {
            self.fixed.insert(entity_id);
        }

        let transform = Transform { x, y };
        let animation = sprite.map(|sprite| {
            SpriteAnimation::new(
                sprite.sprite_id,
                sprite.frame_w,
                sprite.frame_h,
                sprite.frame_count,
                sprite.frame_duration,
            )
        });

        let mut builder = hecs::EntityBuilder::new();
        builder.add(transform);
        match animation {
            Some(animation) => {
                builder.add(animation);
                builder.add(SpriteTint::default());
            }
            None => {
                builder.add(SquareColor(square_color));
            }
        }

        if collider_half_w > 0.0 && collider_half_h > 0.0 {
            let kind = match body_kind {
                WireBodyKind::Dynamic => physics::BodyKind::Dynamic,
                WireBodyKind::Kinematic => physics::BodyKind::Kinematic,
                WireBodyKind::Frictionless => physics::BodyKind::Frictionless,
                WireBodyKind::Fixed => physics::BodyKind::Fixed,
                _ => return eprintln!("game-core: entity {entity_id} has an unknown body kind"),
            };
            let physics_shape = match shape {
                WireShape::Rect => Shape::Rect,
                WireShape::Triangle => Shape::Triangle,
                _ => return eprintln!("game-core: entity {entity_id} has an unknown shape"),
            };
            let mut bodies = Vec::new();
            for world in [
                (PhysicsWorldKind::Rapier2d, worlds.rapier2d),
                (PhysicsWorldKind::Retro, worlds.retro),
            ]
            .into_iter()
            .filter_map(|(world, present)| present.then_some(world))
            {
                let (body, collider) = self.backend_mut(world).spawn_shaped_body(
                    Vec2::new(x, y),
                    Vec2::new(collider_half_w, collider_half_h),
                    physics_shape,
                    kind,
                );
                self.entity_ids_by_collider
                    .insert((world, collider), entity_id);
                bodies.push(WorldBody {
                    world,
                    body,
                    collider,
                });
            }
            if !bodies.is_empty() {
                builder.add(Collider {
                    bodies,
                    half_w: collider_half_w,
                    half_h: collider_half_h,
                    shape: physics_shape,
                });
            }
        }

        let entity = self.world.spawn(builder.build());
        self.entities.insert(entity_id, entity);
    }

    /// A no-op if `entity_id` names no entity, or one with no collider —
    /// a purely visual entity has no physics body to set velocity on. Sets
    /// velocity in every world the entity is registered in, not just its
    /// primary one — a lower-priority world's copy still needs to move so
    /// its own same-world collisions stay meaningful, even though its
    /// position is overwritten by the priority snap each tick regardless.
    fn set_velocity(&mut self, entity_id: u32, vx: f32, vy: f32) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        let Ok(collider) = self.world.get::<&Collider>(entity) else {
            return;
        };
        let bodies = collider.bodies.clone();
        drop(collider);
        for world_body in bodies {
            self.backend_mut(world_body.world)
                .set_velocity(world_body.body, Vec2::new(vx, vy));
        }
    }

    /// Teleports an entity; a no-op for an unknown one or a position that
    /// is not a number.
    fn set_position(&mut self, entity_id: u32, x: f32, y: f32) {
        if !(x.is_finite() && y.is_finite()) {
            return;
        }
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        if let Ok(mut transform) = self.world.get::<&mut Transform>(entity) {
            transform.x = x;
            transform.y = y;
        }
        let bodies = self
            .world
            .get::<&Collider>(entity)
            .map(|collider| collider.bodies.clone())
            .unwrap_or_default();
        for body in bodies {
            let backend = self.backend_mut(body.world);
            let velocity = backend.velocity(body.body).unwrap_or(Vec2::ZERO);
            backend.set_body_state(body.body, Vec2::new(x, y), velocity);
        }
    }

    /// How the `scale` and `offset` components change each sprite's drawing.
    fn sprite_adjustments(&self) -> HashMap<hecs::Entity, Adjustment> {
        let store = self.components();
        let mut adjusted = HashMap::new();
        let ids = store
            .entities_with("scale")
            .chain(store.entities_with("offset"));
        for id in ids {
            let Some(&entity) = self.entities.get(&id) else {
                continue;
            };
            let scale = store
                .get_typed::<Scale>(id, "scale")
                .map_or((1.0, 1.0), |scale| scale.factors());
            let offset = store
                .get_typed::<Offset>(id, "offset")
                .map_or((0.0, 0.0), |offset| offset.world());
            adjusted.insert(entity, (scale, offset));
        }
        adjusted
    }

    fn set_collision_filter(&mut self, entity_id: u32, filter: CollisionFilter) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        let Ok(collider) = self.world.get::<&Collider>(entity) else {
            return;
        };
        let bodies = collider.bodies.clone();
        drop(collider);
        for body in bodies {
            self.backend_mut(body.world).set_collision_filter(
                body.collider,
                filter.layer,
                filter.mask,
            );
        }
    }

    /// Takes an entity out of both physics worlds, keeping everything else.
    fn remove_collider(&mut self, entity_id: u32) {
        let Some(&entity) = self.entities.get(&entity_id) else {
            return;
        };
        let Ok(collider) = self.world.remove_one::<Collider>(entity) else {
            return;
        };
        for body in collider.bodies {
            self.entity_ids_by_collider
                .remove(&(body.world, body.collider));
            self.backend_mut(body.world).remove_body(body.body);
        }
    }

    fn validate_parent(&self, child: u32, link: ParentLink) -> Result<(), String> {
        if !self.entities.contains_key(&link.entity) {
            return Err(format!("parent {} does not exist", link.entity));
        }
        if !link.offset.iter().all(|value| value.is_finite()) {
            return Err("parent offset must be finite".into());
        }
        let mut current = link.entity;
        loop {
            if current == child {
                return Err("parent link would form a cycle".into());
            }
            match self.parents.get(&current) {
                Some(parent) => current = parent.entity,
                None => break,
            }
        }
        Ok(())
    }

    fn sync_children(&mut self) {
        if self.parents.is_empty() {
            return;
        }
        let mut states: HashMap<u32, (Vec2, Vec2)> = HashMap::new();
        for (&id, &entity) in &self.entities {
            let Ok(transform) = self.world.get::<&Transform>(entity) else {
                continue;
            };
            let velocity = self
                .world
                .get::<&Collider>(entity)
                .ok()
                .and_then(|collider| {
                    let primary = collider.primary();
                    self.backend(primary.world).velocity(primary.body)
                })
                .unwrap_or(Vec2::ZERO);
            states.insert(id, (Vec2::new(transform.x, transform.y), velocity));
        }
        fn resolve(
            id: u32,
            states: &HashMap<u32, (Vec2, Vec2)>,
            parents: &HashMap<u32, ParentLink>,
            done: &mut HashMap<u32, (Vec2, Vec2)>,
        ) -> Option<(Vec2, Vec2)> {
            if let Some(state) = done.get(&id) {
                return Some(*state);
            }
            let state = if let Some(link) = parents.get(&id) {
                let (at, velocity) = resolve(link.entity, states, parents, done)?;
                (at + Vec2::new(link.offset[0], link.offset[1]), velocity)
            } else {
                *states.get(&id)?
            };
            done.insert(id, state);
            Some(state)
        }
        let mut resolved = HashMap::new();
        let updates: Vec<_> = self
            .parents
            .keys()
            .filter_map(|&id| {
                resolve(id, &states, &self.parents, &mut resolved).map(|state| (id, state))
            })
            .collect();
        for (id, (position, velocity)) in updates {
            let Some(&entity) = self.entities.get(&id) else {
                continue;
            };
            if let Ok(mut transform) = self.world.get::<&mut Transform>(entity) {
                transform.x = position.x;
                transform.y = position.y;
            }
            let bodies = self
                .world
                .get::<&Collider>(entity)
                .map(|collider| collider.bodies.clone())
                .unwrap_or_default();
            for body in bodies {
                self.backend_mut(body.world)
                    .set_body_state(body.body, position, velocity);
            }
        }
    }

    /// A no-op if `entity_id` names no entity — despawning twice, or an id
    /// never spawned, is not an error.
    fn despawn(&mut self, entity_id: u32) {
        self.fixed.remove(&entity_id);
        self.parents.remove(&entity_id);
        let detached: Vec<_> = self
            .parents
            .iter()
            .filter_map(|(&child, parent)| (parent.entity == entity_id).then_some(child))
            .collect();
        for child in detached {
            self.parents.remove(&child);
            self.components_mut().remove(child, "parent");
        }
        self.components_mut().remove_entity(entity_id);
        let Some(entity) = self.entities.remove(&entity_id) else {
            return;
        };
        let bodies = self
            .world
            .get::<&Collider>(entity)
            .map(|collider| collider.bodies.clone())
            .unwrap_or_default();
        for world_body in bodies {
            self.entity_ids_by_collider
                .remove(&(world_body.world, world_body.collider));
            self.backend_mut(world_body.world)
                .remove_body(world_body.body);
        }
        let _ = self.world.despawn(entity);
    }

    /// Ignores an unparseable map rather than failing the module — a
    /// malformed asset from a WASM extension is that extension's mistake,
    /// not a reason to take down the whole simulation. Each collision rect
    /// becomes an ordinary square entity (`Transform` + `SquareColor` +
    /// `Collider`, fixed rather than dynamic) — not a raw physics body with
    /// no ECS presence — so `publish_gfx`'s existing square-drawing query
    /// renders it for free instead of it being an invisible wall.
    ///
    /// A `"Ground"` tile layer resolves the same way collision does:
    /// parsed once here (`tiles::load_tile_draws`), cached in
    /// `self.tile_draws`, and replayed as `gfx::DrawSprite` every
    /// `publish_gfx` tick rather than re-parsed. Each `TilesetImage` the
    /// caller supplied gets one `gfx::LoadSprite` registered under its own
    /// `sprite_id`; a `.tmx` tileset with no matching image name is parsed
    /// (so its tiles don't break the rest of the layer) but never drawn.
    fn load_tilemap(&mut self, load: LoadTilemap) {
        let Ok(rects) = load_collision_rects(load.tmx_bytes) else {
            return;
        };
        self.clear_tilemap();
        self.tile_colliders.extend(rects.iter().copied());
        for rect in rects {
            let (body, collider) = self.rapier2d.spawn_body(
                Vec2::new(rect.x, rect.y),
                Vec2::new(rect.half_w, rect.half_h),
                physics::BodyKind::Fixed,
            );
            let entity = self.world.spawn((
                Transform {
                    x: rect.x,
                    y: rect.y,
                },
                SquareColor(TILEMAP_COLLIDER_COLOR),
                Collider {
                    bodies: vec![WorldBody {
                        world: PhysicsWorldKind::Rapier2d,
                        body,
                        collider,
                    }],
                    half_w: rect.half_w,
                    half_h: rect.half_h,
                    shape: Shape::Rect,
                },
            ));
            self.tile_entities.push(entity);
        }

        for image in &load.tileset_images {
            self.publish(LoadSprite {
                id: image.sprite_id,
                png_bytes: image.png_bytes,
            });
        }
        let sprite_id_for_tileset = |name: &str| {
            load.tileset_images
                .iter()
                .find(|image| image.name == name)
                .map(|image| image.sprite_id)
        };
        if let Ok(draws) = load_tile_draws(load.tmx_bytes, sprite_id_for_tileset) {
            self.tile_draws = draws;
        }
        self.level_size_px = map_pixel_size(load.tmx_bytes);
        self.refresh_queries();
    }

    fn clear_tilemap(&mut self) {
        for entity in std::mem::take(&mut self.tile_entities) {
            let bodies = self
                .world
                .get::<&Collider>(entity)
                .map(|collider| collider.bodies.clone())
                .unwrap_or_default();
            for body in bodies {
                self.backend_mut(body.world).remove_body(body.body);
            }
            let _ = self.world.despawn(entity);
        }
        self.tile_colliders.clear();
        self.tile_draws.clear();
        self.level_size_px = None;
    }

    /// Runs one simulation step, then publishes the resulting frame. While
    /// `paused` (`EntityOp::SetPaused`), neither physics world steps, nothing
    /// settles or keeps drifting under residual velocity, and no
    /// `game-core/collision` can fire. Frozen transform snapshots and gfx
    /// still publish so observers and the visible frame retain the exact
    /// last-unpaused state.
    fn tick(&mut self, dt: f32) {
        if self.paused {
            self.advance_camera(dt);
            self.publish_entity_transforms();
            self.publish_gfx();
            return;
        }
        self.sync_children();
        self.rapier2d.step(dt);
        self.retro.step(dt);
        self.clamp_velocities_against_contacts();
        self.resolve_multi_world_positions();

        // Animation only advances while actually moving — an entity with
        // no collider (nothing driving it) or one at rest freezes on its
        // current frame instead of animating in place. Reads the primary
        // world's velocity: after `resolve_multi_world_positions`, every
        // world an entity is in was snapped to the same velocity anyway
        // (single-world entities have exactly one to read regardless).
        // Collected into a plain map first (rather than read inline inside
        // `query_mut`) since `self.backend` needs to borrow all of `self`
        // while `query_mut` already holds `self.world` mutably borrowed.
        let moving: HashMap<hecs::Entity, bool> = self
            .world
            .query::<Option<&Collider>>()
            .iter()
            .map(|(entity, collider)| {
                let moving = collider
                    .and_then(|collider| {
                        let primary = collider.primary();
                        self.backend(primary.world).velocity(primary.body)
                    })
                    .is_some_and(|velocity| {
                        velocity.length_squared() > MOVING_SPEED_THRESHOLD_SQUARED
                    });
                (entity, moving)
            })
            .collect();
        for (entity, animation) in self.world.query_mut::<&mut SpriteAnimation>() {
            if animation.advance_while_stopped || moving.get(&entity).copied().unwrap_or(false) {
                animation.advance(dt);
            }
        }

        let translations: HashMap<hecs::Entity, Vec2> = self
            .world
            .query::<&Collider>()
            .iter()
            .filter_map(|(entity, collider)| {
                let primary = collider.primary();
                let translation = self.backend(primary.world).body_translation(primary.body)?;
                Some((entity, translation))
            })
            .collect();
        for (entity, transform) in self.world.query_mut::<&mut Transform>() {
            if let Some(translation) = translations.get(&entity) {
                transform.x = translation.x;
                transform.y = translation.y;
            }
        }

        self.sync_children();

        self.advance_camera(dt);
        self.refresh_queries();
        self.publish_entity_transforms();
        self.publish_collisions();
        self.publish_gfx();
    }

    fn refresh_queries(&self) {
        let components = self.components();
        let mut centers = Vec::new();
        let mut bodies = Vec::new();
        for (&id, &entity) in &self.entities {
            let Ok(transform) = self.world.get::<&Transform>(entity) else {
                continue;
            };
            let position = (transform.x, transform.y);
            centers.push((id, position));
            if let Ok(collider) = self.world.get::<&Collider>(entity) {
                let primary = collider.primary();
                let velocity = self
                    .backend(primary.world)
                    .velocity(primary.body)
                    .unwrap_or(Vec2::ZERO);
                let layer = components
                    .get_typed::<CollisionFilter>(id, "collision")
                    .map_or(1, |filter| filter.layer);
                // The retro world collides everything as a box; a fixed
                // triangle is still one to characters and rays.
                let solid = self.fixed.contains(&id);
                let boxed = primary.world == PhysicsWorldKind::Retro && !solid;
                let shape = if boxed || collider.shape == Shape::Rect {
                    QueryShape::Rect
                } else {
                    QueryShape::Triangle
                };
                bodies.push(ColliderSnapshot {
                    entity: Some(id),
                    position,
                    half: (collider.half_w, collider.half_h),
                    velocity: (velocity.x, velocity.y),
                    shape,
                    layer,
                    solid,
                });
            }
        }
        for rect in &self.tile_colliders {
            bodies.push(ColliderSnapshot {
                entity: None,
                position: (rect.x, rect.y),
                half: (rect.half_w, rect.half_h),
                velocity: (0.0, 0.0),
                shape: QueryShape::Rect,
                layer: 1,
                solid: true,
            });
        }
        bodies.sort_by_key(|body| body.entity);
        centers.sort_by_key(|(id, _)| *id);
        self.queries
            .write()
            .expect("query lock poisoned")
            .replace(bodies, centers);
    }

    /// Publishes one deterministic snapshot for every entity created through
    /// `EntityOp::Spawn`; tilemap-internal entities have no caller id.
    fn publish_entity_transforms(&self) {
        let mut snapshots = self
            .entities
            .iter()
            .filter_map(|(&entity_id, &entity)| {
                let transform = self.world.get::<&Transform>(entity).ok()?;
                Some(EntityTransform {
                    entity_id,
                    x: transform.x,
                    y: transform.y,
                })
            })
            .collect::<Vec<_>>();
        snapshots.sort_unstable_by_key(|snapshot| snapshot.entity_id);
        for snapshot in snapshots {
            self.publish(snapshot);
        }
    }

    /// For every entity registered in more than one physics world
    /// (ADR-021), reads its authoritative position/velocity from the
    /// highest-priority world it's in (`PhysicsWorldKind::PRIORITY`) and
    /// snaps every other world's copy of that same entity to match, so no
    /// world's simulation of a shared entity drifts from what's actually
    /// drawn. A single-world entity is untouched — nothing to resolve.
    fn resolve_multi_world_positions(&mut self) {
        let snaps: Vec<(PhysicsWorldKind, BodyHandle, Vec2, Vec2)> = self
            .world
            .query::<&Collider>()
            .iter()
            .filter(|(_, collider)| collider.bodies.len() > 1)
            .filter_map(|(_, collider)| {
                let primary = collider.primary();
                let position = self.backend(primary.world).body_translation(primary.body)?;
                let velocity = self
                    .backend(primary.world)
                    .velocity(primary.body)
                    .unwrap_or(Vec2::ZERO);
                Some(
                    collider
                        .bodies
                        .iter()
                        .filter(|wb| wb.world != primary.world)
                        .map(move |wb| (wb.world, wb.body, position, velocity))
                        .collect::<Vec<_>>(),
                )
            })
            .flatten()
            .collect();
        for (world, body, position, velocity) in snaps {
            self.backend_mut(world)
                .set_body_state(body, position, velocity);
        }
    }

    /// Stops a body's commanded velocity from re-driving it into whatever
    /// it's already touching — the actual mechanism behind visibly
    /// overlapping squares under sustained held input. `EntityOp::SetVelocity`
    /// hard-overwrites a body's linear velocity every tick from held input,
    /// which fights rapier2d's compliant contact solver: the solver's
    /// per-step corrective push competes against the same inward velocity
    /// being re-applied next tick, and can lose. Zeroing the
    /// contact-normal-aligned component of velocity after each step (but
    /// only the inward part, so motion along the surface — sliding along a
    /// wall — is untouched) keeps a held direction from winning that fight.
    ///
    /// `Kinematic` bodies are excluded: they move exactly as commanded by
    /// design (the "platform/mover" contract) and are never pushed, so
    /// there's nothing to clamp.
    fn clamp_velocities_against_contacts(&mut self) {
        let clamped: Vec<(PhysicsWorldKind, BodyHandle, Vec2)> = self
            .world
            .query::<&Collider>()
            .iter()
            .flat_map(|(_, collider)| collider.bodies.iter())
            .filter_map(|world_body| {
                let backend = self.backend(world_body.world);
                if backend.is_kinematic(world_body.body) {
                    return None;
                }
                let velocity = backend.velocity(world_body.body)?;
                if velocity == Vec2::ZERO {
                    return None;
                }
                let mut clamped_velocity = velocity;
                for normal in backend.contact_normals(world_body.collider) {
                    let inward = clamped_velocity.dot(normal);
                    if inward > 0.0 {
                        clamped_velocity -= normal * inward;
                    }
                }
                (clamped_velocity != velocity).then_some((
                    world_body.world,
                    world_body.body,
                    clamped_velocity,
                ))
            })
            .collect();
        for (world, body, velocity) in clamped {
            self.backend_mut(world).set_velocity(body, velocity);
        }
    }

    /// Translates every contact-start this tick's `step` produced, in
    /// every world, into a `game-core/collision` event, by `ColliderHandle`
    /// — worlds never interact directly (ADR-021: two non-overlapping
    /// worlds), so each is drained and resolved independently. A pair
    /// where either side isn't in `entity_ids_by_collider` (a tilemap
    /// collider, or a collider whose entity was already despawned this
    /// tick) is silently skipped rather than published with a missing id.
    /// `CollisionEvent::Started` alone isn't proof of a real touch —
    /// rapier2d uses speculative contacts, so a pair can appear "Started"
    /// while still a hair's width apart (the mechanism behind real-world
    /// phantom "hit" reports with no visible contact). `has_real_contact`
    /// filters those out by checking the actual contact manifold, not just
    /// the event.
    fn publish_collisions(&mut self) {
        for world in PhysicsWorldKind::PRIORITY {
            let starts = self.backend_mut(world).drain_collision_starts();
            for (collider_a, collider_b) in starts {
                if !self.backend(world).has_real_contact(collider_a, collider_b) {
                    continue;
                }
                let entity_id_a = self
                    .entity_ids_by_collider
                    .get(&(world, collider_a))
                    .copied();
                let entity_id_b = self
                    .entity_ids_by_collider
                    .get(&(world, collider_b))
                    .copied();
                if let (Some(entity_id_a), Some(entity_id_b)) = (entity_id_a, entity_id_b) {
                    self.publish(Collision {
                        entity_id_a,
                        entity_id_b,
                    });
                }
            }
        }
    }

    /// Turns every entity's simulated state into a `gfx::DrawSprite` or
    /// `gfx::DrawRect`, plus one `gfx::Clear` and a fixed `gfx::SetCamera`
    /// — game-core has no rendering authority of its own (ADR-019), it
    /// only ever emits `gfx/*` the same as any extension would.
    ///
    /// Named `publish_gfx`, not `render`: `Module::render(&mut self)` is a
    /// distinct frame-phase hook (Docs: Native modules design) this module doesn't
    /// use — game-core draws synchronously from `tick`'s `core/tick`
    /// dispatch (ADR-004), the same as `gfx::Command` handling elsewhere,
    /// not from the `render` phase. A same-named inherent method here
    /// previously shadowed by call-site ambiguity with the trait default;
    /// this name avoids the collision outright rather than relying on
    /// resolution rules.
    fn publish_gfx(&self) {
        // Without this, every previous frame's pixels stay on screen under
        // this frame's draws (the renderer only clears when told to) —
        // discovered as a real visual bug (streaking/smearing), not a
        // hypothetical.
        self.publish(Clear {
            r: 20,
            g: 20,
            b: 20,
            a: 255,
        });
        self.publish(self.camera.build_gfx_command());
        self.publish_views();
        if let Some(centre) = self.camera.centre() {
            self.publish(SetListener {
                x: centre.x,
                y: centre.y,
            });
        }
        // Ground tiles first, on BACKGROUND_LAYER — resolved once by
        // `load_tilemap`, replayed unchanged every tick (see
        // `tile_draws`'s own field doc comment).
        for draw in &self.tile_draws {
            self.publish(DrawSprite {
                id: draw.sprite_id,
                dst_x: draw.dst_x,
                dst_y: draw.dst_y,
                dst_w: draw.size,
                dst_h: draw.size,
                src_x: draw.src_x,
                src_y: draw.src_y,
                src_w: draw.size,
                src_h: draw.size,
                layer: BACKGROUND_LAYER,
                angle: 0.0,
                flip_h: false,
                flip_v: false,
                tint: (255, 255, 255, 255),
            });
        }
        let adjustments = self.sprite_adjustments();
        for (entity, (transform, animation, tint)) in self
            .world
            .query::<(&Transform, &SpriteAnimation, &SpriteTint)>()
            .iter()
        {
            // `Transform` is the entity's center (matching rapier2d's own
            // convention); `DrawSprite::dst_x`/`dst_y` is a top-left corner
            // — without this conversion the visible sprite sits offset from
            // its actual collider, so contact with other colliders looks
            // wrong even though the physics underneath is already correct.
            let (mut dst_x, mut dst_y) = animation.draw_origin(transform.x, transform.y);
            let (mut dst_w, mut dst_h) = (animation.draw_w, animation.draw_h);
            if let Some(&((sx, sy), (ox, oy))) = adjustments.get(&entity) {
                // Scaled around the entity, then moved.
                dst_x = transform.x + (dst_x - transform.x) * sx + ox;
                dst_y = transform.y + (dst_y - transform.y) * sy + oy;
                dst_w = (dst_w as f32 * sx).round() as u32;
                dst_h = (dst_h as f32 * sy).round() as u32;
            }
            self.publish(DrawSprite {
                id: animation.sprite_id,
                dst_x: dst_x as i32,
                dst_y: dst_y as i32,
                dst_w,
                dst_h,
                src_x: animation.current_src_x(),
                src_y: animation.current_src_y(),
                src_w: animation.frame_w,
                src_h: animation.frame_h,
                layer: ENTITY_LAYER,
                angle: 0.0,
                flip_h: animation.flip_h,
                flip_v: animation.flip_v,
                tint: tint.0,
            });
        }
        for (_, (transform, color, collider)) in self
            .world
            .query::<(&Transform, &SquareColor, &Collider)>()
            .iter()
        {
            self.publish_shape(transform, collider, true, color.0);
        }
        if self.debug_hitboxes {
            // Every collider-bearing entity, sprite or square alike — a
            // sprite's drawn frame and a square's fill can each differ
            // slightly from what actually collides, which is exactly what
            // this overlay is for checking. Drawn on `ENTITY_LAYER` after
            // every normal draw above, so the outline lands on top.
            for (_, (transform, collider)) in self.world.query::<(&Transform, &Collider)>().iter() {
                self.publish_shape(transform, collider, false, DEBUG_HITBOX_COLOR);
            }
        }
    }

    /// Resolves each followed entity from ECS and advances its camera.
    fn advance_camera(&mut self, dt: f32) {
        let (entities, world) = (&self.entities, &self.world);
        let centre = |camera: &Camera| {
            camera
                .get_followed_entity_id()
                .and_then(|entity_id| entities.get(&entity_id))
                .and_then(|&entity| world.get::<&Transform>(entity).ok())
                .map(|transform| Vec2::new(transform.x, transform.y))
        };
        let target = centre(&self.camera);
        self.camera.advance(target, self.level_size_px, dt);
        let bounds = self.camera.bounds();
        for view in self.views.values_mut() {
            let target = centre(&view.camera);
            let (min, max) = bounds.unwrap_or_default();
            view.camera.set_bounds(min, max);
            view.camera.advance(target, self.level_size_px, dt);
        }
    }

    /// Publishes one `gfx::DrawRect` or `gfx::DrawTriangle` for `collider`'s
    /// shape at `transform`'s position, `filled` and `color` as given —
    /// shared by `publish_gfx`'s normal per-entity draw and its debug-
    /// hitbox overlay, which differ only in those two parameters.
    fn publish_shape(
        &self,
        transform: &Transform,
        collider: &Collider,
        filled: bool,
        color: (u8, u8, u8, u8),
    ) {
        match collider.shape {
            Shape::Rect => self.publish(DrawRect {
                x: (transform.x - collider.half_w) as i32,
                y: (transform.y - collider.half_h) as i32,
                w: (collider.half_w * 2.0) as u32,
                h: (collider.half_h * 2.0) as u32,
                filled,
                color,
                layer: ENTITY_LAYER,
                screen_space: false,
            }),
            // Matches `Rapier2dBackend::spawn_shaped_body`'s inscribed
            // isoceles triangle: apex centered on top, base along the
            // bottom of the same half-extents box.
            Shape::Triangle => self.publish(DrawTriangle {
                x1: transform.x as i32,
                y1: (transform.y - collider.half_h) as i32,
                x2: (transform.x - collider.half_w) as i32,
                y2: (transform.y + collider.half_h) as i32,
                x3: (transform.x + collider.half_w) as i32,
                y3: (transform.y + collider.half_h) as i32,
                filled,
                color,
                layer: ENTITY_LAYER,
            }),
        }
    }
}

impl Default for GameCore {
    fn default() -> Self {
        Self::new()
    }
}

fn query_pair(value: &serde_json::Value, field: &str) -> Result<(f32, f32), String> {
    let values = value
        .get(field)
        .and_then(|v| v.as_array())
        .filter(|v| v.len() == 2)
        .ok_or_else(|| format!("{field} must have two numbers"))?;
    let read = |v: &serde_json::Value| {
        v.as_f64()
            .map(|n| n as f32)
            .filter(|n| n.is_finite())
            .ok_or_else(|| format!("{field} must have two finite numbers"))
    };
    Ok((read(&values[0])?, read(&values[1])?))
}

fn query_radius(value: &serde_json::Value) -> Result<f32, String> {
    value
        .get("radius")
        .and_then(|v| v.as_f64())
        .map(|n| n as f32)
        .filter(|n| n.is_finite() && *n >= 0.0)
        .ok_or_else(|| "radius must be a nonnegative finite number".into())
}

fn world_query(
    world: &WorldQuery,
    name: &str,
    params: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let mask = match params.get("mask") {
        None => u32::MAX,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("mask must be a u32")?,
    };
    Ok(match name {
        "raycast" => serde_json::json!(world.raycast(
            query_pair(params, "from")?,
            query_pair(params, "to")?,
            mask
        )),
        "overlap_rect" => {
            let half = query_pair(params, "half")?;
            if half.0 < 0.0 || half.1 < 0.0 {
                return Err("half extents must be nonnegative".into());
            }
            serde_json::json!(world.overlap_rect(query_pair(params, "center")?, half, mask))
        }
        "overlap_circle" => serde_json::json!(world.overlap_circle(
            query_pair(params, "center")?,
            query_radius(params)?,
            mask
        )),
        "entities_in_radius" => serde_json::json!(
            world.entities_in_radius(query_pair(params, "center")?, query_radius(params)?)
        ),
        _ => return Err("unknown query".into()),
    })
}

impl Handler for GameCore {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == Tick::TOPIC {
            if let Ok(tick) = Tick::decode(&envelope.payload) {
                self.tick(tick.dt);
            }
            return;
        }
        if envelope.topic == EntityOpMessage::TOPIC {
            if let Ok(EntityOpMessage(op)) = EntityOpMessage::decode(&envelope.payload) {
                let refresh = matches!(
                    &op,
                    EntityOp::Spawn { .. }
                        | EntityOp::Despawn { .. }
                        | EntityOp::Reset
                        | EntityOp::ClearTilemap
                        | EntityOp::RemoveCollider { .. }
                        | EntityOp::SetPosition { .. }
                ) || matches!(&op, EntityOp::SetComponent { name, .. } | EntityOp::RemoveComponent { name, .. } if name == "collision" || name == "parent");
                let velocity = match &op {
                    EntityOp::SetVelocity { entity_id, vx, vy } => Some((*entity_id, (*vx, *vy))),
                    _ => None,
                };
                self.apply_entity_op(op);
                if refresh {
                    self.refresh_queries();
                } else if let Some((entity, velocity)) = velocity {
                    self.queries
                        .write()
                        .expect("query lock poisoned")
                        .set_velocity(entity, velocity);
                }
            }
            return;
        }
        if envelope.topic == LoadTilemap::TOPIC {
            if let Ok(load) = LoadTilemap::decode(&envelope.payload) {
                self.load_tilemap(load);
            }
        }
    }
}

impl Module for GameCore {
    fn name(&self) -> &str {
        "game-core"
    }

    fn respond(&mut self, _sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        let query = serde_json::from_slice::<serde_json::Value>(payload);
        let result = match query {
            Ok(value) if value.as_object().is_some_and(|object| object.len() == 1) => {
                if let Some(id) = value
                    .get("entity")
                    .and_then(|v| v.as_u64())
                    .and_then(|id| u32::try_from(id).ok())
                {
                    let store = self.components();
                    let entries: serde_json::Map<String, serde_json::Value> = store
                        .components(id)
                        .map(|(name, value)| (name.to_owned(), value.clone()))
                        .collect();
                    serde_json::Value::Object(entries)
                } else if let Some(name) = value.get("component").and_then(|v| v.as_str()) {
                    let mut ids: Vec<_> = self.components().entities_with(name).collect();
                    ids.sort_unstable();
                    serde_json::json!(ids)
                } else {
                    let (name, params) = value.as_object().unwrap().iter().next().unwrap();
                    let world = self.queries.read().expect("query lock poisoned");
                    world_query(&world, name, params)
                        .unwrap_or_else(|error| serde_json::json!({"error": error}))
                }
            }
            _ => serde_json::json!({"error": "expected a query object with one field"}),
        };
        Some(serde_json::to_vec(&result).expect("JSON values serialize"))
    }

    /// Errors if no `Bus` service is available — a caller/embedder mistake
    /// (this module can't do anything useful without one), the same stance
    /// `renderer` takes for a missing `window-surface`.
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.provide_service(self.components.clone())?;
        ctx.provide_service(self.queries.clone())?;
        ctx.subscribe("game-core/*");
        ctx.subscribe(Tick::TOPIC);
        // Cloned, not consumed: the bus is shared, and the extension host
        // registers after `.module(...)` modules and needs it too.
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests;
