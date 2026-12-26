//! States, what each does, and what moves between them, written as data.

mod action;
mod condition;
mod config;
mod machine;
mod movement;
mod sound;
mod state;
mod strike;

pub(crate) use machine::StateMachineBehaviour;

#[cfg(test)]
mod tests;
