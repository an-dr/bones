//! What a product ships: an Agent Plugins package, or one skill.

mod frontmatter;
mod mcp_server;
mod package;
mod skill;

pub use mcp_server::{McpServer, Transport};
pub use package::Plugin;
pub(crate) use skill::is_skill_name;
pub use skill::Skill;

#[cfg(test)]
mod tests;
