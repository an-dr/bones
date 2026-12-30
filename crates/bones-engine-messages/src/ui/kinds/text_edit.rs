use crate::ui::WidgetProps;
use crate::{DecodeError, Reader, Writer};

/// A text field. Kind `"text-edit"`; an edit reports `Changed` with its id
/// and the whole new text.
///
/// - `TextEdit::new(text)` has one line, and Enter reports `Submitted`.
/// - `TextEdit::multiline(text)` has several, and Enter adds one.
///
/// Then `.hint(...)`, `.disabled(...)`, `.focused(true)`, `.error(...)`,
/// `.rows(...)`, or `.monospace(true)` as needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    /// The field's current text.
    pub text: String,
    /// Shown greyed while the field is empty; empty for none.
    pub hint: String,
    /// Drawn greyed out and cannot be edited.
    pub disabled: bool,
    /// Takes the keyboard focus, as a dialog's first field does.
    pub focused: bool,
    /// Why the text is refused: the field draws a red outline and shows this
    /// below it. Empty while the text is valid.
    pub error: String,
    /// 0 for a field of one line; otherwise the field holds several lines,
    /// and this many are its smallest height.
    pub rows: u32,
    /// Drawn in the font whose characters all have one width.
    pub monospace: bool,
}

impl TextEdit {
    /// An enabled, unfocused field of one line holding `text`, with no hint.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            hint: String::new(),
            disabled: false,
            focused: false,
            error: String::new(),
            rows: 0,
            monospace: false,
        }
    }

    /// A field of several lines holding `text`, at least four lines high.
    pub fn multiline(text: impl Into<String>) -> Self {
        Self::new(text).rows(4)
    }

    /// Makes the field at least `rows` lines high; it grows with its text. 0
    /// makes it a field of one line.
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows;
        self
    }

    /// Gives every character one width when `monospace`, for code.
    pub fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    /// Shows `hint` while the field is empty.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    /// Greys the field out when `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the text as refused, for `error`; empty clears it.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = error.into();
        self
    }

    /// Gives the field the keyboard focus when `focused`.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
}

impl WidgetProps for TextEdit {
    const KIND: &'static str = "text-edit";

    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(&self.text)
            .str(&self.hint)
            .u8(u8::from(self.disabled))
            .u8(u8::from(self.focused))
            .str(&self.error)
            .u32(self.rows)
            .u8(u8::from(self.monospace))
            .finish()
    }

    fn decode(props: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(props);
        let edit = Self {
            text: reader.read_str()?.to_owned(),
            hint: reader.read_str()?.to_owned(),
            disabled: reader.read_u8()? != 0,
            focused: reader.read_u8()? != 0,
            error: reader.read_str()?.to_owned(),
            rows: reader.read_u32()?,
            monospace: reader.read_u8()? != 0,
        };
        reader.finish()?;
        Ok(edit)
    }
}
