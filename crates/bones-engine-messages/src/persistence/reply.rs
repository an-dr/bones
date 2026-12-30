use crate::{DecodeError, Reader, Writer};

/// The answer to a [`super::Request`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reply<'a> {
    /// The saved state; empty when nothing was saved.
    State(&'a [u8]),
    /// The state was written.
    Saved,
    /// The state could not be read or written, with the reason.
    Failed(&'a str),
}

impl<'a> Reply<'a> {
    /// The payload of the answer.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::State(bytes) => Writer::new().u8(0).bytes(bytes).finish(),
            Self::Saved => Writer::new().u8(1).finish(),
            Self::Failed(reason) => Writer::new().u8(2).bytes(reason.as_bytes()).finish(),
        }
    }

    /// Reads the payload of an answer.
    pub fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        match reader.read_u8()? {
            0 => Ok(Self::State(reader.read_rest())),
            1 => {
                reader.finish()?;
                Ok(Self::Saved)
            }
            2 => Ok(Self::Failed(reader.read_str_rest()?)),
            tag => Err(DecodeError::InvalidTag {
                message: "persistence reply",
                tag,
            }),
        }
    }

    /// The state this answers a load with, or why there is none.
    pub fn into_state(self) -> Result<Vec<u8>, String> {
        match self {
            Self::State(bytes) => Ok(bytes.to_vec()),
            Self::Failed(reason) => Err(reason.to_owned()),
            Self::Saved => Err("a load was answered as a save".to_owned()),
        }
    }

    /// Whether this answers a save with success, or why not.
    pub fn into_saved(self) -> Result<(), String> {
        match self {
            Self::Saved => Ok(()),
            Self::Failed(reason) => Err(reason.to_owned()),
            Self::State(_) => Err("a save was answered as a load".to_owned()),
        }
    }
}
