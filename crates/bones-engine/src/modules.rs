//! The engine's own modules. Each joins the bus and knows only the kernel
//! infrastructure; none names another module (ADR-011).

#[cfg(feature = "tray")]
pub(crate) mod tray;
