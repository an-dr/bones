use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// The user picked the menu entry with this id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected<'a> {
    /// The picked entry's [`Item::id`](super::Item::id).
    pub id: &'a str,
}

impl Message for Selected<'_> {
    const TOPIC: &'static str = "tray/selected";
}

impl EncodeMessage for Selected<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().str(self.id).finish()
    }
}

impl<'a> DecodeMessage<'a> for Selected<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_str()?;
        reader.finish()?;
        Ok(Self { id })
    }
}
