use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// The answer to one request, published on the topic of the one who asked:
/// see [`reply_topic`].
///
/// `accepted` separates "there is no answer" from "the answer is empty",
/// which the two string fields cannot do alone. A cancelled file dialog, a
/// URL holding nothing, and a missing file are all ordinary outcomes: they
/// answer `accepted: false` with an empty `error`. Only a genuine failure
/// carries `error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reply<'a> {
    /// The `request_id` of the request this answers.
    pub request_id: u32,
    /// Whether the action produced an answer.
    pub accepted: bool,
    /// Clipboard text, chosen path, or encoded fetch body.
    pub value: &'a str,
    /// Failure and remedy; empty for success or cancellation.
    pub error: &'a str,
}

impl Message for Reply<'_> {
    const TOPIC: &'static str = "os/reply";
}

impl EncodeMessage for Reply<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.request_id)
            .u8(u8::from(self.accepted))
            .str(self.value)
            .str(self.error)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Reply<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let request_id = reader.read_u32()?;
        let accepted = match reader.read_u8()? {
            0 => false,
            1 => true,
            tag => {
                return Err(DecodeError::InvalidTag {
                    message: "os reply accepted",
                    tag,
                })
            }
        };
        let value = reader.read_str()?;
        let error = reader.read_str()?;
        reader.finish()?;
        Ok(Self {
            request_id,
            accepted,
            value,
            error,
        })
    }
}

/// The topic that carries the answers to `requester`: `os/<requester>/reply`.
///
/// `requester` is the name the host stamps on what the asking module or
/// extension publishes.
pub fn reply_topic(requester: &str) -> String {
    format!("os/{requester}/reply")
}
