//! Every operation as one request and one response that are plain JSON: what
//! the kernel's `ai` module takes from the bus and the `bones-ai` command
//! prints.

mod description;
mod outcome;
mod request;
mod response;
mod setup;
mod target;

pub use description::{Description, PluginDescription, ToolDescription};
pub use outcome::Outcome;
pub use request::Request;
pub use response::Response;
pub use setup::Setup;
pub use target::Target;

#[cfg(test)]
mod tests;
