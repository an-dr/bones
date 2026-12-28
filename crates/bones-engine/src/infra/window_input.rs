//! Input that a tool gives to the window in the user's place: keys, text, and
//! the mouse. The window layer reads it together with the system's own events,
//! so widgets are offered it first and the rest becomes `input/*`.
//!
//! It is a queue of its own because SDL's cannot carry typed text.

use std::sync::{Arc, Mutex};

use sdl3::event::Event;
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::mouse::{MouseButton, MouseState};

/// Frames until the effect of an input can be observed: one takes it from the
/// queue and lets widgets answer, the next dispatches their messages, and the
/// start of a third says that both are over.
const SETTLE: u64 = 3;

/// The queue, shared between a tool and the window layer. Cheap to clone;
/// every clone is the same queue.
#[derive(Clone, Default)]
pub struct WindowInput {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    events: Vec<Event>,
    polls: u64,
}

impl WindowInput {
    /// Queues events; the returned ticket is for [`WindowInput::settled`].
    fn push(&self, events: Vec<Event>) -> u64 {
        let mut state = self.inner.lock().unwrap();
        state.events.extend(events);
        state.polls + SETTLE
    }

    /// Whether the application has reacted to the input of `ticket`.
    pub fn settled(&self, ticket: u64) -> bool {
        self.inner.lock().unwrap().polls >= ticket
    }

    /// What was queued since the last call; the window layer calls it once a
    /// frame.
    pub fn take(&self) -> Vec<Event> {
        let mut state = self.inner.lock().unwrap();
        state.polls += 1;
        std::mem::take(&mut state.events)
    }

    /// Presses or releases a key, given by its name with the keys held beside
    /// it, such as `Left` or `Ctrl+Shift+S`.
    pub fn key(&self, combination: &str, down: bool) -> Result<u64, String> {
        key_events(combination, down).map(|events| self.push(events))
    }

    /// Types a text; a line break is the Return key.
    pub fn text(&self, text: &str) -> u64 {
        let mut events = Vec::new();
        for (index, line) in text.split('\n').enumerate() {
            if index > 0 {
                for down in [true, false] {
                    events.push(key_event(Keycode::Return, Mod::NOMOD, down));
                }
            }
            let line = line.trim_end_matches('\r');
            if !line.is_empty() {
                events.push(text_event(line.to_string()));
            }
        }
        self.push(events)
    }

    /// Moves the mouse to a position and presses or releases a button there.
    pub fn mouse(&self, button: &str, down: bool, x: f32, y: f32) -> Result<u64, String> {
        let button = match button {
            "left" => MouseButton::Left,
            "right" => MouseButton::Right,
            "middle" => MouseButton::Middle,
            other => return Err(format!("button is left, right, or middle, not '{other}'")),
        };
        let (timestamp, window_id, which) = (0, 0, 0);
        let pointer = Event::MouseMotion {
            timestamp,
            window_id,
            which,
            mousestate: MouseState::from_sdl_state(0),
            x,
            y,
            xrel: 0.0,
            yrel: 0.0,
        };
        let press = match down {
            true => Event::MouseButtonDown {
                timestamp,
                window_id,
                which,
                mouse_btn: button,
                clicks: 1,
                x,
                y,
            },
            false => Event::MouseButtonUp {
                timestamp,
                window_id,
                which,
                mouse_btn: button,
                clicks: 1,
                x,
                y,
            },
        };
        Ok(self.push(vec![pointer, press]))
    }
}

/// The events a keyboard makes for a combination: the held keys go down first
/// and up last, and a key that has a character types it.
fn key_events(combination: &str, down: bool) -> Result<Vec<Event>, String> {
    // The last `+` may be the key itself, as in `Ctrl++`.
    let split = combination
        .char_indices()
        .rev()
        .find(|(index, letter)| *letter == '+' && index + 1 < combination.len());
    let (held, name) = match split {
        Some((index, _)) if index > 0 => (&combination[..index], &combination[index + 1..]),
        _ => ("", combination),
    };
    let key = Keycode::from_name(name).ok_or_else(|| format!("there is no key named '{name}'"))?;
    let mut modifiers = Vec::new();
    for name in held.split('+').filter(|name| !name.is_empty()) {
        modifiers.push(match name.to_ascii_lowercase().as_str() {
            "ctrl" => (Keycode::LCtrl, Mod::LCTRLMOD),
            "shift" => (Keycode::LShift, Mod::LSHIFTMOD),
            "alt" => (Keycode::LAlt, Mod::LALTMOD),
            "super" => (Keycode::LGui, Mod::LGUIMOD),
            _ => return Err(format!("'{name}' is not Ctrl, Shift, Alt, or Super")),
        });
    }
    let mut state = Mod::NOMOD;
    let mut events = Vec::new();
    if down {
        for (code, modifier) in modifiers {
            state |= modifier;
            events.push(key_event(code, state, true));
        }
        events.push(key_event(key, state, true));
        events.extend(character(name, state).map(text_event));
    } else {
        for (_, modifier) in &modifiers {
            state |= *modifier;
        }
        events.push(key_event(key, state, false));
        for (code, modifier) in modifiers.into_iter().rev() {
            state.remove(modifier);
            events.push(key_event(code, state, false));
        }
    }
    Ok(events)
}

/// What a key types on every keyboard layout: letters, digits, and the space.
/// Other characters differ between layouts, so `text` is the way to them.
fn character(name: &str, held: Mod) -> Option<String> {
    let shift = held.intersects(Mod::LSHIFTMOD);
    if held.intersects(Mod::LCTRLMOD | Mod::LALTMOD | Mod::LGUIMOD) {
        return None;
    }
    if name.eq_ignore_ascii_case("space") {
        return Some(" ".to_string());
    }
    let mut letters = name.chars();
    match (letters.next(), letters.next()) {
        (Some(letter), None) if letter.is_ascii_alphabetic() => Some(match shift {
            true => letter.to_ascii_uppercase().to_string(),
            false => letter.to_ascii_lowercase().to_string(),
        }),
        (Some(digit), None) if digit.is_ascii_digit() && !shift => Some(digit.to_string()),
        _ => None,
    }
}

fn key_event(key: Keycode, keymod: Mod, down: bool) -> Event {
    let (timestamp, window_id, which, raw) = (0, 0, 0, 0);
    let (keycode, scancode, repeat) = (Some(key), Scancode::from_name(&key.name()), false);
    match down {
        true => Event::KeyDown {
            timestamp,
            window_id,
            keycode,
            scancode,
            keymod,
            repeat,
            which,
            raw,
        },
        false => Event::KeyUp {
            timestamp,
            window_id,
            keycode,
            scancode,
            keymod,
            repeat,
            which,
            raw,
        },
    }
}

fn text_event(text: String) -> Event {
    Event::TextInput {
        timestamp: 0,
        window_id: 0,
        text,
    }
}

#[cfg(test)]
mod tests;
