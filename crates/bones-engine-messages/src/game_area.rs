//! Typed `game-area/*` messages: the contract of the `game-area` module, which loads
//! areas written as data (a map, placed entities, their behaviours, and an
//! optional script), and the area API that area scripts use.
//!
//! The area API is versioned by [`API_VERSION`]. Within one major version
//! topics and their fields never change; new topics may be added. An area
//! file names the version it was written for, and the module refuses an
//! area written for another major version.
//!
//! - The game loads and unloads areas (`Load`, `Unload`) and learns where the
//!   player enters (`Loaded`) and that an area left (`Unloaded`).
//! - Scripts spawn and remove the area's prefabs (`Spawn`, `Despawn`), grant
//!   rewards (`Reward`), and ask for another area (`Transition`); they hear
//!   about defeated entities (`Defeated`) and interactions (`Interacted`).
//! - The player's owner asks what the player faces (`Interact`).

use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// The area API's major version.
pub const API_VERSION: u32 = 1;

macro_rules! text_message {
    ($(#[$doc:meta])* $name:ident, $field:ident, $topic:literal, $field_doc:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name<'a> {
            #[doc = $field_doc]
            pub $field: &'a str,
        }

        impl Message for $name<'_> {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name<'_> {
            fn encode(&self) -> Vec<u8> {
                Writer::new().bytes(self.$field.as_bytes()).finish()
            }
        }

        impl<'a> DecodeMessage<'a> for $name<'a> {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                Ok(Self {
                    $field: Reader::new(payload).read_str_rest()?,
                })
            }
        }
    };
}

text_message!(
    /// Loads an area by name, unloading the current one first.
    Load,
    area,
    "game-area/load",
    "The area's folder name."
);
text_message!(
    /// The current area was unloaded.
    Unloaded,
    area,
    "game-area/unloaded",
    "The area's folder name."
);
text_message!(
    /// Removes an entity a script spawned, or one the area placed, by name.
    Despawn,
    name,
    "game-area/despawn",
    "The entity's name."
);
text_message!(
    /// Asks the game to move the player to another area.
    Transition,
    area,
    "game-area/transition",
    "The area's folder name."
);
text_message!(
    /// The player interacted with a named entity that declares `interact`.
    Interacted,
    name,
    "game-area/interacted",
    "The entity's name."
);

/// Unloads the current area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unload;

impl Message for Unload {
    const TOPIC: &'static str = "game-area/unload";
}

impl EncodeMessage for Unload {
    fn encode(&self) -> Vec<u8> {
        Vec::new()
    }
}

impl<'a> DecodeMessage<'a> for Unload {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        Reader::new(payload).finish()?;
        Ok(Self)
    }
}

/// An area finished loading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loaded<'a> {
    /// The area API version the area was written for.
    pub api: u32,
    /// Where the player enters.
    pub spawn_x: f32,
    /// Where the player enters.
    pub spawn_y: f32,
    /// The area's folder name.
    pub area: &'a str,
}

impl Message for Loaded<'_> {
    const TOPIC: &'static str = "game-area/loaded";
}

impl EncodeMessage for Loaded<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.api)
            .f32(self.spawn_x)
            .f32(self.spawn_y)
            .bytes(self.area.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Loaded<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            api: reader.read_u32()?,
            spawn_x: reader.read_f32()?,
            spawn_y: reader.read_f32()?,
            area: reader.read_str_rest()?,
        })
    }
}

/// Spawns one of the area's prefabs under a new name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn<'a> {
    /// Where to place it.
    pub x: f32,
    /// Where to place it.
    pub y: f32,
    /// The new entity's name; a name already in use is refused.
    pub name: &'a str,
    /// The prefab, as the area file names it.
    pub prefab: &'a str,
}

impl Message for Spawn<'_> {
    const TOPIC: &'static str = "game-area/spawn";
}

impl EncodeMessage for Spawn<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .f32(self.x)
            .f32(self.y)
            .str(self.name)
            .bytes(self.prefab.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Spawn<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            x: reader.read_f32()?,
            y: reader.read_f32()?,
            name: reader.read_str()?,
            prefab: reader.read_str_rest()?,
        })
    }
}

/// Grants the player a reward, such as coins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reward<'a> {
    /// How many.
    pub amount: u32,
    /// What, such as `coins` or `experience`.
    pub kind: &'a str,
}

impl Message for Reward<'_> {
    const TOPIC: &'static str = "game-area/reward";
}

impl EncodeMessage for Reward<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.amount)
            .bytes(self.kind.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Reward<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            amount: reader.read_u32()?,
            kind: reader.read_str_rest()?,
        })
    }
}

/// Asks which interactable entity the player faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interact {
    /// The player's position.
    pub x: f32,
    /// The player's position.
    pub y: f32,
    /// How far the player reaches.
    pub reach: f32,
}

impl Message for Interact {
    const TOPIC: &'static str = "game-area/interact";
}

impl EncodeMessage for Interact {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .f32(self.x)
            .f32(self.y)
            .f32(self.reach)
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Interact {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let message = Self {
            x: reader.read_f32()?,
            y: reader.read_f32()?,
            reach: reader.read_f32()?,
        };
        reader.finish()?;
        Ok(message)
    }
}

/// A named entity with behaviours was defeated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Defeated<'a> {
    /// The entity's name.
    pub name: &'a str,
    /// Its prefab.
    pub prefab: &'a str,
}

impl Message for Defeated<'_> {
    const TOPIC: &'static str = "game-area/defeated";
}

impl EncodeMessage for Defeated<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .str(self.name)
            .bytes(self.prefab.as_bytes())
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Defeated<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            name: reader.read_str()?,
            prefab: reader.read_str_rest()?,
        })
    }
}

wire_message!(
    /// Area API: the player entered a named trigger region.
    Entered<'a>, "game-area/entered",
    {
        /// The trigger's name.
        name: rest,
    }
);

wire_message!(
    /// Area API: the player left a named trigger region.
    Exited<'a>, "game-area/exited",
    {
        /// The trigger's name.
        name: rest,
    }
);

wire_message!(
    /// Area API: the player picked up a named pickup; its reward follows as
    /// `game-area/reward`.
    Picked<'a>, "game-area/picked",
    {
        /// The pickup's name.
        name: str,
        /// Its prefab.
        prefab: rest,
    }
);

wire_message!(
    /// Area API: sets one of the current area's saved flags; an empty value
    /// clears it. Flags outlive the area and the session.
    SetFlag<'a>, "game-area/set-flag",
    {
        /// The flag.
        key: str,
        /// Its value.
        value: rest,
    }
);

wire_message!(
    /// Area API: the current area's saved flags, published when its script
    /// starts and after each change.
    Flags<'a>, "game-area/flags",
    {
        /// The area.
        area: str,
        /// A JSON object from flag to value.
        flags: rest,
    }
);

/// Forgets every area's saved flags, as when progress is reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearFlags;

impl Message for ClearFlags {
    const TOPIC: &'static str = "game-area/clear-flags";
}

impl EncodeMessage for ClearFlags {
    fn encode(&self) -> Vec<u8> {
        Vec::new()
    }
}

impl<'a> DecodeMessage<'a> for ClearFlags {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        Reader::new(payload).finish()?;
        Ok(Self)
    }
}

wire_message!(
    /// Saves the game into a numbered slot: the loaded area, where the
    /// followed entity is, every area's flags, the components its prefabs
    /// mark as saved, and the owner's own data.
    SaveSlot<'a>, "game-area/save-slot",
    {
        /// The slot.
        slot: u32,
        /// Whatever the owner wants back with it.
        data: rest,
    }
);

wire_message!(
    /// Brings a saved slot back: its flags, its area, and the saved
    /// components, answered with `game-area/slot-loaded`.
    LoadSlot, "game-area/load-slot",
    {
        /// The slot.
        slot: u32,
    }
);

wire_message!(
    /// Empties a slot.
    ClearSlot, "game-area/clear-slot",
    {
        /// The slot.
        slot: u32,
    }
);

wire_message!(
    /// A slot was brought back.
    SlotLoaded<'a>, "game-area/slot-loaded",
    {
        /// The slot.
        slot: u32,
        /// Where the followed entity was.
        x: f32,
        /// Where the followed entity was.
        y: f32,
        /// The area.
        area: str,
        /// The owner's data, as it was saved.
        data: rest,
    }
);

wire_message!(
    /// The filled slots, as a JSON array of `{slot, area, title, data}`:
    /// sent at start and after each change.
    Slots<'a>, "game-area/slots",
    {
        /// The array.
        list: rest,
    }
);

#[cfg(test)]
mod tests;
