//! Typed `inspector/*` messages: the debugging overlay of the game
//! engine's inspector part. Its questions are direct sends to the
//! `inspector` endpoint, answered in JSON.

wire_message!(
    /// Shows or hides the overlay describing the entity under the cursor.
    Overlay, "inspector/overlay",
    {
        /// Whether it is shown.
        on: bool,
    }
);
