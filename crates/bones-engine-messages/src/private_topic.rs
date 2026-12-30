//! Topics that carry what the engine addresses to one extension.
//!
//! - The events of an extension's own widgets and the answers to its `os`
//!   requests are nobody else's business, so they are published with its name
//!   in the topic: `ui/clicked` on `ui/<name>/clicked`, `os/reply` on
//!   `os/<name>/reply`.
//! - A message type still knows itself by the short topic. Whoever publishes
//!   asks [`for_extension`] for the real one, and whoever receives asks
//!   [`split`] which message it is.

use crate::os;
use crate::ui::{
    Appeared, Changed, Clicked, Dropped, KeyPressed, ReachedEnd, Selected, Submitted, Toggled,
    ValueChanged,
};
use crate::Message;

/// The messages that arrive this way, by their short topics. The entries of
/// `wit/wire-format.json` marked `private` are the same; a test keeps them
/// equal.
pub const PRIVATE: &[&str] = &[
    Clicked::TOPIC,
    Changed::TOPIC,
    Selected::TOPIC,
    Toggled::TOPIC,
    ValueChanged::TOPIC,
    Dropped::TOPIC,
    Submitted::TOPIC,
    Appeared::TOPIC,
    ReachedEnd::TOPIC,
    KeyPressed::TOPIC,
    os::Reply::TOPIC,
];

/// The topic on which `name` receives the message with this short topic, or
/// `None` when the message is not a private one.
pub fn for_extension(name: &str, topic: &str) -> Option<String> {
    let (area, message) = topic.split_once('/')?;
    PRIVATE
        .contains(&topic)
        .then(|| format!("{area}/{name}/{message}"))
}

/// The extension a topic is addressed to and the short topic of its message:
/// `ui/notes/clicked` gives `notes` and `ui/clicked`. `None` for every other
/// topic, the short ones included.
pub fn split(topic: &str) -> Option<(&str, &'static str)> {
    let (area, rest) = topic.split_once('/')?;
    let (name, message) = rest.split_once('/')?;
    let short = PRIVATE.iter().find(|short| {
        short
            .strip_prefix(area)
            .and_then(|rest| rest.strip_prefix('/'))
            == Some(message)
    })?;
    (!name.is_empty() && !name.contains('*')).then_some((name, short))
}

/// The topic a message type knows itself by: the short one of a private
/// topic, and every other topic unchanged.
pub fn short(topic: &str) -> &str {
    split(topic).map_or(topic, |(_, short)| short)
}

#[cfg(test)]
mod tests;
