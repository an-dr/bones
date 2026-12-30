/// What [`crate::install::Installation::install_companion`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// The archive was installed as `version`.
    Installed {
        /// The version installed.
        version: String,
    },
    /// The companion was already installed and the policy left it alone.
    AlreadyPresent {
        /// Its current version folder's name, or `unknown`.
        version: String,
    },
    /// The policy chose not to install.
    Skipped {
        /// Why, for the log.
        reason: String,
    },
}
