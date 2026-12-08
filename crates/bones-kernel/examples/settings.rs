//! A settings screen with three volume sliders: a game screen, the audio
//! module, and the few lines that join them. The audio module remembers the
//! settings for the next start.
//!
//! Run with:
//! `cargo run -p bones-kernel --example settings --features audio,game-ui,devtools`

use bones_kernel::audio::Audio;
use bones_kernel::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_kernel::game_engine::GameEngine;
use bones_kernel::messages::audio::{Bus as Volume, SetBus};
use bones_kernel::messages::game_ui::{Action, Set, Show, Value};
use bones_kernel::messages::{DecodeMessage, EncodeMessage, Message};
use bones_kernel::Kernel;

const SCREEN: &str = r##"{
    "theme": {"colors": {"back": "#101822", "accent": "#68dae8", "track": "#2a3a4c"}, "text_size": 28},
    "styles": {"slider": {"width": 360, "height": 24, "background": "track"}},
    "root": {"type": "column", "width": "100%", "height": "100%", "background": "back",
             "align_items": "center", "justify": "center", "gap": 12, "children": [
        {"type": "label", "text": "Sound", "size": 44},
        {"type": "label", "text": "Master"},
        {"type": "slider", "id": "master", "class": "slider", "fill": "accent", "value": "master", "action": "volume:master"},
        {"type": "label", "text": "Music"},
        {"type": "slider", "id": "music", "class": "slider", "fill": "accent", "value": "music", "action": "volume:music"},
        {"type": "label", "text": "Effects"},
        {"type": "slider", "id": "sfx", "class": "slider", "fill": "accent", "value": "sfx", "action": "volume:sfx"}
    ]}
}"##;

const NAME: &str = "settings";

/// Moves volumes between the screen and the mixer.
#[derive(Default)]
struct Settings {
    bus: Option<Bus>,
    shown: bool,
}

impl Settings {
    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.into(),
                sender: NAME.into(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }
}

impl Handler for Settings {
    fn handle(&mut self, envelope: &Envelope) {
        match envelope.topic.as_str() {
            Volume::TOPIC => {
                if let Ok(volume) = Volume::decode(&envelope.payload) {
                    self.publish(&Set {
                        screen: NAME,
                        name: volume.bus,
                        value: Value::Number(volume.volume),
                    });
                }
            }
            Action::TOPIC => {
                let Ok(action) = Action::decode(&envelope.payload) else {
                    return;
                };
                // `volume:<bus>:<value>`, from a slider.
                let mut parts = action.action.split(':').skip(1);
                if let (Some(bus), Some(Ok(volume))) = (parts.next(), parts.next().map(str::parse))
                {
                    self.publish(&SetBus {
                        volume,
                        muted: false,
                        bus,
                    });
                }
            }
            _ if !self.shown => {
                self.shown = true;
                self.publish(&Show {
                    screen: NAME,
                    document: SCREEN,
                });
            }
            _ => {}
        }
    }
}

impl Module for Settings {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned();
        for topic in [Volume::TOPIC, Action::TOPIC, "core/tick"] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    Kernel::new()
        .window("Settings", 1280, 720)
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .module(Audio::new())
        .game_engine(GameEngine::new().ui())
        .module(Settings::default())
        .run()?;
    Ok(())
}
