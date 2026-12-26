//! `window-manager/*`: the desktop's windows, monitors, global hotkeys,
//! overlays, and popup menus, as the `window-manager` native module reports
//! and controls them (ADR-053).
//!
//! The module publishes what happens to windows and monitors, hotkey presses,
//! badge clicks, and menu choices. It acts on requests to move, focus,
//! minimize, or restore a window, to register hotkeys, and to draw overlays
//! and menus. A direct send to [`ENDPOINT`] answers with a [`Snapshot`].
//!
//! - Ids are `u32`: window and monitor handles on every supported platform
//!   fit, and `0` means "none".
//! - Rectangles and points are written inline as named fields, so a message
//!   with two of them names each: `x, y, w, h`, `requested_x, …`, `cursor_x,
//!   cursor_y`.

mod events;
mod requests;
mod shapes;
mod snapshot;

pub use events::{
    DragEnded, DragStarted, Dragging, HotkeyPressed, MenuChosen, MonitorsChanged, OverlayClicked,
    WindowClosed, WindowFocused, WindowMaximized, WindowMinimized, WindowMoved, WindowOpened,
    WindowSettled,
};
pub use requests::{
    ClearOverlay, Focus, Menu, MenuItem, Minimize, Move, RegisterHotkey, Restore, SetOverlay,
    Trace, UnregisterHotkey,
};
pub use shapes::{Monitor, Point, Rect, Window};
pub use snapshot::{Capabilities, Snapshot};

/// The bus endpoint the `window-manager` native module registers under: the
/// sender of everything it publishes, and the target of the snapshot query.
pub const ENDPOINT: &str = "window-manager";

#[cfg(test)]
mod tests;
