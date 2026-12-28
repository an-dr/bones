//! Typed `game-input/*` messages: the contract of the game engine's input
//! part, which turns keys, gamepad buttons, and stick directions into
//! named actions such as `attack` or `move_left`.
//!
//! - The game sets the bindings (`Bind`) and may capture the next input
//!   for an action, for a rebinding screen (`Capture`, answered by `Bound`).
//! - Code that plays the game hears actions start and stop (`Pressed`,
//!   `Released`) instead of reading keys.
//!
//! A binding is a key name as `input/key-down` gives it (`Space`, `A`), a
//! gamepad button as `pad:<button>` (`pad:a`), or a stick direction as
//! `axis:<axis>:+` or `axis:<axis>:-` (`axis:leftx:-`).

wire_message!(
    /// Replaces every binding.
    Bind<'a>, "game-input/bind",
    {
        /// A JSON object from action name to a list of bindings.
        bindings: rest,
    }
);

wire_message!(
    /// Binds the next key, button, or stick direction pressed to an action,
    /// replacing its bindings.
    Capture<'a>, "game-input/capture",
    {
        /// The action to bind.
        action: rest,
    }
);

wire_message!(
    /// A capture finished: the action and the binding it now has.
    Bound<'a>, "game-input/bound",
    {
        /// The action.
        action: str,
        /// Its binding.
        binding: rest,
    }
);

wire_message!(
    /// An action started: one of its bindings went down while none was held.
    Pressed<'a>, "game-input/pressed",
    {
        /// The action.
        action: rest,
    }
);

wire_message!(
    /// An action stopped: its last held binding went up.
    Released<'a>, "game-input/released",
    {
        /// The action.
        action: rest,
    }
);

wire_message!(
    /// A two-way action moved: a stick, or keys and buttons for its four
    /// directions, as one vector no longer than 1, y down the screen.
    Axis<'a>, "game-input/axis",
    {
        /// To the right of 0, in `-1..=1`.
        x: f32,
        /// Below 0, in `-1..=1`.
        y: f32,
        /// The action.
        action: rest,
    }
);

wire_message!(
    /// Gives a local player a device and, optionally, bindings of its own;
    /// the player's actions are then published as `p<number>:<action>`.
    Player<'a>, "game-input/player",
    {
        /// The player, from 1.
        player: u32,
        /// `{"device": "keyboard"|"pad:<n>"|"any", "bindings": {...}}`; empty removes the player.
        config: rest,
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DecodeMessage, EncodeMessage};

    #[test]
    fn actions_round_trip() {
        let bound = Bound {
            action: "attack",
            binding: "pad:a",
        };
        assert_eq!(Bound::decode(&bound.encode()), Ok(bound));
        let bind = Bind {
            bindings: r#"{"attack":["Space"]}"#,
        };
        assert_eq!(Bind::decode(&bind.encode()), Ok(bind));
    }
}
