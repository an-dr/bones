//! Values that change over time, written as data.

mod behaviour;
mod ease;
mod property;
mod repeat;
mod spec;

pub(crate) use behaviour::TweenBehaviour;

#[cfg(test)]
mod tests;
