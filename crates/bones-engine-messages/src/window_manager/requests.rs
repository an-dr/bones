//! What the module acts on.

use super::events::window_id_message;
use super::shapes::{count, Point, Rect};
use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

window_id_message!(
    /// Gives a window the keyboard focus, bringing it to the front.
    Focus,
    "window-manager/focus"
);
window_id_message!(
    /// Minimizes a window without moving the focus.
    Minimize,
    "window-manager/minimize"
);
window_id_message!(
    /// Shows a minimized or maximized window at its normal size, without
    /// giving it the focus.
    Restore,
    "window-manager/restore"
);

/// Moves and resizes a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// The window.
    pub id: u32,
    /// The frame to give it.
    pub rect: Rect,
    /// Also bring it to the front.
    pub raise: bool,
    /// Milliseconds to wait first; `0` moves it at once.
    pub delay: u32,
}

impl Message for Move {
    const TOPIC: &'static str = "window-manager/move";
}

impl EncodeMessage for Move {
    fn encode(&self) -> Vec<u8> {
        self.rect
            .write(Writer::new().u32(self.id))
            .u8(self.raise as u8)
            .u32(self.delay)
            .finish()
    }
}

impl DecodeMessage<'_> for Move {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let rect = Rect::read(&mut reader)?;
        let raise = reader.read_u8()? != 0;
        let delay = reader.read_u32()?;
        reader.finish()?;
        Ok(Self {
            id,
            rect,
            raise,
            delay,
        })
    }
}

/// Turns the module's trace file on or off for the sender; the module records
/// what it sees and does while any sender has it on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trace {
    /// On or off.
    pub on: bool,
}

impl Message for Trace {
    const TOPIC: &'static str = "window-manager/trace";
}

impl EncodeMessage for Trace {
    fn encode(&self) -> Vec<u8> {
        Writer::new().u8(self.on as u8).finish()
    }
}

impl DecodeMessage<'_> for Trace {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let on = reader.read_u8()? != 0;
        reader.finish()?;
        Ok(Self { on })
    }
}

/// Registers a global hotkey for the sender, or replaces its keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterHotkey<'a> {
    /// The sender's name for it, echoed by `window-manager/hotkey-pressed`.
    pub id: &'a str,
    /// Such as `alt+shift+left` or `capslock`.
    pub keys: &'a str,
}

impl Message for RegisterHotkey<'_> {
    const TOPIC: &'static str = "window-manager/register-hotkey";
}

impl EncodeMessage for RegisterHotkey<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().str(self.id).str(self.keys).finish()
    }
}

impl<'a> DecodeMessage<'a> for RegisterHotkey<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_str()?;
        let keys = reader.read_str()?;
        reader.finish()?;
        Ok(Self { id, keys })
    }
}

/// A message naming one thing the sender registered, by its id.
macro_rules! own_id_message {
    ($(#[$doc:meta])* $name:ident, $topic:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name<'a> {
            /// The sender's id for it.
            pub id: &'a str,
        }

        impl Message for $name<'_> {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name<'_> {
            fn encode(&self) -> Vec<u8> {
                Writer::new().str(self.id).finish()
            }
        }

        impl<'a> DecodeMessage<'a> for $name<'a> {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                let mut reader = Reader::new(payload);
                let id = reader.read_str()?;
                reader.finish()?;
                Ok(Self { id })
            }
        }
    };
}

own_id_message!(
    /// Removes one of the sender's hotkeys.
    UnregisterHotkey,
    "window-manager/unregister-hotkey"
);
own_id_message!(
    /// Removes one of the sender's overlays.
    ClearOverlay,
    "window-manager/clear-overlay"
);

/// Draws or replaces one of the sender's overlays: a border, optionally with
/// a translucent fill, or a round badge, above the windows, taking no input
/// but a badge's click.
#[derive(Debug, Clone, PartialEq)]
pub struct SetOverlay<'a> {
    /// The sender's id for it.
    pub id: &'a str,
    /// Where, in screen pixels; a height of `0` draws a horizontal line.
    pub rect: Rect,
    /// `#rrggbb`.
    pub color: &'a str,
    /// Border thickness in pixels.
    pub width: i32,
    /// Opacity of a fill inside the border, `0` to `1`; `0` draws none.
    pub fill: f32,
    /// Corner radius of the border's inner edge; `0` is square.
    pub radius: i32,
    /// Text in a filled circle that takes clicks, reported as
    /// `window-manager/overlay-clicked`; `""` draws a border instead.
    pub badge: &'a str,
    /// The window it sits just above, so windows in front of that window
    /// cover it too; `0` floats it above every window.
    pub attach: u32,
    /// Fades a new border in over this many milliseconds; `0` shows it at
    /// once. A later update leaves a running fade alone.
    pub fade_in: u32,
}

impl Message for SetOverlay<'_> {
    const TOPIC: &'static str = "window-manager/set-overlay";
}

impl EncodeMessage for SetOverlay<'_> {
    fn encode(&self) -> Vec<u8> {
        self.rect
            .write(Writer::new().str(self.id))
            .str(self.color)
            .i32(self.width)
            .f32(self.fill)
            .i32(self.radius)
            .str(self.badge)
            .u32(self.attach)
            .u32(self.fade_in)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for SetOverlay<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            id: reader.read_str()?,
            rect: Rect::read(&mut reader)?,
            color: reader.read_str()?,
            width: reader.read_i32()?,
            fill: reader.read_f32()?,
            radius: reader.read_i32()?,
            badge: reader.read_str()?,
            attach: reader.read_u32()?,
            fade_in: reader.read_u32()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

/// One entry of a popup menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem<'a> {
    /// Echoed by `window-manager/menu-chosen` when picked.
    pub id: u32,
    /// The text shown.
    pub label: &'a str,
    /// Marked as the current choice.
    pub checked: bool,
    /// The window the entry stands for, whose icon and program it shows;
    /// `0` for none.
    pub window: u32,
}

/// Opens a popup menu for the sender at a screen position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu<'a> {
    /// The sender's id for it.
    pub id: &'a str,
    /// Where its top-left corner goes.
    pub at: Point,
    /// `#rrggbb` marking the checked entry and the one under the pointer;
    /// `""` for the desktop's own.
    pub accent: &'a str,
    /// The entries, top to bottom.
    pub items: Vec<MenuItem<'a>>,
}

impl Message for Menu<'_> {
    const TOPIC: &'static str = "window-manager/menu";
}

impl EncodeMessage for Menu<'_> {
    fn encode(&self) -> Vec<u8> {
        let mut writer = self
            .at
            .write(Writer::new().str(self.id))
            .str(self.accent)
            .u16(count(self.items.len(), "menu entries"));
        for item in &self.items {
            writer = writer
                .u32(item.id)
                .str(item.label)
                .u8(item.checked as u8)
                .u32(item.window);
        }
        writer.finish()
    }
}

impl<'a> DecodeMessage<'a> for Menu<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_str()?;
        let at = Point::read(&mut reader)?;
        let accent = reader.read_str()?;
        let n = reader.read_u16()?;
        let items = (0..n)
            .map(|_| {
                Ok(MenuItem {
                    id: reader.read_u32()?,
                    label: reader.read_str()?,
                    checked: reader.read_u8()? != 0,
                    window: reader.read_u32()?,
                })
            })
            .collect::<Result<Vec<_>, DecodeError>>()?;
        reader.finish()?;
        Ok(Self {
            id,
            at,
            accent,
            items,
        })
    }
}
