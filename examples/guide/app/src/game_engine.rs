//! Snippets of Docs: The game engine

use bones_engine::game_engine::area::Areas;
use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::inspector::Inspector;
use bones_engine::game_engine::states::States;
use bones_engine::game_engine::GameEngine;
use bones_engine::Kernel;

use crate::BINDINGS;

fn platformer() -> Result<(), Box<dyn std::error::Error>> {
    // guide: platformer
    let areas = Areas::new("examples/platformer/areas").start("hills");
    let engine = GameEngine::new()
        .actions(InputActions::new(BINDINGS)?)
        .areas(areas);
    Kernel::new()
        .window("Platformer", 1280, 720)
        .game_engine(engine)
        .run()?;
    // guide: end
    Ok(())
}

fn parts() -> Result<GameEngine, String> {
    // guide: parts
    let engine = GameEngine::new()
        .states(States::new().controller("session")) // menu, play, pause
        .actions(InputActions::new(BINDINGS)?) // named input actions
        .effects() // fades and particles
        .areas(Areas::new("areas")) // areas, and behaviours with them
        .ui() // menus and HUDs
        .inspector(Inspector::new()); // look inside, in development

    // guide: end
    Ok(engine)
}

fn component() -> Result<GameEngine, String> {
    // guide: component
    #[derive(serde::Deserialize)]
    struct Stamina {
        max: f32,
    }

    let engine = GameEngine::new().register_component::<Stamina>("stamina")?;
    // guide: end
    Ok(engine)
}

mod first_game {
    use super::*;

    // guide: session
    use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
    use bones_engine::messages::game_area::{LoadSlot, Loaded, SaveSlot, SlotLoaded};
    use bones_engine::messages::game_behaviours::{Damage, Target};
    use bones_engine::messages::game_input::Pressed;
    use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};

    #[derive(Default)]
    struct Session {
        bus: Option<Bus>,
        registry: Option<Registry>,
        health: u32,
    }

    impl Session {
        fn publish<M: EncodeMessage + Message>(&self, message: &M) {
            if let Some(bus) = &self.bus {
                bus.publish_message("session", message);
            }
        }

        /// The player that the area spawned: the one entity with a `character`.
        fn player(&self) -> Option<u32> {
            let query = br#"{"component": "character"}"#;
            let reply = self.registry.as_ref()?.call("session", "game-core", query);
            let ids: Vec<u32> = serde_json::from_slice(&reply.ok()?).ok()?;
            ids.first().copied()
        }
    }

    impl Module for Session {
        fn name(&self) -> &str {
            "session"
        }

        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            self.health = 5;
            self.bus = ctx.get_service::<Bus>().cloned();
            self.registry = ctx.get_service::<Registry>().cloned();
            for topic in [
                Loaded::TOPIC,
                Damage::TOPIC,
                Pressed::TOPIC,
                SlotLoaded::TOPIC,
            ] {
                ctx.subscribe(topic);
            }
            Ok(())
        }
    }

    impl Handler for Session {
        fn handle(&mut self, envelope: &Envelope) {
            let payload = &envelope.payload;
            match envelope.topic.as_str() {
                Loaded::TOPIC => {
                    // Enemies go for targets. Each area has a new player entity.
                    if let Some(entity_id) = self.player() {
                        self.publish(&Target { entity_id });
                    }
                }
                Damage::TOPIC => {
                    if let Ok(damage) = Damage::decode(payload) {
                        self.health = self.health.saturating_sub(damage.amount.into());
                    }
                }
                Pressed::TOPIC => match Pressed::decode(payload).map(|pressed| pressed.action) {
                    Ok("save") => self.publish(&SaveSlot {
                        slot: 1,
                        data: &self.health.to_string(), // what only your code knows
                    }),
                    Ok("load") => self.publish(&LoadSlot { slot: 1 }),
                    _ => {}
                },
                SlotLoaded::TOPIC => {
                    if let Ok(slot) = SlotLoaded::decode(payload) {
                        self.health = slot.data.parse().unwrap_or(5);
                    }
                }
                _ => {}
            }
        }
    }
    // guide: end

    fn compose(bindings: &str) -> Result<Kernel, Box<dyn std::error::Error>> {
        // guide: first-game
        // Beside the executable when shipped, in the project while you work.
        let shipped = std::env::current_exe()?.with_file_name("areas");
        let areas = if shipped.is_dir() {
            shipped
        } else {
            concat!(env!("CARGO_MANIFEST_DIR"), "/../areas").into()
        };
        let engine = GameEngine::new()
            .actions(InputActions::new(bindings)?)
            .areas(Areas::new(areas).start("one").controller("session"));
        let kernel = Kernel::new()
            .window("My game", 1280, 720)
            .game_engine(engine)
            .module(Session::default());
        // guide: end
        Ok(kernel)
    }
}
