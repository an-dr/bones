//! The application's tray icon (ADR-052), on SDL's own tray API, so it
//! works wherever SDL has one: the Windows notification area, the macOS menu
//! bar, and on Linux any desktop with StatusNotifierItem support through
//! AppIndicator, which SDL loads at run time.
//!
//! The icon and its first tooltip are fixed when the module is built. The
//! menu comes over the bus: whoever owns it publishes `tray/menu`, and a pick
//! is published as `tray/selected`. Where the desktop has no tray, the module
//! logs it once and does nothing, so an application never depends on it.

mod icon;
mod sdl_tray;
mod tray_module;

pub use tray_module::Tray;

#[cfg(test)]
mod tests;
