/// The modifier keys held while another key was pressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Either Ctrl key.
    pub ctrl: bool,
    /// Either Alt key, Option on a Mac.
    pub alt: bool,
    /// Either Shift key.
    pub shift: bool,
    /// Command on a Mac; never set elsewhere.
    pub command: bool,
}

impl Modifiers {
    /// Whether the key of shortcuts such as Save is held: Ctrl on Windows
    /// and Linux, Command on a Mac. An extension does not know which system
    /// it runs on, so Ctrl counts on a Mac too.
    pub fn primary(self) -> bool {
        self.ctrl || self.command
    }

    /// Whether none is held.
    pub fn is_none(self) -> bool {
        self == Self::default()
    }
}
