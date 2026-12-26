//! Registering the installed application with the desktop (ADR-068): its
//! entry in the application list, "Open in" on folders, and starting it with
//! the user's session, per user, and removing them again.
//!
//! These are plain functions, so an application's `--install` step calls
//! them without a kernel; [`crate::install::Installation`] runs them for the one
//! [`Integration`] its configuration fixes. The application's own files
//! are never touched, so an unregistered application is simply portable.

mod autostart;
mod functions;
mod integration;
#[cfg(target_os = "linux")]
mod linux;
mod locations;
#[cfg(windows)]
mod windows;
mod windows_verbs;

pub use autostart::{is_autostart, set_autostart};
pub use functions::{is_registered, register, unregister};
pub use integration::Integration;
pub use locations::Locations;

#[cfg(test)]
mod tests;
