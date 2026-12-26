use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Switches the language every screen shows its strings in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language<'a> {
    /// The language code, such as `ru`.
    pub code: &'a str,
}

impl Message for Language<'_> {
    const TOPIC: &'static str = "game-ui/language";
}

impl EncodeMessage for Language<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().bytes(self.code.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Language<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            code: reader.read_str_rest()?,
        })
    }
}
