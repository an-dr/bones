use crate::DecodeError;

/// What a [`super::Request`] asks for.
///
/// Tags are part of the wire format: add new actions at the end, and never
/// renumber an existing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Action {
    /// Reads the release manifest and compares it with the running version.
    Check,
    /// Downloads and verifies a newer release into its own version folder,
    /// for the launcher to start next time.
    Stage,
    /// Copies the running build into the install location.
    Install,
    /// Reports the version that ran before this one.
    LastApplied,
    /// Registers the installed application with the desktop: its entry in
    /// the application list and, when configured, its folder action.
    Register,
    /// Removes every part of the registration.
    Unregister,
    /// Reports whether every part of the registration is present.
    RegistrationStatus,
}

impl Action {
    pub(crate) fn tag(self) -> u8 {
        match self {
            Action::Check => 0,
            Action::Stage => 1,
            Action::Install => 2,
            Action::LastApplied => 3,
            Action::Register => 4,
            Action::Unregister => 5,
            Action::RegistrationStatus => 6,
        }
    }

    pub(crate) fn from_tag(tag: u8) -> core::result::Result<Self, DecodeError> {
        match tag {
            0 => Ok(Action::Check),
            1 => Ok(Action::Stage),
            2 => Ok(Action::Install),
            3 => Ok(Action::LastApplied),
            4 => Ok(Action::Register),
            5 => Ok(Action::Unregister),
            6 => Ok(Action::RegistrationStatus),
            tag => Err(DecodeError::InvalidTag {
                message: "deployment action",
                tag,
            }),
        }
    }
}
