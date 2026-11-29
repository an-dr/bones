//! `tray/*`: the application's tray icon menu (ADR-052).
//!
//! Whoever owns the menu publishes [`Menu`] to set the tooltip and entries;
//! the `tray` native module shows them and publishes [`Selected`] when the
//! user picks one. The icon itself is the composition's, fixed when the
//! module is built.

mod menu;
mod selected;

pub use menu::{Item, ItemKind, Menu};
pub use selected::Selected;

/// The bus endpoint name the `tray` native module registers under, and the
/// sender every [`Selected`] carries.
pub const ENDPOINT: &str = "tray";

#[cfg(test)]
mod tests;
