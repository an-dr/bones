//! Plain libraries for an application's own native code. None of them knows
//! the bus, the kernel, or another library here.

#[cfg(feature = "consent")]
pub(crate) mod consent;
#[cfg(feature = "launch")]
pub(crate) mod launch;
#[cfg(feature = "watch")]
pub(crate) mod watch;
