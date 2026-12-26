//! The runtime of a generated launcher: selects an installed version and starts
//! its application. It performs no installation changes; that is
//! the job of `install`.

mod launching;
mod reporting;

pub use launching::run;
pub use reporting::report_error;

#[cfg(test)]
mod tests;
