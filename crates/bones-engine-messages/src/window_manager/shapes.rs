use crate::{DecodeError, Reader, Writer};

/// A rectangle in screen pixels: the visible frame of a window, without
/// invisible borders, or a monitor's area.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
}

impl Rect {
    pub(crate) fn write(self, writer: Writer) -> Writer {
        writer.i32(self.x).i32(self.y).i32(self.w).i32(self.h)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            x: reader.read_i32()?,
            y: reader.read_i32()?,
            w: reader.read_i32()?,
            h: reader.read_i32()?,
        })
    }
}

/// A screen position in pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Point {
    /// From the left of the virtual screen.
    pub x: i32,
    /// From the top of the virtual screen.
    pub y: i32,
}

impl Point {
    pub(crate) fn write(self, writer: Writer) -> Writer {
        writer.i32(self.x).i32(self.y)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            x: reader.read_i32()?,
            y: reader.read_i32()?,
        })
    }
}

/// One top-level application window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window<'a> {
    /// Stable while the window exists.
    pub id: u32,
    /// The title bar text.
    pub title: &'a str,
    /// The program's window class, or app id on Wayland.
    pub class: &'a str,
    /// The visible frame.
    pub rect: Rect,
    /// The monitor holding most of it.
    pub monitor: u32,
    /// Minimized to the taskbar or dock.
    pub minimized: bool,
    /// Maximized by the user or the program.
    pub maximized: bool,
}

impl<'a> Window<'a> {
    pub(crate) fn write(&self, writer: Writer) -> Writer {
        self.rect
            .write(writer.u32(self.id).str(self.title).str(self.class))
            .u32(self.monitor)
            .u8(self.minimized as u8)
            .u8(self.maximized as u8)
    }

    pub(crate) fn read(reader: &mut Reader<'a>) -> Result<Self, DecodeError> {
        Ok(Self {
            id: reader.read_u32()?,
            title: reader.read_str()?,
            class: reader.read_str()?,
            rect: Rect::read(reader)?,
            monitor: reader.read_u32()?,
            minimized: reader.read_u8()? != 0,
            maximized: reader.read_u8()? != 0,
        })
    }
}

/// One monitor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Monitor {
    /// Stable while the monitor is connected.
    pub id: u32,
    /// The whole monitor.
    pub rect: Rect,
    /// The part panels and taskbars leave free.
    pub work: Rect,
    /// How round the desktop draws window corners here, in pixels; `0` where
    /// corners are square.
    pub corner_radius: i32,
}

impl Monitor {
    pub(crate) fn write(&self, writer: Writer) -> Writer {
        self.work
            .write(self.rect.write(writer.u32(self.id)))
            .i32(self.corner_radius)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            id: reader.read_u32()?,
            rect: Rect::read(reader)?,
            work: Rect::read(reader)?,
            corner_radius: reader.read_i32()?,
        })
    }
}

/// A list's length as the `u16` count the wire format frames it with.
pub(crate) fn count(len: usize, what: &str) -> u16 {
    len.try_into()
        .unwrap_or_else(|_| panic!("more than 65535 {what} in one message"))
}
