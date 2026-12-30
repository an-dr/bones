use super::Modifiers;
use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Published to the `Screen` owner when a key is pressed that no widget
/// uses.
///
/// - Without a focused widget, that is every key.
/// - With one, it is a function key or a combination with Ctrl, Alt, or
///   Command, except those the field uses itself: copy, cut, paste, select
///   all, undo, redo, and moving the cursor.
/// - A character typed with AltGr is text and never arrives here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPressed<'a> {
    /// The modifier keys held with it.
    pub modifiers: Modifiers,
    /// The key without its Shift: `S`, `1`, `F5`, `Escape`, `Left`, `Enter`,
    /// `Space`, `PageUp`, `Comma`, `Plus`.
    pub key: &'a str,
}

impl Message for KeyPressed<'_> {
    const TOPIC: &'static str = "ui/key";
}

impl EncodeMessage for KeyPressed<'_> {
    fn encode(&self) -> Vec<u8> {
        let Modifiers {
            ctrl,
            alt,
            shift,
            command,
        } = self.modifiers;
        Writer::new()
            .u8(u8::from(ctrl))
            .u8(u8::from(alt))
            .u8(u8::from(shift))
            .u8(u8::from(command))
            .bytes(self.key.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for KeyPressed<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let mut held = || match reader.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            tag => Err(DecodeError::InvalidTag {
                message: "ui key modifier",
                tag,
            }),
        };
        let modifiers = Modifiers {
            ctrl: held()?,
            alt: held()?,
            shift: held()?,
            command: held()?,
        };
        Ok(Self {
            modifiers,
            key: reader.read_str_rest()?,
        })
    }
}
