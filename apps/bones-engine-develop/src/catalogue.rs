//! The wire format as JSON fields, from a local bones checkout when the
//! project uses one, else from this tool's compiled-in copy.

pub use bones_engine_messages::json::Catalogue;

/// The local checkout's specification when present, else the compiled-in copy.
pub fn for_project(project: &crate::project::Project) -> Catalogue {
    project
        .engine_checkout()
        .map(|dir| dir.join("crates/bones-engine-messages/wit/wire-format.json"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| Catalogue::from_spec(&text))
        .unwrap_or_else(Catalogue::load)
}
