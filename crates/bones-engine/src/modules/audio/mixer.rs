//! The buses' settings and the music's ducking, with no device attached.

use crate::modules::audio::bus_id::BusId;

/// What is left of the music while a voice speaks.
const UNDER_VOICE: f32 = 0.35;

#[derive(Debug, Clone, Copy)]
struct Setting {
    volume: f32,
    muted: bool,
}

#[derive(Debug)]
pub(crate) struct Mixer {
    settings: [Setting; 4],
    /// Seconds of voice still playing.
    voice: f32,
    /// A requested duck: its level and the seconds left.
    duck: (f32, f32),
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            settings: [Setting {
                volume: 1.0,
                muted: false,
            }; 4],
            voice: 0.0,
            duck: (1.0, 0.0),
        }
    }
}

fn unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl Mixer {
    pub fn set(&mut self, bus: BusId, volume: f32, muted: bool) {
        self.settings[bus as usize] = Setting {
            volume: unit(volume),
            muted,
        };
    }

    /// A bus's volume and whether it is muted.
    pub fn setting(&self, bus: BusId) -> (f32, bool) {
        let setting = self.settings[bus as usize];
        (setting.volume, setting.muted)
    }

    /// The amplitude the bus's track plays at.
    pub fn gain(&self, bus: BusId) -> f32 {
        let setting = self.settings[bus as usize];
        if setting.muted {
            return 0.0;
        }
        match bus {
            BusId::Music => setting.volume * self.ducked(),
            _ => setting.volume,
        }
    }

    fn ducked(&self) -> f32 {
        let voice = if self.voice > 0.0 { UNDER_VOICE } else { 1.0 };
        let asked = if self.duck.1 > 0.0 { self.duck.0 } else { 1.0 };
        voice.min(asked)
    }

    /// A voice starts and lasts this long.
    pub fn speak(&mut self, seconds: f32) {
        self.voice = self.voice.max(seconds);
    }

    pub fn duck(&mut self, level: f32, seconds: f32) {
        self.duck = (unit(level), seconds.max(0.0));
    }

    /// Lets time pass; returns whether the music's gain changed.
    pub fn tick(&mut self, dt: f32) -> bool {
        let before = self.ducked();
        self.voice = (self.voice - dt).max(0.0);
        self.duck.1 = (self.duck.1 - dt).max(0.0);
        self.ducked() != before
    }

    /// The settings as saved: one `name volume muted` line per bus.
    pub fn save(&self) -> String {
        BusId::ALL
            .iter()
            .map(|&bus| {
                let (volume, muted) = self.setting(bus);
                format!("{} {volume} {muted}\n", bus.name())
            })
            .collect()
    }

    /// Reads [`Self::save`]'s lines, skipping any it does not understand.
    pub fn restore(&mut self, saved: &str) {
        for line in saved.lines() {
            let mut words = line.split(' ');
            let bus = words.next().and_then(BusId::parse);
            let volume = words.next().and_then(|word| word.parse().ok());
            let muted = words.next().and_then(|word| word.parse().ok());
            if let (Some(bus), Some(volume), Some(muted)) = (bus, volume, muted) {
                self.set(bus, volume, muted);
            }
        }
    }
}

/// How loud, and how far to the side (`-1` left, `1` right), a sound at
/// `at` is to a listener.
pub(crate) fn spatial(listener: (f32, f32), at: (f32, f32), range: f32) -> (f32, f32) {
    if !(range.is_finite() && range > 0.0) {
        return (0.0, 0.0);
    }
    let (dx, dy) = (at.0 - listener.0, at.1 - listener.1);
    (
        (1.0 - dx.hypot(dy) / range).clamp(0.0, 1.0),
        (dx / range).clamp(-1.0, 1.0),
    )
}

#[cfg(test)]
mod tests;
