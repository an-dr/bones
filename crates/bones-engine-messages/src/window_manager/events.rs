//! What the module publishes.

use super::shapes::{count, Monitor, Point, Rect, Window};
use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// A message whose only field is a window id.
macro_rules! window_id_message {
    ($(#[$doc:meta])* $name:ident, $topic:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name {
            /// The window.
            pub id: u32,
        }

        impl Message for $name {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name {
            fn encode(&self) -> Vec<u8> {
                Writer::new().u32(self.id).finish()
            }
        }

        impl DecodeMessage<'_> for $name {
            fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
                let mut reader = Reader::new(payload);
                let id = reader.read_u32()?;
                reader.finish()?;
                Ok(Self { id })
            }
        }
    };
}

pub(crate) use window_id_message;

window_id_message!(
    /// A window closed.
    WindowClosed,
    "window-manager/window-closed"
);
window_id_message!(
    /// A window took the keyboard focus.
    WindowFocused,
    "window-manager/window-focused"
);
window_id_message!(
    /// A window was minimized.
    WindowMinimized,
    "window-manager/window-minimized"
);

/// A window appeared, or came back from being minimized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowOpened<'a> {
    /// The window as it is now.
    pub window: Window<'a>,
}

impl Message for WindowOpened<'_> {
    const TOPIC: &'static str = "window-manager/window-opened";
}

impl EncodeMessage for WindowOpened<'_> {
    fn encode(&self) -> Vec<u8> {
        self.window.write(Writer::new()).finish()
    }
}

impl<'a> DecodeMessage<'a> for WindowOpened<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let window = Window::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { window })
    }
}

/// A window's position or size changed, for any reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowMoved {
    /// The window.
    pub id: u32,
    /// Its frame now.
    pub rect: Rect,
}

impl Message for WindowMoved {
    const TOPIC: &'static str = "window-manager/window-moved";
}

impl EncodeMessage for WindowMoved {
    fn encode(&self) -> Vec<u8> {
        self.rect.write(Writer::new().u32(self.id)).finish()
    }
}

impl DecodeMessage<'_> for WindowMoved {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let rect = Rect::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { id, rect })
    }
}

/// The frame a window took after a requested move, sent whether or not it
/// matches the request: a window may refuse a size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSettled {
    /// The window.
    pub id: u32,
    /// The frame it took.
    pub rect: Rect,
    /// The frame it was asked to take.
    pub requested: Rect,
}

impl Message for WindowSettled {
    const TOPIC: &'static str = "window-manager/window-settled";
}

impl EncodeMessage for WindowSettled {
    fn encode(&self) -> Vec<u8> {
        self.requested
            .write(self.rect.write(Writer::new().u32(self.id)))
            .finish()
    }
}

impl DecodeMessage<'_> for WindowSettled {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let rect = Rect::read(&mut reader)?;
        let requested = Rect::read(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            id,
            rect,
            requested,
        })
    }
}

/// A window was maximized or restored from maximized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowMaximized {
    /// The window.
    pub id: u32,
    /// Whether it is maximized now.
    pub maximized: bool,
}

impl Message for WindowMaximized {
    const TOPIC: &'static str = "window-manager/window-maximized";
}

impl EncodeMessage for WindowMaximized {
    fn encode(&self) -> Vec<u8> {
        Writer::new().u32(self.id).u8(self.maximized as u8).finish()
    }
}

impl DecodeMessage<'_> for WindowMaximized {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let maximized = reader.read_u8()? != 0;
        reader.finish()?;
        Ok(Self { id, maximized })
    }
}

/// The user started dragging or resizing a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragStarted {
    /// The window.
    pub id: u32,
    /// The pointer.
    pub cursor: Point,
}

impl Message for DragStarted {
    const TOPIC: &'static str = "window-manager/drag-started";
}

impl EncodeMessage for DragStarted {
    fn encode(&self) -> Vec<u8> {
        self.cursor.write(Writer::new().u32(self.id)).finish()
    }
}

impl DecodeMessage<'_> for DragStarted {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let cursor = Point::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { id, cursor })
    }
}

/// A drag or resize in progress, at most once a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dragging {
    /// The window.
    pub id: u32,
    /// Its frame now.
    pub rect: Rect,
    /// The pointer.
    pub cursor: Point,
}

impl Message for Dragging {
    const TOPIC: &'static str = "window-manager/dragging";
}

impl EncodeMessage for Dragging {
    fn encode(&self) -> Vec<u8> {
        self.cursor
            .write(self.rect.write(Writer::new().u32(self.id)))
            .finish()
    }
}

impl DecodeMessage<'_> for Dragging {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let rect = Rect::read(&mut reader)?;
        let cursor = Point::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { id, rect, cursor })
    }
}

/// The user ended a drag or resize.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragEnded {
    /// The window.
    pub id: u32,
    /// Its frame at the drop.
    pub rect: Rect,
    /// The pointer at the drop.
    pub cursor: Point,
}

impl Message for DragEnded {
    const TOPIC: &'static str = "window-manager/drag-ended";
}

impl EncodeMessage for DragEnded {
    fn encode(&self) -> Vec<u8> {
        self.cursor
            .write(self.rect.write(Writer::new().u32(self.id)))
            .finish()
    }
}

impl DecodeMessage<'_> for DragEnded {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let id = reader.read_u32()?;
        let rect = Rect::read(&mut reader)?;
        let cursor = Point::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { id, rect, cursor })
    }
}

/// The monitors changed: one was connected, removed, moved, or rescaled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorsChanged {
    /// Every monitor now.
    pub monitors: Vec<Monitor>,
}

impl Message for MonitorsChanged {
    const TOPIC: &'static str = "window-manager/monitors-changed";
}

impl EncodeMessage for MonitorsChanged {
    fn encode(&self) -> Vec<u8> {
        let mut writer = Writer::new().u16(count(self.monitors.len(), "monitors"));
        for monitor in &self.monitors {
            writer = monitor.write(writer);
        }
        writer.finish()
    }
}

impl DecodeMessage<'_> for MonitorsChanged {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let n = reader.read_u16()?;
        let monitors = (0..n)
            .map(|_| Monitor::read(&mut reader))
            .collect::<Result<Vec<_>, _>>()?;
        reader.finish()?;
        Ok(Self { monitors })
    }
}

/// A message naming one thing a guest registered: its endpoint and the id it
/// chose.
macro_rules! owned_id_message {
    ($(#[$doc:meta])* $name:ident, $topic:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name<'a> {
            /// The endpoint that registered it.
            pub owner: &'a str,
            /// The id it chose.
            pub id: &'a str,
        }

        impl Message for $name<'_> {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name<'_> {
            fn encode(&self) -> Vec<u8> {
                Writer::new().str(self.owner).str(self.id).finish()
            }
        }

        impl<'a> DecodeMessage<'a> for $name<'a> {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                let mut reader = Reader::new(payload);
                let owner = reader.read_str()?;
                let id = reader.read_str()?;
                reader.finish()?;
                Ok(Self { owner, id })
            }
        }
    };
}

owned_id_message!(
    /// A registered hotkey was pressed.
    HotkeyPressed,
    "window-manager/hotkey-pressed"
);
owned_id_message!(
    /// An overlay's badge was clicked.
    OverlayClicked,
    "window-manager/overlay-clicked"
);

/// A popup menu closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuChosen<'a> {
    /// The endpoint that opened it.
    pub owner: &'a str,
    /// The id it gave the menu.
    pub id: &'a str,
    /// The entry picked, or `None` when the menu was dismissed.
    pub item: Option<u32>,
}

impl Message for MenuChosen<'_> {
    const TOPIC: &'static str = "window-manager/menu-chosen";
}

impl EncodeMessage for MenuChosen<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.owner)
            .str(self.id)
            .u8(self.item.is_some() as u8)
            .u32(self.item.unwrap_or(0))
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for MenuChosen<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let owner = reader.read_str()?;
        let id = reader.read_str()?;
        let chosen = reader.read_u8()? != 0;
        let item = reader.read_u32()?;
        reader.finish()?;
        Ok(Self {
            owner,
            id,
            item: chosen.then_some(item),
        })
    }
}
