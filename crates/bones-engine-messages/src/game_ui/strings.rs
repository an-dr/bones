use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Gives the sender's screens their strings in one language; documents
/// insert one with `{@key}`. Sending a language again replaces its table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strings<'a> {
    /// The language code, such as `en`.
    pub language: &'a str,
    /// A JSON object from key to string.
    pub table: &'a str,
}

impl Message for Strings<'_> {
    const TOPIC: &'static str = "game-ui/strings";
}

impl EncodeMessage for Strings<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.language)
            .bytes(self.table.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Strings<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            language: reader.read_str()?,
            table: reader.read_str_rest()?,
        })
    }
}
