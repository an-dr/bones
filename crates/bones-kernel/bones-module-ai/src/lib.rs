//! The `ai` native module: `bones-ai`'s operations on the bus (ADR-065).
//!
//! - It answers `ai/request` on `ai/result`.
//! - What may be installed and which workspace is meant are the
//!   application's to say, never a request's.

mod ai_module;
mod worker;
mod workspace;

pub use ai_module::AiModule;
pub use workspace::Workspace;

#[cfg(test)]
mod tests;
