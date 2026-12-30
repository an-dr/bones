/// What happened to a path. A rename arrives as [`ChangeKind::Removed`] for
/// the old path and [`ChangeKind::Created`] for the new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChangeKind {
    /// The path is new.
    Created,
    /// Its contents or attributes changed.
    Modified,
    /// The path is gone.
    Removed,
}
