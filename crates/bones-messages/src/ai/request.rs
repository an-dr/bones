use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Asks the ai module for one operation; answered on `ai/result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a> {
    /// Chosen by the caller, echoed on the result.
    pub request_id: u32,
    /// A JSON object whose `action` names the operation.
    pub request: &'a str,
}

impl Message for Request<'_> {
    const TOPIC: &'static str = "ai/request";
}

impl EncodeMessage for Request<'_> {
    fn encode(&self) -> Vec<u8> {
        let writer = Writer::new().u32(self.request_id);
        writer.bytes(self.request.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Request<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            request_id: reader.read_u32()?,
            request: reader.read_str_rest()?,
        })
    }
}
