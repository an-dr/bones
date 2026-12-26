//! The engine's own modules. Each joins the bus and knows only the kernel
//! infrastructure; none names another module (ADR-011).

#[cfg(feature = "ai")]
pub(crate) mod ai;
#[cfg(feature = "audio")]
pub(crate) mod audio;
#[cfg(feature = "devtools")]
pub(crate) use bones_engine_module_devtools as devtools;
#[cfg(feature = "install")]
pub(crate) mod install;
#[cfg(feature = "lua")]
pub(crate) use bones_engine_module_lua as lua;
#[cfg(feature = "os")]
pub(crate) mod os;
#[cfg(feature = "presentation")]
pub(crate) use bones_engine_module_renderer as renderer;
#[cfg(feature = "instance")]
pub(crate) mod single_instance;
#[cfg(feature = "tray")]
pub(crate) mod tray;
#[cfg(feature = "presentation")]
pub(crate) use bones_engine_module_ui as ui;
#[cfg(feature = "wasm")]
pub(crate) use bones_engine_module_wasm as wasm;
#[cfg(feature = "web")]
pub(crate) use bones_engine_module_web as web;
#[cfg(feature = "window-manager")]
pub(crate) use bones_engine_module_window_manager as window_manager;
