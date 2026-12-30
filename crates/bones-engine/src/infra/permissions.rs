//! What a guest may do on the bus, as grants.
use std::collections::HashMap;

use bones_engine_messages::renderer::{DisplayChanged, LogicalCanvas};
use bones_engine_messages::tick::{Phase, Tick};
use bones_engine_messages::ui::{FreeImage, SetImage, Spec};
use bones_engine_messages::{catalogue, persistence, private_topic, Message};

/// What drives a guest rather than tells it something: always allowed.
const CLOCK: &[&str] = &[Tick::TOPIC, Phase::TOPIC];
const UI: &[&str] = &[Spec::TOPIC, SetImage::TOPIC, FreeImage::TOPIC];
const GRAPHICS: &[&str] = &["gfx/*", LogicalCanvas::TOPIC];
const DISPLAY: &[&str] = &[DisplayChanged::TOPIC];
const INPUT: &[&str] = &["input/*"];
const AUDIO: &[&str] = &["audio/*"];

/// What one guest may do, enforced on its endpoint by whichever host runs it:
/// WASM extensions and Lua guests share this one definition.
///
/// - A guest without a grant runs, logs, hears the tick, and uses the topics
///   under its own name, `<name>/*`. It hears its widget events on
///   `ui/<name>/*` and the answers to its `os` requests on `os/<name>/*`, but
///   cannot publish there.
///   Everything else is dropped, and the log names the missing grant.
/// - Publishing, subscribing, and sending are granted separately, so hearing
///   a topic never allows forging it.
/// - Names are exact (`files`) or prefixes ending in `*` (`gfx/*`).
///
#[cfg_attr(feature = "wasm", doc = "```")]
#[cfg_attr(not(feature = "wasm"), doc = "```ignore")]
/// use bones_engine::wasm::Permissions;
///
/// let notes = Permissions::none().ui().saved_state();
/// let pong = Permissions::none()
///     .graphics()
///     .subscribe(["input/key-down"])
///     .exit();
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[must_use]
pub struct Permissions {
    publish: Vec<String>,
    subscribe: Vec<String>,
    send: Vec<String>,
    exit: bool,
}

impl Permissions {
    /// Grants nothing; the start of every list.
    pub fn none() -> Self {
        Self::default()
    }

    /// Grants everything, for a guest you wrote yourself.
    pub fn all() -> Self {
        Self::none()
            .publish(["*"])
            .subscribe(["*"])
            .send(["*"])
            .exit()
    }

    /// Showing widgets and their images. Widget events need no grant.
    pub fn ui(self) -> Self {
        self.publish(UI.iter().copied())
    }

    /// Drawing with `gfx/*` and following the size of the display.
    pub fn graphics(self) -> Self {
        self.publish(GRAPHICS.iter().copied())
            .subscribe(DISPLAY.iter().copied())
    }

    /// Hearing the keyboard, the mouse, and gamepads.
    pub fn input(self) -> Self {
        self.subscribe(INPUT.iter().copied())
    }

    /// Playing sounds and music.
    pub fn audio(self) -> Self {
        self.publish(AUDIO.iter().copied())
    }

    /// Loading and saving the guest's own state.
    pub fn saved_state(self) -> Self {
        self.send([persistence::ENDPOINT])
    }

    /// Publishing on these topics.
    pub fn publish<I, S>(mut self, topics: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        add(&mut self.publish, topics);
        self
    }

    /// Hearing these topics.
    pub fn subscribe<I, S>(mut self, topics: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        add(&mut self.subscribe, topics);
        self
    }

    /// Sending to these endpoints: modules and other guests.
    pub fn send<I, S>(mut self, endpoints: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        add(&mut self.send, endpoints);
        self
    }

    /// Asking the application to close.
    pub fn exit(mut self) -> Self {
        self.exit = true;
        self
    }

    /// Adds every grant of `other`.
    pub fn and(self, other: Self) -> Self {
        let exit = self.exit || other.exit;
        let mut both = self
            .publish(other.publish)
            .subscribe(other.subscribe)
            .send(other.send);
        both.exit = exit;
        both
    }

    /// Checks a call of the guest named `guest`. The error names the missing
    /// grant, for the application's log.
    #[cfg_attr(not(any(feature = "wasm", feature = "lua")), allow(dead_code))]
    pub(crate) fn check(&self, guest: &str, call: Call<'_>) -> Result<(), String> {
        let (granted, name) = match call {
            Call::Publish(topic) => (covers(&self.publish, topic) || is_own(guest, topic), topic),
            Call::Subscribe(pattern) => (
                CLOCK.contains(&pattern)
                    || covers(&self.subscribe, pattern)
                    || is_own(guest, pattern)
                    || is_addressed_to(guest, pattern),
                pattern,
            ),
            Call::Send(endpoint) => (covers(&self.send, endpoint), endpoint),
            Call::Exit => (self.exit, ""),
        };
        if granted {
            return Ok(());
        }
        if let Call::Subscribe(pattern) = call {
            if let Some(own) = private_topic::for_extension(guest, pattern) {
                return Err(format!(
                    "subscribed to '{pattern}', on which nothing is published; what is meant \
                     for '{guest}' arrives on '{own}', which needs no grant"
                ));
            }
        }
        let (action, set, method) = match call {
            Call::Publish(_) if covers(UI, name) => ("publish on", ".ui()", ""),
            Call::Publish(_) if covers(GRAPHICS, name) => ("publish on", ".graphics()", ""),
            Call::Publish(_) if covers(AUDIO, name) => ("publish on", ".audio()", ""),
            Call::Publish(_) => ("publish on", "", "publish"),
            Call::Subscribe(_) if covers(INPUT, name) => ("subscribe to", ".input()", ""),
            Call::Subscribe(_) if covers(DISPLAY, name) => ("subscribe to", ".graphics()", ""),
            Call::Subscribe(_) => ("subscribe to", "", "subscribe"),
            Call::Send(_) if name == persistence::ENDPOINT => ("send to", ".saved_state()", ""),
            Call::Send(_) => ("send to", "", "send"),
            Call::Exit => ("ask the application to close", ".exit()", ""),
        };
        let target = match call {
            Call::Exit => String::new(),
            _ => format!(" '{name}'"),
        };
        let grant = match set {
            "" => format!(".{method}([\"{name}\"])"),
            set => set.to_string(),
        };
        Err(format!(
            "not granted: may not {action}{target}; if it should, add {grant} to the \
             permissions the application gives '{guest}'"
        ))
    }
}

/// The permissions of every guest of one host, by name.
#[derive(Debug, Clone, Default)]
#[cfg_attr(not(any(feature = "wasm", feature = "lua")), allow(dead_code))]
pub(crate) struct GuestPermissions {
    /// What a guest without an entry of its own gets.
    pub default: Permissions,
    pub named: HashMap<String, Permissions>,
}

#[cfg_attr(not(any(feature = "wasm", feature = "lua")), allow(dead_code))]
impl GuestPermissions {
    pub(crate) fn of(&self, guest: &str) -> Permissions {
        self.named.get(guest).unwrap_or(&self.default).clone()
    }
}

/// One thing a guest asks its host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Only a WASM extension can ask the application to close.
#[cfg_attr(not(feature = "wasm"), allow(dead_code))]
pub(crate) enum Call<'a> {
    Publish(&'a str),
    Subscribe(&'a str),
    Send(&'a str),
    Exit,
}

fn add<S: Into<String>>(list: &mut Vec<String>, names: impl IntoIterator<Item = S>) {
    for name in names {
        let name = name.into();
        if !list.contains(&name) {
            list.push(name);
        }
    }
}

/// Whether one granted pattern covers everything `pattern` can match, so a
/// wide subscription is refused rather than narrowed.
fn covers<S: AsRef<str>>(granted: &[S], pattern: &str) -> bool {
    granted.iter().any(|granted| {
        let granted = granted.as_ref();
        match granted.strip_suffix('*') {
            Some(prefix) => pattern.starts_with(prefix),
            None => pattern == granted,
        }
    })
}

/// Whether `pattern` lies under the guest's own name. A guest named like a
/// part of the engine owns nothing; the hosts do not load one either.
fn is_own(guest: &str, pattern: &str) -> bool {
    !guest.is_empty()
        && !guest.contains(['/', '*'])
        && !catalogue::is_engine_name(guest)
        && pattern
            .strip_prefix(guest)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether `pattern` covers only what the engine addresses to the guest: its
/// widget events and the answers to its `os` requests. A guest hears these and
/// may not forge them, so publishing there needs a grant.
fn is_addressed_to(guest: &str, pattern: &str) -> bool {
    ["ui/", "os/"].iter().any(|area| {
        pattern
            .strip_prefix(area)
            .is_some_and(|rest| is_own(guest, rest))
    })
}

#[cfg(test)]
mod tests;
