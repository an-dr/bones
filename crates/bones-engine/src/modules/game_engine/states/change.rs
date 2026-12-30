/// A state that left or joined the stack.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Change {
    /// It left.
    Exited(String),
    /// It joined.
    Entered(String),
}
