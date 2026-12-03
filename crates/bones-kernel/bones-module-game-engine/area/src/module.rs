//! The `area` native module: runs the [`Loader`] on the bus and starts and
//! stops each area's script.

use std::path::PathBuf;

use bones_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_messages::area::{Despawn, Interact, Load, Spawn, Unload};
use bones_messages::game_core::EntityTransform;
use bones_messages::gameplay::{Defeated, State};
use bones_messages::{DecodeMessage, Message};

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
impl Scripts for bones_module_lua::LuaControl {
    fn start(&self, area: &str) {
        bones_module_lua::LuaControl::start(self, area);
    }

    fn stop(&self, area: &str) {
        bones_module_lua::LuaControl::stop(self, area);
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
}

impl Areas {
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

    /// Starts an area's script, its `init.lua`, while the area is loaded.
    pub fn scripts(mut self, scripts: impl Scripts + 'static) -> Self {
        self.scripts = Some(Box::new(scripts));
        self
    }

    fn publish(&self, outs: Vec<Out>) {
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

    fn load(&mut self, area: &str) {
        match self.loader.load(area) {
            Ok(outs) => {
                self.stop_script();
                self.publish(outs);
                if let Some(scripts) = &self.scripts {
                    if self.loader.has_script(area) {
                        scripts.start(area);
                        self.running_script = Some(area.to_string());
                    }
                }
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
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [
            Load::TOPIC,
            Unload::TOPIC,
            Spawn::TOPIC,
            Despawn::TOPIC,
            Interact::TOPIC,
            State::TOPIC,
            Defeated::TOPIC,
            EntityTransform::TOPIC,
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

    /// Answers a direct `send` with the area list as JSON: an array of
    /// `{name, title, description, order}`, in order.
    fn respond(&mut self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
        let (areas, _) = self.loader.list();
        Some(serde_json::to_vec(&areas).expect("the area list serialises"))
    }
}

impl Handler for Areas {
    fn handle(&mut self, envelope: &Envelope) {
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
                    self.loader
                        .moved(transform.entity_id, transform.x, transform.y);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
