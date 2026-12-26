//! Typed `game-ui/*` messages: the contract between the `game-ui` module
//! and every module or extension that shows game screens through it.
//!
//! - An owner shows a screen (`Show`), updates the values it binds
//!   (`Set`), and removes it (`Hide`). The sender that shows a screen owns it.
//! - The module reports a pressed button as `Action`, naming the screen,
//!   and what is on screen as `Frame`, for tests and tools.

mod action;
mod frame;
mod hide;
mod image;
mod language;
mod set;
mod show;
mod strings;

pub use action::Action;
pub use frame::Frame;
pub use hide::Hide;
pub use image::Image;
pub use language::Language;
pub use set::{Set, Value};
pub use show::Show;
pub use strings::Strings;

#[cfg(test)]
mod tests;
