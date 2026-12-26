//! The `effects` native module: runs [`EffectsState`] and draws it.

use std::collections::BTreeMap;

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use crate::infra::runner::read_tick_dt;
use bones_engine_messages::effects::{
    Fade, Particles, Pause, Play, ScriptEffect as ScriptRegistration, Stop,
};
use bones_engine_messages::gfx::ClearDrawBatch;
use bones_engine_messages::tick::{Phase, PhaseKind};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::modules::game_engine::effects::builtin::{FadeEffect, ParticleEffect};
use crate::modules::game_engine::effects::script::ScriptEffect;
use crate::modules::game_engine::effects::{DrawList, Effect, EffectFactory};

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "effects";
/// The native module. Register it after game-core, so its batch draws above.
pub struct Effects {
    fade: FadeEffect,
    particles: ParticleEffect,
    bus: Option<Bus>,
    drew: bool,
    factories: BTreeMap<String, EffectFactory>,
    active: BTreeMap<u32, Box<dyn Effect>>,
    phased: bool,
    paused: bool,
    /// Reaches the owners of script effects.
    registry: Option<Registry>,
    /// Effects other endpoints implement, by name.
    scripts: BTreeMap<String, String>,
    instances: u32,
}

impl Default for Effects {
    fn default() -> Self {
        let mut factories: BTreeMap<String, EffectFactory> = BTreeMap::new();
        factories.insert("fade".into(), Box::new(|| Box::new(FadeEffect::default())));
        factories.insert(
            "particles".into(),
            Box::new(|| Box::new(ParticleEffect::default())),
        );
        Self {
            fade: FadeEffect::default(),
            particles: ParticleEffect::default(),
            bus: None,
            drew: false,
            factories,
            active: BTreeMap::new(),
            phased: false,
            paused: false,
            registry: None,
            scripts: BTreeMap::new(),
            instances: 0,
        }
    }
}

impl Effects {
    /// A module with the built-in effects.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an effect factory under a name.
    pub fn effect(
        &mut self,
        name: impl Into<String>,
        factory: EffectFactory,
    ) -> Result<(), String> {
        let name = name.into();
        if self.factories.contains_key(&name) {
            return Err(format!("effect `{name}` is already registered"));
        }
        self.factories.insert(name, factory);
        Ok(())
    }

    /// A new instance of the effect a name stands for.
    fn instance(&mut self, name: &str) -> Option<Box<dyn Effect>> {
        if let Some(factory) = self.factories.get(name) {
            return Some(factory());
        }
        let owner = self.scripts.get(name)?;
        self.instances = self.instances.wrapping_add(1);
        Some(Box::new(ScriptEffect::new(
            name,
            owner,
            self.instances,
            self.registry.clone()?,
        )))
    }

    fn play(&mut self, play: &Play<'_>, sender: &str) {
        let Some(mut effect) = self.instance(play.name) else {
            eprintln!("effects: unknown effect `{}` from {sender}", play.name);
            return;
        };
        let started = serde_json::from_str(play.params)
            .map_err(|error| error.to_string())
            .and_then(|params| effect.start(&params));
        match started {
            Ok(()) => {
                self.active.insert(play.id, effect);
            }
            Err(error) => eprintln!(
                "effects: cannot start `{}` from {sender}: {error}",
                play.name
            ),
        }
    }

    fn register_script(&mut self, owner: &str, name: &str) {
        if self.factories.contains_key(name) {
            eprintln!(
                "effects: `{name}` from {owner}: the engine or the game implements that name"
            );
            return;
        }
        self.scripts.insert(name.into(), owner.into());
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
        let mut extra = DrawList::default();
        self.particles.draw(&mut extra);
        self.fade.draw(&mut extra);
        for effect in self.active.values() {
            effect.draw(&mut extra);
        }
        if extra.rectangles.is_empty() && extra.sprites.is_empty() {
            if self.drew {
                self.publish(&ClearDrawBatch);
                self.drew = false;
            }
            return;
        }
        for rect in extra.rectangles {
            self.publish(&rect);
        }
        for sprite in extra.sprites {
            self.publish(&sprite);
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
        self.registry = ctx.get_service::<Registry>().cloned();
        for topic in [
            ScriptRegistration::TOPIC,
            Fade::TOPIC,
            Particles::TOPIC,
            Play::TOPIC,
            Stop::TOPIC,
            Pause::TOPIC,
            Phase::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Effects {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == Phase::TOPIC {
            if let Ok(phase) = Phase::decode(&envelope.payload) {
                self.phased = true;
                if !self.paused {
                    self.active
                        .retain(|_, effect| effect.phase() != phase.phase || effect.tick(phase.dt));
                }
                if phase.phase == PhaseKind::Presentation {
                    if !self.paused {
                        self.particles.tick(phase.dt);
                        self.fade.tick(phase.dt);
                    }
                    self.draw();
                    self.phased = false;
                }
            }
            return;
        }
        if let Some(dt) = read_tick_dt(envelope) {
            if !self.phased {
                if !self.paused {
                    self.particles.tick(dt);
                    self.fade.tick(dt);
                    self.active.retain(|_, effect| effect.tick(dt));
                }
                self.draw();
            }
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Pause::TOPIC => {
                if let Ok(pause) = Pause::decode(payload) {
                    self.paused = pause.paused;
                }
            }
            Play::TOPIC => {
                if let Ok(play) = Play::decode(payload) {
                    self.play(&play, &envelope.sender);
                }
            }
            ScriptRegistration::TOPIC => {
                if let Ok(effect) = ScriptRegistration::decode(payload) {
                    self.register_script(&envelope.sender, effect.name);
                }
            }
            Stop::TOPIC => {
                if let Ok(stop) = Stop::decode(payload) {
                    self.active.remove(&stop.id);
                }
            }
            Fade::TOPIC => {
                if let Ok(fade) = Fade::decode(payload) {
                    if let Err(error) = self.fade.start(&serde_json::json!({"r":fade.r,"g":fade.g,"b":fade.b,"a":fade.a,"duration":fade.duration})) {
                        eprintln!("effects: invalid fade from {}: {error}", envelope.sender);
                    }
                }
            }
            Particles::TOPIC => {
                if let Ok(burst) = Particles::decode(payload) {
                    if let Err(error) = self.particles.start(&serde_json::json!({"x":burst.x,"y":burst.y,"count":burst.count,"speed":burst.speed,"life":burst.life,"size":burst.size,"r":burst.r,"g":burst.g,"b":burst.b,"a":burst.a})) {
                        eprintln!("effects: invalid particles from {}: {error}", envelope.sender);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bones_engine_messages::gfx::DrawRect;

    struct Flash {
        ticks: u32,
    }
    impl Effect for Flash {
        fn start(&mut self, value: &serde_json::Value) -> Result<(), String> {
            self.ticks = value.as_u64().ok_or("expected number")? as u32;
            Ok(())
        }
        fn tick(&mut self, _: f32) -> bool {
            self.ticks = self.ticks.saturating_sub(1);
            self.ticks > 0
        }
        fn draw(&self, out: &mut DrawList) {
            out.rectangles.push(DrawRect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
                filled: true,
                color: (255, 255, 255, 255),
                layer: 200,
                screen_space: true,
            });
        }
    }

    #[test]
    fn registered_effects_start_draw_expire_and_stop() {
        let mut effects = Effects::new();
        effects
            .effect("flash", Box::new(|| Box::new(Flash { ticks: 0 })))
            .unwrap();
        let envelope = |topic: &str, payload| Envelope {
            topic: topic.into(),
            sender: "test".into(),
            correlation: None,
            payload,
        };
        effects.handle(&envelope(
            Play::TOPIC,
            Play {
                name: "flash",
                id: 1,
                params: "2",
            }
            .encode(),
        ));
        assert_eq!(effects.active.len(), 1);
        let mut draws = DrawList::default();
        effects.active[&1].draw(&mut draws);
        assert_eq!(draws.rectangles.len(), 1);
        effects.handle(&envelope(
            "core/tick",
            bones_engine_messages::tick::Tick { dt: 0.1 }.encode(),
        ));
        assert_eq!(effects.active.len(), 1);
        effects.handle(&envelope(
            "core/tick",
            bones_engine_messages::tick::Tick { dt: 0.1 }.encode(),
        ));
        assert!(effects.active.is_empty());
        effects.handle(&envelope(
            Play::TOPIC,
            Play {
                name: "flash",
                id: 1,
                params: "2",
            }
            .encode(),
        ));
        effects.handle(&envelope(Stop::TOPIC, Stop { id: 1 }.encode()));
        assert!(effects.active.is_empty());
    }

    #[test]
    fn paused_effects_hold_still() {
        let mut effects = Effects::new();
        effects
            .effect("flash", Box::new(|| Box::new(Flash { ticks: 0 })))
            .unwrap();
        let mut send = |topic: &str, payload| {
            effects.handle(&Envelope {
                topic: topic.into(),
                sender: "test".into(),
                correlation: None,
                payload,
            });
            effects.active.len()
        };
        let play = Play {
            name: "flash",
            id: 1,
            params: "1",
        };
        let tick = bones_engine_messages::tick::Tick { dt: 0.1 }.encode();
        send(Play::TOPIC, play.encode());
        send(Pause::TOPIC, Pause { paused: true }.encode());
        assert_eq!(send("core/tick", tick.clone()), 1);
        send(Pause::TOPIC, Pause { paused: false }.encode());
        assert_eq!(send("core/tick", tick), 0);
    }

    #[test]
    fn builtin_fade_can_start_by_name_or_legacy_topic() {
        let mut effects = Effects::new();
        let envelope = |topic: &str, payload| Envelope {
            topic: topic.into(),
            sender: "test".into(),
            correlation: None,
            payload,
        };
        effects.handle(&envelope(
            Play::TOPIC,
            Play {
                name: "fade",
                id: 8,
                params: r#"{"r":3,"g":4,"b":5,"a":120,"duration":0}"#,
            }
            .encode(),
        ));
        effects.handle(&envelope(
            Fade::TOPIC,
            Fade {
                r: 3,
                g: 4,
                b: 5,
                a: 120,
                duration: 0.0,
            }
            .encode(),
        ));
        let mut named = DrawList::default();
        let mut alias = DrawList::default();
        effects.active[&8].draw(&mut named);
        effects.fade.draw(&mut alias);
        assert_eq!(named.rectangles, alias.rectangles);
        assert_eq!(named.rectangles[0].color, (3, 4, 5, 120));
    }
}
