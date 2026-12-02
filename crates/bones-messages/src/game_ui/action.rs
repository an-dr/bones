use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// A button on a screen was activated, or Back was pressed on a screen
/// whose document names a `back` action. Every owner receives it and keeps
/// the actions of the screens it showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action<'a> {
    /// The sender that showed the screen.
    pub owner: &'a str,
    /// The screen's name.
    pub screen: &'a str,
    /// The action string from the document, bindings resolved.
    pub action: &'a str,
}

impl Message for Action<'_> {
    const TOPIC: &'static str = "game-ui/action";
}

impl EncodeMessage for Action<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.owner)
            .str(self.screen)
            .bytes(self.action.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Action<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            owner: reader.read_str()?,
            screen: reader.read_str()?,
            action: reader.read_str_rest()?,
        })
    }
}
