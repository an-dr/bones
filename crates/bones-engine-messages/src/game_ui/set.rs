use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Sets a value that one of the sender's screens binds by name. A value
/// may be set before the screen is shown; it applies when it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Set<'a> {
    /// The screen the value belongs to.
    pub screen: &'a str,
    /// The binding name, such as `player.lives`.
    pub name: &'a str,
    /// The value.
    pub value: Value<'a>,
}

/// A bound value.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Value<'a> {
    /// A bool, for `visible` and `disabled`.
    Bool(bool),
    /// A number, for text, bars, and counts.
    Number(f32),
    /// Text.
    Text(&'a str),
    /// A list of records for a `list` node, as a JSON array of objects
    /// whose fields are booleans, numbers, or strings.
    List(&'a str),
}

impl Message for Set<'_> {
    const TOPIC: &'static str = "game-ui/set";
}

impl EncodeMessage for Set<'_> {
    fn encode(&self) -> Vec<u8> {
        let writer = Writer::new().str(self.screen).str(self.name);
        match self.value {
            Value::Bool(value) => writer.u8(0).u8(u8::from(value)),
            Value::Number(value) => writer.u8(1).f32(value),
            Value::Text(text) => writer.u8(2).bytes(text.as_bytes()),
            Value::List(json) => writer.u8(3).bytes(json.as_bytes()),
        }
        .finish()
    }
}

impl<'a> DecodeMessage<'a> for Set<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let screen = reader.read_str()?;
        let name = reader.read_str()?;
        let value = match reader.read_u8()? {
            0 => {
                let value = reader.read_u8()? != 0;
                reader.finish()?;
                Value::Bool(value)
            }
            1 => {
                let value = reader.read_f32()?;
                reader.finish()?;
                Value::Number(value)
            }
            2 => Value::Text(reader.read_str_rest()?),
            3 => Value::List(reader.read_str_rest()?),
            tag => {
                return Err(DecodeError::InvalidTag {
                    message: "game-ui value",
                    tag,
                })
            }
        };
        Ok(Self {
            screen,
            name,
            value,
        })
    }
}
