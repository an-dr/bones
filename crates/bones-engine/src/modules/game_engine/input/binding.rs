/// One input an action can be bound to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Binding {
    /// A key, by its `input/key-down` name.
    Key(String),
    /// A gamepad button, by its `input/gamepad-button-down` name.
    Pad(String),
    /// One direction of a gamepad axis: `true` is the positive side.
    Axis(String, bool),
}

impl Binding {
    /// Reads `Space`, `pad:a`, or `axis:leftx:-`.
    pub fn parse(text: &str) -> Result<Self, String> {
        if let Some(button) = text.strip_prefix("pad:") {
            if button.is_empty() {
                return Err(format!("`{text}` names no button"));
            }
            return Ok(Self::Pad(button.to_string()));
        }
        if let Some(rest) = text.strip_prefix("axis:") {
            let (axis, sign) = rest
                .rsplit_once(':')
                .ok_or_else(|| format!("`{text}` needs a direction, `:+` or `:-`"))?;
            let positive = match sign {
                "+" => true,
                "-" => false,
                _ => return Err(format!("`{text}`: the direction is `+` or `-`")),
            };
            if axis.is_empty() {
                return Err(format!("`{text}` names no axis"));
            }
            return Ok(Self::Axis(axis.to_string(), positive));
        }
        if text.is_empty() {
            return Err("an empty binding".to_string());
        }
        Ok(Self::Key(text.to_string()))
    }

    /// The text form [`Self::parse`] reads.
    pub fn text(&self) -> String {
        match self {
            Self::Key(key) => key.clone(),
            Self::Pad(button) => format!("pad:{button}"),
            Self::Axis(axis, true) => format!("axis:{axis}:+"),
            Self::Axis(axis, false) => format!("axis:{axis}:-"),
        }
    }
}
