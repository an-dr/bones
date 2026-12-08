use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Characters the player typed, as the keyboard layout and input method
/// make them. Key names come separately, as `input/key-down`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text<'a> {
    /// The typed characters.
    pub text: &'a str,
}

impl Message for Text<'_> {
    const TOPIC: &'static str = "input/text";
}

impl EncodeMessage for Text<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().bytes(self.text.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Text<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            text: reader.read_str_rest()?,
        })
    }
}
