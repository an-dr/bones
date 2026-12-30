//! `core/tick` (Docs: Messaging design): frame tick with delta time. The one place
//! the wire format is defined — both the host (runner, host) and any
//! guest that wants to read it agree on this layout.

use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// A stage of a game frame, in execution order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[expect(clippy::exhaustive_enums)]
pub enum PhaseKind {
    /// Input processing.
    Input = 0,
    /// Behavior before physics.
    PrePhysics = 1,
    /// Physics simulation.
    Physics = 2,
    /// Behavior after physics.
    PostPhysics = 3,
    /// Presentation updates.
    Presentation = 4,
}

/// One ordered frame phase with its delta time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phase {
    /// Current phase.
    pub phase: PhaseKind,
    /// Frame duration in seconds.
    pub dt: f32,
}

impl Message for Phase {
    const TOPIC: &'static str = "core/phase";
}
impl EncodeMessage for Phase {
    fn encode(&self) -> Vec<u8> {
        Writer::new().u8(self.phase as u8).f32(self.dt).finish()
    }
}
impl DecodeMessage<'_> for Phase {
    fn decode(payload: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let phase = match reader.read_u8()? {
            0 => PhaseKind::Input,
            1 => PhaseKind::PrePhysics,
            2 => PhaseKind::Physics,
            3 => PhaseKind::PostPhysics,
            4 => PhaseKind::Presentation,
            tag => {
                return Err(DecodeError::InvalidTag {
                    message: "core phase",
                    tag,
                })
            }
        };
        let dt = reader.read_f32()?;
        reader.finish()?;
        Ok(Self { phase, dt })
    }
}

/// One frame tick with its delta time in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tick {
    /// Elapsed seconds since the preceding tick.
    pub dt: f32,
}

impl Message for Tick {
    const TOPIC: &'static str = "core/tick";
}

impl EncodeMessage for Tick {
    fn encode(&self) -> Vec<u8> {
        Writer::new().f32(self.dt).finish()
    }
}

impl<'a> DecodeMessage<'a> for Tick {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            dt: reader.read_f32()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

#[cfg(test)]
mod tests;
