/// A state that left or joined the stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// It left.
    Exited(String),
    /// It joined.
    Entered(String),
}
