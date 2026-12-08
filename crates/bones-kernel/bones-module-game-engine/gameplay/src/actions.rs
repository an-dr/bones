//! Which input actions are down, as the input part reports them.

use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub(crate) struct Actions {
    down: BTreeSet<String>,
    pressed: BTreeSet<String>,
    released: BTreeSet<String>,
}

impl Actions {
    pub fn press(&mut self, name: &str) {
        if self.down.insert(name.into()) {
            self.pressed.insert(name.into());
        }
    }

    pub fn release(&mut self, name: &str) {
        if self.down.remove(name) {
            self.released.insert(name.into());
        }
    }

    /// Forgets the edges once a frame's behaviours have seen them.
    pub fn settle(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }

    pub fn held(&self, name: &str) -> bool {
        self.down.contains(name)
    }

    pub fn pressed(&self, name: &str) -> bool {
        self.pressed.contains(name)
    }

    pub fn released(&self, name: &str) -> bool {
        self.released.contains(name)
    }
}
