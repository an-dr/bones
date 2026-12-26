use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Removes one of the sender's screens. Hiding a screen that is not shown
/// does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hide<'a> {
    /// The name the screen was shown under.
    pub screen: &'a str,
}

impl Message for Hide<'_> {
    const TOPIC: &'static str = "game-ui/hide";
}

impl EncodeMessage for Hide<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().bytes(self.screen.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Hide<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            screen: reader.read_str_rest()?,
        })
    }
}
