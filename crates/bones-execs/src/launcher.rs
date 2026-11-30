//! The runtime of a generated launcher: selects an installed version and starts
//! its application. It performs no installation changes; that is the install
//! module's job.

mod launching;
mod reporting;
mod selection;

pub use launching::run;
pub use reporting::report_error;

#[cfg(test)]
mod tests;
