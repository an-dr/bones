use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Shows a screen, or replaces the document of a screen the sender
/// already shows. The screen's values and focus survive a replacement only
/// when the document is the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Show<'a> {
    /// The owner's name for the screen, unique among its own screens.
    pub screen: &'a str,
    /// The screen document, as JSON (the `game-ui` document format).
    pub document: &'a str,
}

impl Message for Show<'_> {
    const TOPIC: &'static str = "game-ui/show";
}

impl EncodeMessage for Show<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.screen)
            .bytes(self.document.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Show<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            screen: reader.read_str()?,
            document: reader.read_str_rest()?,
        })
    }
}
