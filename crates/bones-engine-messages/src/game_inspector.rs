//! Typed `game-inspector/*` messages: the debugging overlay of the game
//! engine's inspector part. Its questions are direct sends to the
//! `game-inspector` endpoint, answered in JSON.

wire_message!(
    /// Shows or hides the overlay describing the entity under the cursor.
    Overlay, "game-inspector/overlay",
    {
        /// Whether it is shown.
        on: bool,
    }
);
