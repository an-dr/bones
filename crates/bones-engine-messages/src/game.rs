//! Named events shared by game behaviors and scripts.

use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// A named game event. Entity zero denotes no entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event<'a> {
    /// Event name, conventionally dot-separated.
    pub name: &'a str,
    /// Associated entity, or zero.
    pub entity: u32,
    /// JSON data.
    pub data: &'a str,
}

impl Event<'_> {
    /// Matches an exact event name or a dot-delimited prefix ending in `*`.
    pub fn matches(&self, pattern: &str) -> bool {
        pattern
            .strip_suffix(".*")
            .map_or(self.name == pattern, |prefix| {
                self.name
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('.') && suffix.len() > 1)
            })
    }
}

impl Message for Event<'_> {
    const TOPIC: &'static str = "game/event";
}

impl EncodeMessage for Event<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.name)
            .u32(self.entity)
            .bytes(self.data.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Event<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            name: reader.read_str()?,
            entity: reader.read_u32()?,
            data: reader.read_str_rest()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_round_trips_and_prefixes_observe_boundaries() {
        let event = Event {
            name: "door.opened",
            entity: 7,
            data: "{}",
        };
        let encoded = event.encode();
        assert_eq!(Event::decode(&encoded), Ok(event));
        assert!(event.matches("door.opened"));
        assert!(event.matches("door.*"));
        assert!(!event.matches("do.*"));
        assert!(!event.matches("door.closed"));
    }
}
