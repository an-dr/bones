//! Sections this crate owns in a file the user writes, such as `AGENTS.md`.

mod document;
mod found_section;
mod section;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use document::{read_sections, remove_section, set_section};
pub use document::{read_sections_with, remove_section_with, set_section_with};
pub use found_section::FoundSection;
pub use section::{Lifetime, Section};

#[cfg(test)]
mod tests;
