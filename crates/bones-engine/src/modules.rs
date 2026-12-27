//! The engine's own modules. Each joins the bus and knows only the kernel
//! infrastructure; none names another module (ADR-011).

#[cfg(feature = "audio")]
pub(crate) mod audio;
#[cfg(feature = "ai")]
pub(crate) mod bridge_ai;
#[cfg(feature = "deployment")]
pub(crate) mod bridge_deployment;
#[cfg(feature = "devtools")]
pub(crate) mod devtools;
#[cfg(feature = "game-core")]
pub(crate) mod game_engine;
#[cfg(feature = "lua")]
pub(crate) mod lua;
#[cfg(feature = "os")]
pub(crate) mod os;
#[cfg(feature = "presentation")]
pub(crate) mod renderer;
#[cfg(feature = "instance")]
pub(crate) mod single_instance;
#[cfg(feature = "tray")]
pub(crate) mod tray;
#[cfg(feature = "presentation")]
pub(crate) mod ui;
#[cfg(feature = "wasm")]
pub(crate) mod wasm;
#[cfg(feature = "web")]
pub(crate) mod web;
#[cfg(feature = "window-manager")]
pub(crate) mod window_manager;
