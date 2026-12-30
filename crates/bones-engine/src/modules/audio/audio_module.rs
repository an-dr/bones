//! The `Audio` native module (Docs: Native modules design, ADR-011, ADR-018): plays
//! sound effects and music via `audio/*` commands, backed by `kira`
//! (engine-agnostic, no window/App coupling — see ADR-019's
//! crate-sourcing rationale).

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::time::Duration;

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use crate::infra::logging::Logger;
use crate::infra::runner::read_tick_dt;
use bones_engine_messages::audio::{Bus as BusState, Command};
use bones_engine_messages::{EncodeMessage, Message};
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{Panning, Tween};

use crate::modules::audio::bus_id::BusId;
use crate::modules::audio::decibels::linear_to_decibels;
use crate::modules::audio::mixer::{spatial, Mixer};

/// The bus endpoint and the sender of what the module publishes.
const NAME: &str = "audio";

/// The `audio` module: effects, voices, and one music track over `audio/*`.
/// Register it with `Kernel::module`.
pub struct Audio {
    manager: Option<kira::AudioManager<kira::DefaultBackend>>,
    // Cached decoded audio, keyed by an application-assigned id — its own
    // namespace, separate from `gfx`'s sprite ids and `ui`'s texture ids.
    sounds: HashMap<u32, StaticSoundData>,
    // At most one active music track (tactical simplification, see
    // `bones_engine_messages::audio::PlayMusic`) — `PlaySound` effects are
    // fire-and-forget and keep playing after their handle is dropped
    // (playback lives on the audio thread, not tied to the handle), so
    // only music needs a retained handle to stop/adjust later.
    music: Option<StaticSoundHandle>,
    /// The music, effect, and voice tracks; master is the main track.
    tracks: Option<[TrackHandle; 3]>,
    mixer: Mixer,
    listener: (f32, f32),
    bus: Option<Bus>,
    registry: Option<Registry>,
    logger: Option<Logger>,
    /// Sounds asked for and never loaded, each reported once.
    unknown: HashSet<u32>,
    /// Whether the saved settings have been read and announced.
    started: bool,
    /// Whether effects and voices are held.
    paused: bool,
}

impl Audio {
    /// A module that opens the output device when the kernel is built.
    pub fn new() -> Self {
        Self {
            manager: None,
            sounds: HashMap::new(),
            music: None,
            tracks: None,
            mixer: Mixer::default(),
            listener: (0.0, 0.0),
            bus: None,
            registry: None,
            logger: None,
            unknown: HashSet::new(),
            started: false,
            paused: false,
        }
    }
}

impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}

impl Audio {
    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish_message(NAME, message);
        }
    }

    fn warn(&self, message: &str) {
        if let Some(logger) = &self.logger {
            logger.warn(NAME, message);
        }
    }

    /// Says once that a sound was asked for and is not loaded.
    fn report_unknown(&mut self, id: u32) {
        if self.unknown.insert(id) {
            self.warn(&format!("sound {id} is not loaded"));
        }
    }

    fn announce(&self, id: BusId) {
        let (volume, muted) = self.mixer.setting(id);
        self.publish(&BusState {
            volume,
            muted,
            bus: id.name(),
        });
    }

    /// Reads the saved settings once, when every module is registered.
    fn start(&mut self) {
        if std::mem::replace(&mut self.started, true) {
            return;
        }
        let saved = self
            .registry
            .as_ref()
            .and_then(|registry| registry.load_state(NAME).ok());
        if let Some(saved) = saved.filter(|saved| !saved.is_empty()) {
            self.mixer.restore(&String::from_utf8_lossy(&saved));
        }
        self.apply();
        BusId::ALL.iter().for_each(|&id| self.announce(id));
    }

    /// Brings the device's tracks to the mixer's gains.
    fn apply(&mut self) {
        let tween = Tween {
            duration: Duration::from_millis(150),
            ..Tween::default()
        };
        let master = linear_to_decibels(self.mixer.gain(BusId::Master));
        if let Some(manager) = self.manager.as_mut() {
            manager.main_track().set_volume(master, tween);
        }
        if let Some(tracks) = self.tracks.as_mut() {
            for (track, id) in tracks
                .iter_mut()
                .zip([BusId::Music, BusId::Sfx, BusId::Voice])
            {
                track.set_volume(linear_to_decibels(self.mixer.gain(id)), tween);
            }
        }
    }

    /// Holds the effect and voice tracks, or lets them go on.
    fn hold(&mut self, paused: bool) {
        self.paused = paused;
        if let Some([_, sfx, voice]) = self.tracks.as_mut() {
            for track in [sfx, voice] {
                if paused {
                    track.pause(Tween::default());
                } else {
                    track.resume(Tween::default());
                }
            }
        }
    }

    fn play(&mut self, id: u32, bus: BusId, volume: f32, panning: f32) {
        let Some(data) = self.sounds.get(&id) else {
            self.report_unknown(id);
            return;
        };
        let data = data
            .clone()
            .volume(linear_to_decibels(volume))
            .panning(Panning(panning));
        if bus == BusId::Voice {
            self.mixer.speak(data.duration().as_secs_f32());
            self.apply();
        }
        let Some([music, sfx, voice]) = self.tracks.as_mut() else {
            return;
        };
        let track = match bus {
            BusId::Music => music,
            BusId::Voice => voice,
            BusId::Master | BusId::Sfx => sfx,
        };
        let _ = track.play(data);
    }
}

impl Handler for Audio {
    // A sound that cannot be played is logged and the game goes on.
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            self.start();
            // A held voice has not finished speaking.
            if !self.paused && self.mixer.tick(dt) {
                self.apply();
            }
            return;
        }
        let Some(command) = Command::decode(&envelope.topic, &envelope.payload)
            .ok()
            .flatten()
        else {
            return;
        };
        match command {
            Command::LoadSound(load) => {
                match StaticSoundData::from_cursor(Cursor::new(load.bytes.to_vec())) {
                    Ok(data) => {
                        self.unknown.remove(&load.id);
                        self.sounds.insert(load.id, data);
                    }
                    Err(error) => self.warn(&format!("sound {} does not load: {error}", load.id)),
                }
            }
            Command::PlaySound(play) => self.play(play.id, BusId::Sfx, play.volume, 0.0),
            Command::PlayOn(play) => {
                if let Some(bus) = BusId::parse(play.bus) {
                    self.play(play.id, bus, play.volume, 0.0);
                }
            }
            Command::PlayAt(play) => {
                let (nearness, side) = spatial(self.listener, (play.x, play.y), play.range);
                if nearness > 0.0 {
                    self.play(play.id, BusId::Sfx, play.volume * nearness, side);
                }
            }
            Command::SetListener(at) => self.listener = (at.x, at.y),
            Command::SetBus(set) => {
                // A change must not be overwritten by the saved settings.
                self.start();
                let Some(id) = BusId::parse(set.bus) else {
                    return;
                };
                self.mixer.set(id, set.volume, set.muted);
                self.apply();
                self.announce(id);
                if let Some(registry) = &self.registry {
                    // A failure is in the log; the volume still applies.
                    let _ = registry.save_state(NAME, self.mixer.save().as_bytes());
                }
            }
            Command::Pause(pause) => self.hold(pause.paused),
            Command::Duck(duck) => {
                self.mixer.duck(duck.level, duck.seconds);
                self.apply();
            }
            Command::PlayMusic(play) => {
                let Some(data) = self.sounds.get(&play.id) else {
                    self.report_unknown(play.id);
                    return;
                };
                if let Some(mut previous) = self.music.take() {
                    previous.stop(Tween::default());
                }
                let data = data
                    .clone()
                    .loop_region(..)
                    .volume(linear_to_decibels(play.volume));
                if let Some([music, ..]) = self.tracks.as_mut() {
                    if let Ok(handle) = music.play(data) {
                        self.music = Some(handle);
                    }
                }
            }
            Command::StopMusic(_) => {
                if let Some(mut handle) = self.music.take() {
                    handle.stop(Tween::default());
                }
            }
            Command::SetMusicVolume(set) => {
                if let Some(handle) = self.music.as_mut() {
                    handle.set_volume(linear_to_decibels(set.volume), Tween::default());
                }
            }
            _ => self.warn("ignored a command it does not know"),
        }
    }
}

impl Module for Audio {
    fn name(&self) -> &str {
        NAME
    }

    /// Opens the default output device.
    ///
    /// - Errors (e.g. no audio device present) fail the module.
    /// - Same stance as renderer's missing `window-surface`: a caller/
    ///   environment mistake, not a runtime condition to silently degrade
    ///   from.
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.subscribe("audio/*");
        ctx.subscribe("core/tick");
        self.bus = ctx.get_service::<Bus>().cloned();
        self.registry = ctx.get_service::<Registry>().cloned();
        self.logger = ctx.get_service::<Logger>().cloned();
        let mut manager =
            kira::AudioManager::<kira::DefaultBackend>::new(kira::AudioManagerSettings::default())
                .map_err(|e| e.to_string())?;
        let mut track = || {
            manager
                .add_sub_track(TrackBuilder::new())
                .map_err(|e| e.to_string())
        };
        self.tracks = Some([track()?, track()?, track()?]);
        self.manager = Some(manager);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
