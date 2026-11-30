//! The wire format as JSON fields, from `bones-messages`' catalogue, read
//! from the engine a project runs so an older engine is spoken to in its own
//! format (ADR-047).

pub use bones_messages::json::Catalogue;

/// The specification of the engine at `engine`, from the `wit/` beside it;
/// the compiled-in copy when there is none.
pub fn beside(engine: &std::path::Path) -> Catalogue {
    engine
        .parent()
        .map(|dir| dir.join("wit/wire-format.json"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| Catalogue::from_spec(&text))
        .unwrap_or_else(Catalogue::load)
}
