use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Gives the sender's screens an image: a node `{"type": "image", "image":
/// name}` then draws it. Sending a name again replaces the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image<'a> {
    /// The name documents use.
    pub name: &'a str,
    /// A PNG image.
    pub png_bytes: &'a [u8],
}

impl Message for Image<'_> {
    const TOPIC: &'static str = "game-ui/image";
}

impl EncodeMessage for Image<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().str(self.name).bytes(self.png_bytes).finish()
    }
}

impl<'a> DecodeMessage<'a> for Image<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let name = reader.read_str()?;
        Ok(Self {
            name,
            png_bytes: reader.read_rest(),
        })
    }
}
