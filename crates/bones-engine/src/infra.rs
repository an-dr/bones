//! The kernel infrastructure (ADR-030): the host code that is always present.
//!
//! Everything here is module-agnostic: the frame loop and persistence run
//! with zero native modules registered, and no guest runtime is needed. What
//! names a concrete module is in `kernel`, which composes them.

pub mod bus;
pub mod display;
#[cfg(feature = "presentation")]
pub mod draw_target;
pub mod exit;
pub mod files;
pub mod frame_control;
#[cfg_attr(not(any(feature = "wasm", feature = "lua")), allow(dead_code))]
pub(crate) mod guest_name;
pub mod logging;
pub(crate) mod paths;
/// What a guest may do on the bus: each guest host enforces it, and `consent`
/// hands it out.
#[cfg(any(feature = "wasm", feature = "lua", feature = "consent"))]
pub mod permissions;
pub mod persistence;
pub mod runner;
#[cfg(feature = "presentation")]
pub mod ui_port;
pub mod window_control;
#[cfg(feature = "presentation")]
pub mod window_input;

#[cfg(feature = "presentation")]
pub mod platform;
