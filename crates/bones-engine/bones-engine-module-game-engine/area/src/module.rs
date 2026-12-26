//! The `area` native module: runs the [`Loader`] on the bus and starts and
//! stops each area's script.

use std::path::PathBuf;

use bones_engine_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine_kernel_infra::runner::read_tick_dt;
use bones_engine_messages::area::{
    ClearFlags, ClearSlot, Despawn, Interact, Load, LoadSlot, SaveSlot, SetFlag, Spawn, Unload,
};
use bones_engine_messages::game_core::EntityTransform;
use bones_engine_messages::gameplay::{Defeated, Projectile, ProjectileEnd, State};
use bones_engine_messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::loader::{Loader, Out, Paths};

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "area";

/// Starts and stops area scripts. With the `lua` feature, the Lua host's
/// `LuaControl` is one: register the host with the areas folder as its
/// guests folder, so an area's folder is also its script's.
pub trait Scripts: Send {
    fn start(&self, area: &str);
    fn stop(&self, area: &str);
}

#[cfg(feature = "lua")]
impl Scripts for bones_engine_module_lua::LuaControl {
    fn start(&self, area: &str) {
        bones_engine_module_lua::LuaControl::start(self, area);
    }

    fn stop(&self, area: &str) {
        bones_engine_module_lua::LuaControl::stop(self, area);
    }
}

/// The native module. Register it after game-core and gameplay:
///
/// ```ignore
/// Kernel::new()
///     .module(GameCore::new())
///     .module(Gameplay::new())
///     .module(Areas::new("areas").assets("assets").controller("session").follow(1))
/// ```
pub struct Areas {
    loader: Loader,
    bus: Option<Bus>,
    controller: Option<String>,
    scripts: Option<Box<dyn Scripts>>,
    running_script: Option<String>,
    watch: Option<Watch>,
    /// An area to load on the first frame.
    start: Option<String>,
    registry: Option<Registry>,
    flags_restored: bool,
    /// The loaded area's flags go out on the next tick, once its script
    /// has started and subscribed.
    flags_pending: bool,
    flags_ready: bool,
}

/// Live reload: how often to look, and what the area folder looked like.
struct Watch {
    every: f32,
    clock: f32,
    stamp: Option<std::time::SystemTime>,
}

impl Areas {
    /// Uses a component registry when checking and loading areas.
    pub fn components(
        mut self,
        components: bones_engine_game_components::ComponentService,
    ) -> Self {
        self.loader.set_components(components);
        self
    }
    /// Areas are the folders of `areas` that hold an `area.json`.
    pub fn new(areas: impl Into<PathBuf>) -> Self {
        Self {
            loader: Loader::new(
                Paths {
                    areas: areas.into(),
                    assets: None,
                },
                10_000,
                100_000,
            ),
            bus: None,
            controller: None,
            scripts: None,
            running_script: None,
            watch: None,
            start: None,
            registry: None,
            flags_restored: false,
            flags_pending: false,
            flags_ready: false,
        }
    }

    /// The folder `assets:<path>` names in an area resolve against.
    pub fn assets(mut self, assets: impl Into<PathBuf>) -> Self {
        let areas = self.loader.paths().areas.clone();
        self.loader.set_paths(Paths {
            areas,
            assets: Some(assets.into()),
        });
        self
    }

    /// The one sender allowed to load and unload areas. Without it anyone may.
    pub fn controller(mut self, name: impl Into<String>) -> Self {
        self.controller = Some(name.into());
        self
    }

    /// The entity the camera follows in every area, usually the player.
    pub fn follow(mut self, entity_id: u32) -> Self {
        self.loader.follow(entity_id);
        self
    }

    /// Reloads the loaded area, script included, when a file in its folder
    /// changes; checked every `seconds`. For editing areas while the game runs.
    pub fn watch(mut self, seconds: f32) -> Self {
        self.watch = Some(Watch {
            every: seconds.max(0.05),
            clock: 0.0,
            stamp: None,
        });
        self
    }

    /// Loads this area on the first frame, for a game with no code that
    /// sends `area/load`.
    pub fn start(mut self, area: impl Into<String>) -> Self {
        self.start = Some(area.into());
        self
    }

    /// Every area's load problem, or `Ok`, without publishing anything.
    pub fn check(&self) -> Vec<(String, Result<(), String>)> {
        self.loader.check_all()
    }

    fn poll_watch(&mut self, dt: f32) {
        let Some(watch) = &mut self.watch else {
            return;
        };
        watch.clock += dt;
        if watch.clock < watch.every {
            return;
        }
        watch.clock = 0.0;
        let stamp = self.loader.stamp();
        let changed = watch.stamp.is_some() && stamp != watch.stamp;
        watch.stamp = stamp;
        if changed {
            if let Some(area) = self.loader.current().map(str::to_string) {
                eprintln!("area: `{area}` changed; reloading");
                self.load(&area);
            }
        }
    }

    /// Starts an area's script, its `init.lua`, while the area is loaded.
    pub fn scripts(mut self, scripts: impl Scripts + 'static) -> Self {
        self.scripts = Some(Box::new(scripts));
        self
    }

    /// Publishes, then saves the flags through the persistence module if
    /// they changed.
    fn publish(&mut self, outs: Vec<Out>) {
        if self.loader.take_flags_changed() {
            if let Some(bus) = &self.bus {
                bus.publish(Envelope {
                    topic: Save::TOPIC.to_string(),
                    sender: NAME.to_string(),
                    correlation: None,
                    payload: Save {
                        bytes: &self.loader.saved_json(),
                    }
                    .encode(),
                });
            }
        }
        if let Some(bus) = &self.bus {
            for out in outs {
                bus.publish(Envelope {
                    topic: out.topic.to_string(),
                    sender: NAME.to_string(),
                    correlation: None,
                    payload: out.payload,
                });
            }
        }
    }

    fn stop_script(&mut self) {
        if let (Some(scripts), Some(area)) = (&self.scripts, self.running_script.take()) {
            scripts.stop(&area);
        }
    }

    /// Reads the saved flags once, before the first load, when every module
    /// is registered.
    fn restore_flags(&mut self) {
        if std::mem::replace(&mut self.flags_restored, true) {
            return;
        }
        let saved = self
            .registry
            .as_ref()
            .and_then(|registry| registry.call(NAME, PERSISTENCE, &[]).ok());
        if let Some(bytes) = saved.filter(|bytes| !bytes.is_empty()) {
            self.loader.restore_saved(&bytes);
        }
    }

    fn load(&mut self, area: &str) {
        self.restore_flags();
        let loaded = self.loader.load(area);
        self.entered(loaded);
    }

    /// Publishes a load and starts the new area's script.
    fn entered(&mut self, loaded: Result<Vec<Out>, String>) {
        match loaded {
            Ok(outs) => {
                self.stop_script();
                self.publish(outs);
                let area = self.loader.current().unwrap_or_default().to_string();
                if let Some(scripts) = &self.scripts {
                    if self.loader.has_script(&area) {
                        scripts.start(&area);
                        self.running_script = Some(area);
                    }
                }
                self.flags_pending = true;
                self.flags_ready = false;
            }
            Err(err) => eprintln!("area: {err}"),
        }
    }

    fn unload(&mut self) {
        self.stop_script();
        let outs = self.loader.unload();
        self.publish(outs);
    }

    fn authorized(&self, sender: &str) -> bool {
        let allowed = self
            .controller
            .as_deref()
            .is_none_or(|controller| controller == sender);
        if !allowed {
            eprintln!("area: `{sender}` may not load or unload areas");
        }
        allowed
    }
}

impl Module for Areas {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        if let Some(components) =
            ctx.get_service::<bones_engine_game_components::ComponentService>()
        {
            self.loader.set_components(components.clone());
        }
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        self.registry = ctx.get_service::<Registry>().cloned();
        for topic in [
            Load::TOPIC,
            Unload::TOPIC,
            Spawn::TOPIC,
            Despawn::TOPIC,
            Interact::TOPIC,
            State::TOPIC,
            Defeated::TOPIC,
            EntityTransform::TOPIC,
            SetFlag::TOPIC,
            ClearFlags::TOPIC,
            SaveSlot::TOPIC,
            LoadSlot::TOPIC,
            ClearSlot::TOPIC,
            Projectile::TOPIC,
            ProjectileEnd::TOPIC,
            bones_engine_messages::game::Event::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        let (_, errors) = self.loader.list();
        for err in errors {
            eprintln!("area: {err}");
        }
        Ok(())
    }

    fn begin_shutdown(&mut self) {
        self.unload();
    }

    fn before_tick(&mut self) {
        self.flags_ready |= std::mem::take(&mut self.flags_pending);
        if !self.flags_restored {
            self.restore_flags();
            let slots = self.loader.slots_out();
            self.publish(vec![slots]);
        }
        if let Some(area) = self.start.take() {
            self.load(&area);
        }
    }

    /// Answers a direct `send` with the area list as JSON: an array of
    /// `{name, title, description, order}`, in order.
    fn respond(&mut self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
        let (areas, _) = self.loader.list();
        Some(serde_json::to_vec(&areas).expect("the area list serialises"))
    }
}

impl Handler for Areas {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            let mut outs = self.loader.tick(dt);
            if std::mem::take(&mut self.flags_ready) {
                outs.extend(self.loader.flags_out());
            }
            self.publish(outs);
            self.poll_watch(dt);
            return;
        }
        let payload = envelope.payload.as_slice();
        let sender = envelope.sender.as_str();
        match envelope.topic.as_str() {
            Load::TOPIC => {
                if let Ok(load) = Load::decode(payload) {
                    if self.authorized(sender) {
                        self.load(load.area);
                    }
                }
            }
            Unload::TOPIC => {
                if Unload::decode(payload).is_ok() && self.authorized(sender) {
                    self.unload();
                }
            }
            Spawn::TOPIC => {
                if let Ok(spawn) = Spawn::decode(payload) {
                    match self
                        .loader
                        .spawn_named(spawn.name, spawn.prefab, (spawn.x, spawn.y))
                    {
                        Ok(outs) => self.publish(outs),
                        Err(err) => eprintln!("area: spawn from `{sender}`: {err}"),
                    }
                }
            }
            Despawn::TOPIC => {
                if let Ok(despawn) = Despawn::decode(payload) {
                    let outs = self.loader.despawn_named(despawn.name);
                    self.publish(outs);
                }
            }
            Interact::TOPIC => {
                if let Ok(interact) = Interact::decode(payload) {
                    let outs = self
                        .loader
                        .interact((interact.x, interact.y), interact.reach);
                    self.publish(outs);
                }
            }
            State::TOPIC if sender == "gameplay" => {
                if let Ok(state) = State::decode(payload) {
                    let outs = self.loader.state(state.entity_id, state.state);
                    self.publish(outs);
                }
            }
            Defeated::TOPIC if sender == "gameplay" => {
                if let Ok(defeated) = Defeated::decode(payload) {
                    let outs = self.loader.defeated(defeated.entity_id);
                    self.publish(outs);
                }
            }
            EntityTransform::TOPIC if sender == "game-core" => {
                if let Ok(transform) = EntityTransform::decode(payload) {
                    let moved = self
                        .loader
                        .moved(transform.entity_id, transform.x, transform.y);
                    self.publish(moved.outs);
                    if let Some(area) = moved.load {
                        self.load(&area);
                    }
                }
            }
            ClearFlags::TOPIC => {
                if ClearFlags::decode(payload).is_ok() && self.authorized(sender) {
                    self.restore_flags();
                    let outs = self.loader.clear_flags();
                    self.publish(outs);
                }
            }
            SaveSlot::TOPIC => {
                if let Ok(save) = SaveSlot::decode(payload) {
                    if self.authorized(sender) {
                        match self.loader.save_slot(save.slot, save.data) {
                            Ok(outs) => self.publish(outs),
                            Err(err) => eprintln!("area: save: {err}"),
                        }
                    }
                }
            }
            LoadSlot::TOPIC => {
                if let Ok(load) = LoadSlot::decode(payload) {
                    if self.authorized(sender) {
                        self.restore_flags();
                        let loaded = self.loader.load_slot(load.slot);
                        self.entered(loaded);
                    }
                }
            }
            ClearSlot::TOPIC => {
                if let Ok(clear) = ClearSlot::decode(payload) {
                    if self.authorized(sender) {
                        self.restore_flags();
                        let outs = self.loader.clear_slot(clear.slot);
                        self.publish(outs);
                    }
                }
            }
            SetFlag::TOPIC => {
                if let Ok(flag) = SetFlag::decode(payload) {
                    let outs = self.loader.set_flag(flag.key, flag.value);
                    self.publish(outs);
                }
            }
            Projectile::TOPIC if sender == "gameplay" => {
                if let Ok(shot) = Projectile::decode(payload) {
                    let outs = self.loader.projectile(
                        shot.id,
                        (shot.x, shot.y),
                        (shot.vx, shot.vy),
                        shot.kind,
                    );
                    self.publish(outs);
                }
            }
            bones_engine_messages::game::Event::TOPIC => {
                if let Ok(event) = bones_engine_messages::game::Event::decode(payload) {
                    let sound = (event.name == "sound.play")
                        .then(|| serde_json::from_str::<serde_json::Value>(event.data).ok())
                        .flatten();
                    if let Some(name) = sound.as_ref().and_then(|data| data["sound"].as_str()) {
                        let outs = self.loader.named_sound(name, event.entity);
                        self.publish(outs);
                    }
                }
            }
            ProjectileEnd::TOPIC if sender == "gameplay" => {
                if let Ok(end) = ProjectileEnd::decode(payload) {
                    let outs = self.loader.projectile_end(end.id);
                    self.publish(outs);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
