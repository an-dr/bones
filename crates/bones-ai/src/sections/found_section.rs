use super::Lifetime;

/// A section as it stands in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundSection {
    pub id: String,
    pub lifetime: Lifetime,
    /// The line of its begin marker, counted from 1.
    pub line: usize,
    /// Its bytes in the file, markers and last line ending included.
    pub(super) range: std::ops::Range<usize>,
}
