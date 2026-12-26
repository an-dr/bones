use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// How one `ai/request` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Result<'a> {
    /// The endpoint that asked.
    pub requester: &'a str,
    /// The request this answers.
    pub request_id: u32,
    /// A JSON object with one member, named after the kind of answer.
    pub result: &'a str,
}

impl Message for Result<'_> {
    const TOPIC: &'static str = "ai/result";
}

impl EncodeMessage for Result<'_> {
    fn encode(&self) -> Vec<u8> {
        let writer = Writer::new().str(self.requester).u32(self.request_id);
        writer.bytes(self.result.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for Result<'a> {
    fn decode(payload: &'a [u8]) -> std::result::Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            requester: reader.read_str()?,
            request_id: reader.read_u32()?,
            result: reader.read_str_rest()?,
        })
    }
}
