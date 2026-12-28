//! Typed `game-effects/*` messages: the contract of the game engine's effects
//! part, for feedback that is not an entity of the game: a fade of the
//! whole screen and short-lived particles. Camera shake is a game-core op
//! (`EntityOp::ShakeCamera`), since the camera is game-core's.

use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Starts a named effect instance, replacing an existing id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Play<'a> {
    /// Registered effect name.
    pub name: &'a str,
    /// Instance id.
    pub id: u32,
    /// JSON parameters.
    pub params: &'a str,
}
impl Message for Play<'_> {
    const TOPIC: &'static str = "game-effects/play";
}
impl EncodeMessage for Play<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.name)
            .u32(self.id)
            .bytes(self.params.as_bytes())
            .finish()
    }
}
impl<'a> DecodeMessage<'a> for Play<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            name: reader.read_str()?,
            id: reader.read_u32()?,
            params: reader.read_str_rest()?,
        })
    }
}

wire_message!(
    /// Freezes every effect where it is, or lets them go on.
    Pause, "game-effects/pause", { /// Whether effects hold still.
    paused: bool, }
);

wire_message!(
    /// Stops an effect instance.
    Stop, "game-effects/stop", { /// Instance id.
    id: u32, }
);

wire_message!(
    /// The sender implements the effect of this name: effects calls it
    /// directly to start and advance each instance. Normally sent by a
    /// script through `bones.effect`.
    ScriptEffect<'a>, "game-effects/script-effect",
    { /// The effect name.
    name: rest, }
);

wire_message!(
    /// Fades a full-screen colour to `a` over `duration` seconds, above the
    /// scene and below game screens. `a = 0` fades it out.
    Fade, "game-effects/fade",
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
    Particles, "game-effects/particles",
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
