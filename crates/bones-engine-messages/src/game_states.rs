//! Typed `game-states/*` messages: the contract of the game engine's state
//! stack. A game is in a stack of named states (menu, play, pause,
//! cutscene); the top one is what the player sees, and each says what it
//! pauses while it is anywhere in the stack.
//!
//! The owner changes the stack with `Push`, `Pop`, `Replace`, and `Reset`;
//! the module answers with `Exited` and `Entered` for each state that left
//! or joined, and with `Changed`.

/// Pauses the simulation and gameplay.
pub const PAUSE_WORLD: u8 = 1;
/// Freezes screen effects and particles.
pub const PAUSE_EFFECTS: u8 = 2;
/// Holds sound effects and voices; music plays on.
pub const PAUSE_SOUND: u8 = 4;

wire_message!(
    /// Puts a state on top. Pushing the state already on top does nothing.
    Push<'a>, "game-states/push",
    {
        /// What it pauses: the `PAUSE_*` bits.
        pauses: u8,
        /// The state's name.
        name: rest,
    }
);

wire_message!(
    /// Replaces the top state.
    Replace<'a>, "game-states/replace",
    {
        /// What it pauses: the `PAUSE_*` bits.
        pauses: u8,
        /// The state's name.
        name: rest,
    }
);

wire_message!(
    /// Leaves every state and starts over with this one.
    Reset<'a>, "game-states/reset",
    {
        /// What it pauses: the `PAUSE_*` bits.
        pauses: u8,
        /// The state's name.
        name: rest,
    }
);

wire_message!(
    /// Removes the top state if it has this name; an empty name removes
    /// whatever is on top.
    Pop<'a>, "game-states/pop",
    {
        /// The state expected on top.
        name: rest,
    }
);

wire_message!(
    /// A state joined the stack.
    Entered<'a>, "game-states/entered",
    {
        /// The state's name.
        name: rest,
    }
);

wire_message!(
    /// A state left the stack.
    Exited<'a>, "game-states/exited",
    {
        /// The state's name.
        name: rest,
    }
);

wire_message!(
    /// The stack after a change.
    Changed<'a>, "game-states/changed",
    {
        /// What the stack pauses: the `PAUSE_*` bits of every state in it.
        paused: u8,
        /// The names bottom to top, one per line.
        stack: rest,
    }
);

impl<'a> Changed<'a> {
    /// The state on top; empty when the stack is.
    pub fn top(&self) -> &'a str {
        self.stack.lines().last().unwrap_or("")
    }
}
