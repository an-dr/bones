/// What a button action needs beyond going down. Times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Modifier {
    /// Starts once held this long, and stops when let go.
    Hold(f32),
    /// Starts and stops at once when let go within this long.
    Tap(f32),
    /// Starts on a second press within this long of the first.
    DoubleTap(f32),
}
