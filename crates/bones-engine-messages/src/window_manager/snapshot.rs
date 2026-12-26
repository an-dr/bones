use super::shapes::{count, Monitor, Window};
use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// What the module can do on this desktop. A guest checks before relying on
/// a request; one the desktop does not allow is ignored.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// Report windows and what happens to them.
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

/// The answer to a direct send to the `window-manager` endpoint: everything
/// at once, for a guest starting up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot<'a> {
    /// What the module can do here.
    pub capabilities: Capabilities,
    /// The backend in use, such as `windows`, `x11`, `kde`, or `cosmic`, or
    /// `none` with every capability off.
    pub platform: &'a str,
    /// Every top-level window, minimized ones included.
    pub windows: Vec<Window<'a>>,
    /// Every monitor.
    pub monitors: Vec<Monitor>,
    /// The focused window, or `0` for none.
    pub focused: u32,
}

impl Message for Snapshot<'_> {
    const TOPIC: &'static str = "window-manager/snapshot";
}

impl EncodeMessage for Snapshot<'_> {
    fn encode(&self) -> Vec<u8> {
        let c = self.capabilities;
        let mut writer = Writer::new();
        for flag in [
            c.list,
            c.move_windows,
            c.focus,
            c.minimize,
            c.hotkeys,
            c.overlays,
            c.menus,
        ] {
            writer = writer.u8(flag as u8);
        }
        writer = writer
            .str(self.platform)
            .u16(count(self.windows.len(), "windows"));
        for window in &self.windows {
            writer = window.write(writer);
        }
        writer = writer.u16(count(self.monitors.len(), "monitors"));
        for monitor in &self.monitors {
            writer = monitor.write(writer);
        }
        writer.u32(self.focused).finish()
    }
}

impl<'a> DecodeMessage<'a> for Snapshot<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let mut flag = || reader.read_u8().map(|b| b != 0);
        let capabilities = Capabilities {
            list: flag()?,
            move_windows: flag()?,
            focus: flag()?,
            minimize: flag()?,
            hotkeys: flag()?,
            overlays: flag()?,
            menus: flag()?,
        };
        let platform = reader.read_str()?;
        let n = reader.read_u16()?;
        let windows = (0..n)
            .map(|_| Window::read(&mut reader))
            .collect::<Result<Vec<_>, _>>()?;
        let n = reader.read_u16()?;
        let monitors = (0..n)
            .map(|_| Monitor::read(&mut reader))
            .collect::<Result<Vec<_>, _>>()?;
        let focused = reader.read_u32()?;
        reader.finish()?;
        Ok(Self {
            capabilities,
            platform,
            windows,
            monitors,
            focused,
        })
    }
}
