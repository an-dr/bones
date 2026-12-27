//! Finding what silently keeps an AI tool from working as set up.

mod check;
mod finding;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use check::{check_tools, check_workspace};
pub use check::{check_tools_with, check_workspace_with};
pub use finding::{Finding, FindingKind};

#[cfg(test)]
mod tests;
