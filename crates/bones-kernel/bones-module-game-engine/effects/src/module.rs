//! The `effects` native module: runs [`EffectsState`] and draws it.

use bones_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_kernel_infra::runner::read_tick_dt;
use bones_messages::effects::{Fade, Particles};
use bones_messages::gfx::{ClearDrawBatch, DrawRect};
use bones_messages::{DecodeMessage, EncodeMessage, Message};

use crate::effects::EffectsState;

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "effects";
/// Above game-core's entities; game screens draw above every gfx layer.
const LAYER: u8 = 200;
/// A screen-space rectangle this large covers any canvas.
const SCREEN: u32 = 1 << 16;

/// The native module. Register it after game-core, so its batch draws above.
#[derive(Default)]
pub struct Effects {
    state: EffectsState,
    bus: Option<Bus>,
    drew: bool,
}

impl Effects {
    pub fn new() -> Self {
        Self::default()
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: NAME.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }

    fn draw(&mut self) {
        let rects = self.state.rects();
        if rects.is_empty() {
            if self.drew {
                self.publish(&ClearDrawBatch);
                self.drew = false;
            }
            return;
        }
        for rect in rects {
            let (x, y, w, h) = if rect.screen {
                (0, 0, SCREEN, SCREEN)
            } else {
                (
                    rect.x.round() as i32,
                    rect.y.round() as i32,
                    rect.w.round().max(1.0) as u32,
                    rect.h.round().max(1.0) as u32,
                )
            };
            self.publish(&DrawRect {
                x,
                y,
                w,
                h,
                filled: true,
                color: rect.color,
                layer: LAYER,
                screen_space: rect.screen,
            });
        }
        self.drew = true;
    }
}

impl Module for Effects {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [Fade::TOPIC, Particles::TOPIC, "core/tick"] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Effects {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            self.state.tick(dt);
            self.draw();
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Fade::TOPIC => {
                if let Ok(fade) = Fade::decode(payload) {
                    self.state.fade(&fade);
                }
            }
            Particles::TOPIC => {
                if let Ok(burst) = Particles::decode(payload) {
                    self.state.burst(&burst);
                }
            }
            _ => {}
        }
    }
}
