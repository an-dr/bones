use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// What is on screen, published whenever it changes: every shown screen's
/// layout dump, bottom screen first, so tests and tools can read the
/// screen without pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame<'a> {
    /// One line per visible node, in the `game-ui` layout-dump format.
    pub text: &'a str,
}

impl Message for Frame<'_> {
    const TOPIC: &'static str = "game-ui/frame";
}

impl EncodeMessage for Frame<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().bytes(self.text.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Frame<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            text: reader.read_str_rest()?,
        })
    }
}
