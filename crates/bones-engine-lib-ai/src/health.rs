//! Finding what silently keeps an AI tool from working as set up.

mod check;
mod finding;

pub use check::{check_tools, check_workspace};
pub use finding::{Finding, FindingKind};

#[cfg(test)]
mod tests;
