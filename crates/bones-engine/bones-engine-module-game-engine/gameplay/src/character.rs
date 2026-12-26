//! Move-and-slide against the world's solid colliders: what the
//! `character` behaviour computes, with no engine attached.

mod contacts;
mod resolve;
mod solid;

pub use contacts::Contacts;
pub(crate) use resolve::{resolve, Mover, Terrain};
pub(crate) use solid::Solid;

#[cfg(test)]
mod tests;
