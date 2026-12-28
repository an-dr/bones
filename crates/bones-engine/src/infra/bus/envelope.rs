/// Every message on the bus (Docs: Messaging design). TODO: `correlation` stays
/// unused — synchronous send's (ADR-010) reply is the call's return value,
/// not a separate correlated message; kept for a future async pattern that
/// needs one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    /// What the message is about, such as `core/tick`.
    pub topic: String,
    /// The endpoint that sent it.
    pub sender: String,
    /// Reserved: nothing sets it.
    pub correlation: Option<u64>,
    /// The encoded message.
    pub payload: Vec<u8>,
}
