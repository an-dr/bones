/// Where a local player's input comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Device {
    /// Every device.
    Any,
    /// The keyboard and mouse.
    Keyboard,
    /// The nth gamepad, from 1, in the order they connected.
    Pad(usize),
}

impl Device {
    /// Reads `any`, `keyboard`, or `pad:<n>`.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "any" => Ok(Self::Any),
            "keyboard" => Ok(Self::Keyboard),
            _ => text
                .strip_prefix("pad:")
                .and_then(|number| number.parse().ok())
                .filter(|&number: &usize| number > 0)
                .map(Self::Pad)
                .ok_or_else(|| format!("`{text}` is not `any`, `keyboard`, or `pad:<n>`")),
        }
    }
}
