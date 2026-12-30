use crate::{DecodeError, Reader, Writer};

/// A direct send to [`super::ENDPOINT`] about the sender's own state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Request<'a> {
    /// Asks for the saved state; answered with [`super::Reply::State`].
    Load,
    /// Replaces the saved state with these bytes, which are opaque to the
    /// engine; answered with [`super::Reply::Saved`].
    Save(&'a [u8]),
}

impl<'a> Request<'a> {
    /// The payload of the send.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Load => Writer::new().u8(0).finish(),
            Self::Save(bytes) => Writer::new().u8(1).bytes(bytes).finish(),
        }
    }

    /// Reads the payload of a send.
    pub fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        match reader.read_u8()? {
            0 => {
                reader.finish()?;
                Ok(Self::Load)
            }
            1 => Ok(Self::Save(reader.read_rest())),
            tag => Err(DecodeError::InvalidTag {
                message: "persistence request",
                tag,
            }),
        }
    }
}
