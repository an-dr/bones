use crate::{DecodeError, DecodeMessage, Message};

use super::{
    Duck, LoadSound, Pause, PlayAt, PlayMusic, PlayOn, PlaySound, SetBus, SetListener,
    SetMusicVolume, StopMusic,
};

/// Any currently supported `audio/*` command, decoded by exact topic — the
/// same grouping-enum pattern as `gfx::Command`.
// No `Eq`: `PlaySound`/`PlayMusic`/`SetMusicVolume` carry `f32` fields.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Command<'a> {
    /// Loads a sound from encoded audio bytes (`audio/load-sound`).
    LoadSound(LoadSound<'a>),
    /// Plays a loaded sound once (`audio/play-sound`).
    PlaySound(PlaySound),
    /// Loops a loaded sound as music (`audio/play-music`).
    PlayMusic(PlayMusic),
    /// Stops the music (`audio/stop-music`).
    StopMusic(StopMusic),
    /// Changes the music volume (`audio/set-music-volume`).
    SetMusicVolume(SetMusicVolume),
    /// Plays a sound on a bus (`audio/play-on`).
    PlayOn(PlayOn<'a>),
    /// Plays a sound from a place (`audio/play-at`).
    PlayAt(PlayAt),
    /// Moves the listener (`audio/set-listener`).
    SetListener(SetListener),
    /// Sets a mixer bus (`audio/set-bus`).
    SetBus(SetBus<'a>),
    /// Ducks the music (`audio/duck`).
    Duck(Duck),
    /// Holds or resumes effects and voices (`audio/pause`).
    Pause(Pause),
}

impl<'a> Command<'a> {
    /// Selects the typed command by topic, returning `Ok(None)` for an
    /// unknown topic and a decode error for a known topic's invalid payload.
    pub fn decode(topic: &str, payload: &'a [u8]) -> Result<Option<Self>, DecodeError> {
        match topic {
            LoadSound::TOPIC => {
                LoadSound::decode(payload).map(|value| Some(Self::LoadSound(value)))
            }
            PlaySound::TOPIC => {
                PlaySound::decode(payload).map(|value| Some(Self::PlaySound(value)))
            }
            PlayMusic::TOPIC => {
                PlayMusic::decode(payload).map(|value| Some(Self::PlayMusic(value)))
            }
            StopMusic::TOPIC => {
                StopMusic::decode(payload).map(|value| Some(Self::StopMusic(value)))
            }
            SetMusicVolume::TOPIC => {
                SetMusicVolume::decode(payload).map(|value| Some(Self::SetMusicVolume(value)))
            }
            PlayOn::TOPIC => PlayOn::decode(payload).map(|value| Some(Self::PlayOn(value))),
            PlayAt::TOPIC => PlayAt::decode(payload).map(|value| Some(Self::PlayAt(value))),
            SetListener::TOPIC => {
                SetListener::decode(payload).map(|value| Some(Self::SetListener(value)))
            }
            SetBus::TOPIC => SetBus::decode(payload).map(|value| Some(Self::SetBus(value))),
            Duck::TOPIC => Duck::decode(payload).map(|value| Some(Self::Duck(value))),
            Pause::TOPIC => Pause::decode(payload).map(|value| Some(Self::Pause(value))),
            _ => Ok(None),
        }
    }
}
