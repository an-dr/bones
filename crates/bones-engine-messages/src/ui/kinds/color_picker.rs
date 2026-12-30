use crate::ui::WidgetProps;
use crate::{DecodeError, Reader, Writer};

/// A colour swatch that opens a picker. Kind `"color-picker"`; a change
/// reports `Changed` with the new colour as `#rrggbb`, or `#rrggbbaa` when
/// `alpha` is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorPicker {
    /// `#rrggbb` or `#rrggbbaa`; an unreadable colour shows as black.
    pub color: String,
    /// Offer an opacity slider as well.
    pub alpha: bool,
}

impl ColorPicker {
    /// A swatch of `color`, `#rrggbb`, without an opacity slider.
    pub fn new(color: impl Into<String>) -> Self {
        Self {
            color: color.into(),
            alpha: false,
        }
    }

    /// Offers an opacity slider when `alpha`.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }
}

impl WidgetProps for ColorPicker {
    const KIND: &'static str = "color-picker";

    fn encode(&self) -> Vec<u8> {
        Writer::new().str(&self.color).u8(self.alpha as u8).finish()
    }

    fn decode(props: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(props);
        let color = reader.read_str()?.to_string();
        let alpha = reader.read_u8()? != 0;
        reader.finish()?;
        Ok(Self { color, alpha })
    }
}
