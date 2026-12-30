/// Every message on the bus (Docs: Messaging design).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    /// What the message is about, such as `core/tick`.
    pub topic: String,
    /// The endpoint that sent it.
    pub sender: String,
    /// The encoded message.
    pub payload: Vec<u8>,
}
