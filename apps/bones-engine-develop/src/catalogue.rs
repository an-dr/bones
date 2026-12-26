//! The wire format as JSON fields, from the bones source a project pins.

pub use bones_engine_messages::json::Catalogue;

/// The pinned source's specification, or the compiled-in copy when unavailable.
pub fn for_project(project: &crate::project::Project) -> Catalogue {
    let checkout = project.engine_checkout().or_else(|| {
        let tag = project.pinned_engine()?;
        crate::sources::source(&crate::home::home().ok()?, &crate::repository::url(), &tag).ok()
    });
    checkout
        .map(|dir| dir.join("crates/bones-engine-messages/wit/wire-format.json"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| Catalogue::from_spec(&text))
        .unwrap_or_else(Catalogue::load)
}
