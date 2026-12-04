//! Typed `effects/*` messages: the contract of the game engine's effects
//! part, for feedback that is not an entity of the game: a fade of the
//! whole screen and short-lived particles. Camera shake is a game-core op
//! (`EntityOp::ShakeCamera`), since the camera is game-core's.

wire_message!(
    /// Fades a full-screen colour to `a` over `duration` seconds, above the
    /// scene and below game screens. `a = 0` fades it out.
    Fade, "effects/fade",
    {
        /// Red.
        r: u8,
        /// Green.
        g: u8,
        /// Blue.
        b: u8,
        /// The opacity to reach.
        a: u8,
        /// Seconds the fade takes; `0` is immediate.
        duration: f32,
    }
);

wire_message!(
    /// A burst of square particles in world space, flying outward and
    /// fading over `life` seconds.
    Particles, "effects/particles",
    {
        /// Where the burst starts.
        x: f32,
        /// Where the burst starts.
        y: f32,
        /// How many particles.
        count: u8,
        /// Their speed, in world pixels per second.
        speed: f32,
        /// Seconds each lives.
        life: f32,
        /// Their size, in world pixels.
        size: f32,
        /// Red.
        r: u8,
        /// Green.
        g: u8,
        /// Blue.
        b: u8,
        /// Starting opacity.
        a: u8,
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DecodeMessage, EncodeMessage};

    #[test]
    fn effects_round_trip_and_reject_trailing_bytes() {
        let fade = Fade {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
            duration: 0.3,
        };
        assert_eq!(Fade::decode(&fade.encode()), Ok(fade));
        let mut bytes = fade.encode();
        bytes.push(0);
        assert!(Fade::decode(&bytes).is_err());
    }
}
