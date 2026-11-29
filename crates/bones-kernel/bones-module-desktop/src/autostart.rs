use crate::{Integration, Locations};

/// Starts the application with the user's session, with `args`, or stops
/// doing so when `args` is `None`. Per user, with no administrator rights.
///
/// - Windows: a value under the `Run` key, which the Startup apps page lists.
/// - Linux: `autostart/<id>.desktop` in the config directory, which GNOME,
///   KDE Plasma, and COSMIC start at login.
///
/// Setting it again replaces the entry, so a moved executable heals.
pub fn set_autostart(
    integration: &Integration,
    locations: &Locations,
    args: Option<&[&str]>,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    return crate::linux::set_autostart(integration, locations, args);
    #[cfg(windows)]
    return crate::windows::set_autostart(integration, locations, args);
    #[cfg(not(any(target_os = "linux", windows)))]
    return {
        let _ = (integration, locations, args);
        Err(String::from(
            "starting with the session is not supported on this operating system",
        ))
    };
}

/// Whether the session starts the application.
pub fn is_autostart(integration: &Integration, locations: &Locations) -> bool {
    #[cfg(target_os = "linux")]
    return crate::linux::is_autostart(integration, locations);
    #[cfg(windows)]
    return crate::windows::is_autostart(integration, locations);
    #[cfg(not(any(target_os = "linux", windows)))]
    return {
        let _ = (integration, locations);
        false
    };
}
