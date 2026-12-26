use crate::modules::game_engine::states::Change;

/// Named states, bottom to top, each with what it pauses. Every operation
/// returns the states that left and joined, in that order.
#[derive(Debug, Clone, Default)]
pub struct Stack(Vec<(String, u8)>);

impl Stack {
    /// The state on top.
    pub fn top(&self) -> Option<&str> {
        self.0.last().map(|(name, _)| name.as_str())
    }

    /// The names, bottom to top.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(name, _)| name.as_str())
    }

    /// What the stack pauses: the bits of every state in it, so whatever is
    /// opened over a paused game keeps it paused.
    pub fn pauses(&self) -> u8 {
        self.0.iter().fold(0, |all, (_, pauses)| all | pauses)
    }

    /// Puts a state on top; the state already there stays as it is.
    pub fn push(&mut self, name: &str, pauses: u8) -> Vec<Change> {
        if self.top() == Some(name) {
            return Vec::new();
        }
        self.0.push((name.to_owned(), pauses));
        vec![Change::Entered(name.to_owned())]
    }

    /// Removes the top state if it is `name`, or whatever it is when `name`
    /// is empty.
    pub fn pop(&mut self, name: &str) -> Vec<Change> {
        if !name.is_empty() && self.top() != Some(name) {
            return Vec::new();
        }
        self.0
            .pop()
            .map(|(name, _)| Change::Exited(name))
            .into_iter()
            .collect()
    }

    /// Swaps the top state for another.
    pub fn replace(&mut self, name: &str, pauses: u8) -> Vec<Change> {
        let mut changes = self.pop("");
        changes.extend(self.push(name, pauses));
        changes
    }

    /// Leaves every state, top first, and enters this one.
    pub fn reset(&mut self, name: &str, pauses: u8) -> Vec<Change> {
        let mut changes: Vec<Change> = std::mem::take(&mut self.0)
            .into_iter()
            .rev()
            .map(|(name, _)| Change::Exited(name))
            .collect();
        changes.extend(self.push(name, pauses));
        changes
    }
}

#[cfg(test)]
mod tests;
