//! The module's own view of the desktop, which backends report in and act
//! on. `lib.rs` translates it to and from the `window-manager/*` messages.

/// A window or monitor id. Stable while the window exists.
pub type Id = u32;

/// Screen coordinates of the visible frame, without invisible borders.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub w: i32,
    /// The height.
    pub h: i32,
}

/// A screen position in real pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Point {
    /// Pixels from the left.
    pub x: i32,
    /// Pixels from the top.
    pub y: i32,
}

/// One window on the desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    /// Its id.
    pub id: Id,
    /// The text of its title bar.
    pub title: String,
    /// What the system calls its kind: the window class, or the application id.
    pub class: String,
    /// Its visible frame.
    pub rect: Rect,
    /// The monitor it is on.
    pub monitor: Id,
    /// Whether it is minimized.
    pub minimized: bool,
    /// Whether it is maximized.
    pub maximized: bool,
}

/// One monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    /// Its id.
    pub id: Id,
    /// The whole monitor.
    pub rect: Rect,
    /// The part not covered by taskbars.
    pub work: Rect,
    /// How round the system draws window corners here, in pixels: 8 scaled
    /// to the monitor on Windows 11, 0 where corners are square.
    pub corner_radius: i32,
}

/// What a backend can do on this desktop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// List windows and report their changes.
    pub list: bool,
    /// Move and resize windows.
    pub move_windows: bool,
    /// Give a window the focus.
    pub focus: bool,
    /// Minimize and restore windows.
    pub minimize: bool,
    /// Register global hotkeys.
    pub hotkeys: bool,
    /// Draw overlays.
    pub overlays: bool,
    /// Open popup menus.
    pub menus: bool,
}

/// The desktop at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// What the backend can do here.
    pub capabilities: Capabilities,
    /// The name of the desktop the backend drives.
    pub platform: String,
    /// Every window.
    pub windows: Vec<WindowInfo>,
    /// Every monitor.
    pub monitors: Vec<Monitor>,
    /// The window with the focus.
    pub focused: Option<Id>,
}

/// A border, optionally with a translucent fill, drawn above every window,
/// taking no input.
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    /// Where the overlay is drawn.
    pub rect: Rect,
    /// `#rrggbb`.
    pub color: String,
    /// The width of the border in pixels.
    pub width: i32,
    /// Opacity of a fill inside the border, 0 to 1; none or 0 draws no fill.
    pub fill: Option<f32>,
    /// Corner radius in pixels of the border's inner edge; 0 is square.
    pub radius: i32,
    /// Draws a filled circle in the rect with this text in it, which takes
    /// clicks and reports them as `desktop/overlay/clicked`; the border
    /// fields are ignored.
    pub badge: Option<String>,
    /// The window the overlay belongs to. The overlay sits just above that
    /// window in the stacking order, so windows in front of it cover the
    /// overlay too, instead of it floating over everything.
    pub attach: Option<Id>,
    /// A border only: fades it in from transparent over this many
    /// milliseconds. Later updates without it leave a running fade alone.
    pub fade_in: Option<u32>,
}

impl Overlay {
    /// The colour as red, green, blue; unreadable colours fall back to the default.
    pub fn rgb(&self) -> (u8, u8, u8) {
        let hex = self.color.trim_start_matches('#');
        let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
        match (channel(0), channel(2), channel(4)) {
            (Some(r), Some(g), Some(b)) if hex.len() == 6 => (r, g, b),
            _ => (0x00, 0xbc, 0xd4),
        }
    }
}

/// One entry of a popup menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// What [`super::RawEvent::Menu`] reports when it is chosen.
    pub id: u32,
    /// What the user reads.
    pub label: String,
    /// Whether it carries a check mark.
    pub checked: bool,
    /// The window the entry stands for, whose icon and program it shows.
    pub window: Option<Id>,
}
