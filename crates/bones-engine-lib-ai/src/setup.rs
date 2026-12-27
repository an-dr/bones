//! Making a skills folder match a plugin, and undoing it.

mod change;
mod inspect;
mod install;
mod installed_skill;
mod options;
mod receipt;
mod state;

pub use change::{Action, Change};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use inspect::inspect;
pub use inspect::inspect_with;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use install::{install, uninstall};
pub use install::{install_with, uninstall_with};
pub use installed_skill::InstalledSkill;
pub(crate) const RECEIPT: &str = receipt::Receipt::FILE;

pub use options::{Method, Options};
pub use state::State;

#[cfg(test)]
mod tests;
