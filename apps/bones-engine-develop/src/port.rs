//! Which running application a command means: applications differ by their
//! devtools port alone, because devtools answers only on its own machine.

use crate::Result;

/// The variable naming the port, as the engine of a generated project reads it.
pub const VARIABLE: &str = "BONES_DEVTOOLS_PORT";
/// The port when nothing else names one.
const DEFAULT: u16 = 8642;

/// The port to use: the one typed, else the variable's, else 8642.
pub fn choose(typed: Option<u16>) -> u16 {
    let variable = std::env::var(VARIABLE).ok();
    first(typed, variable.as_deref())
}

fn first(typed: Option<u16>, variable: Option<&str>) -> u16 {
    typed
        .or_else(|| variable.and_then(|text| parse(text).ok()))
        .unwrap_or(DEFAULT)
}

pub fn parse(text: &str) -> Result<u16> {
    let port = text.trim().parse().ok().filter(|port| *port > 0);
    port.ok_or_else(|| format!("'{text}' is not a port number"))
}

#[cfg(test)]
mod tests;
