//! Test a built extension on a headless kernel: send it input, step frames,
//! and check what it published.
//!
//! - [`build`] compiles an extension crate for `wasm32-wasip2`.
//! - [`App`] loads one `.wasm` into the real extension host and records every
//!   message on the bus, its draw commands included.
//! - [`Stub`] stands in for a native module the extension sends to.
//! - With the `test-render` feature, [`App::rendered`] adds the real renderer in
//!   an offscreen window, and `App::screenshot` returns its pixels.
//!
//! For tests only: enable the feature in `[dev-dependencies]`, or in a crate
//! that holds only checks. This folder's README has the layout a product uses.

mod app;
mod build;
mod recorder;
mod recording;
#[cfg(feature = "test-render")]
mod screenshot;
mod stub;

pub use app::App;
pub use build::build;
#[cfg(feature = "test-render")]
pub use screenshot::Screenshot;
pub use stub::Stub;

/// What can go wrong building or loading an extension, as a message to act on.
pub type Error = String;
