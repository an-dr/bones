/// What a character touches after moving.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Contacts {
    /// Standing on something.
    pub floor: bool,
    /// Pressed against something above.
    pub ceiling: bool,
    /// Pressed against something to the left.
    pub left: bool,
    /// Pressed against something to the right.
    pub right: bool,
}
