/// How [`crate::launch::launch`] ended, when nothing went wrong starting it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums)]
pub enum Launched {
    /// The program is running, detached from this process.
    Started,
    /// No program by that name was found, so a caller can say which tool to configure.
    NotFound {
        /// The name looked for.
        searched: String,
    },
}
