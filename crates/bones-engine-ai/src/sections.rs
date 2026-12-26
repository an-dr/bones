//! Sections this crate owns in a file the user writes, such as `AGENTS.md`.

mod document;
mod found_section;
mod section;

pub use document::{read_sections, remove_section, set_section};
pub use found_section::FoundSection;
pub use section::{Lifetime, Section};

#[cfg(test)]
mod tests;
