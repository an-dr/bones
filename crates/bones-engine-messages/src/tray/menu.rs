use crate::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// What one menu entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemKind {
    /// A plain entry; picking it publishes [`Selected`](super::Selected).
    Action,
    /// An entry with a check mark; picking it publishes `Selected`, and the
    /// owner sends a new menu with the mark flipped.
    Check,
    /// A dividing line; its id, label, and flags are ignored.
    Separator,
}

impl ItemKind {
    fn tag(self) -> u8 {
        match self {
            Self::Action => 0,
            Self::Check => 1,
            Self::Separator => 2,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, DecodeError> {
        match tag {
            0 => Ok(Self::Action),
            1 => Ok(Self::Check),
            2 => Ok(Self::Separator),
            tag => Err(DecodeError::InvalidTag {
                message: "tray item kind",
                tag,
            }),
        }
    }
}

/// One menu entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item<'a> {
    /// Echoed in [`Selected`](super::Selected) when the user picks it.
    pub id: &'a str,
    /// The text shown.
    pub label: &'a str,
    /// What the entry is.
    pub kind: ItemKind,
    /// Shown as a check mark; meaningful for [`ItemKind::Check`] only.
    pub checked: bool,
    /// A disabled entry is shown greyed and cannot be picked.
    pub enabled: bool,
}

/// Replaces the tray's tooltip and every menu entry, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu<'a> {
    /// Shown when the pointer rests on the icon.
    pub tooltip: &'a str,
    /// The entries, top to bottom.
    pub items: Vec<Item<'a>>,
}

impl Message for Menu<'_> {
    const TOPIC: &'static str = "tray/menu";
}

impl EncodeMessage for Menu<'_> {
    fn encode(&self) -> Vec<u8> {
        let count: u16 = self
            .items
            .len()
            .try_into()
            .expect("a tray menu holds at most 65535 entries");
        let mut writer = Writer::new().str(self.tooltip).u16(count);
        for item in &self.items {
            writer = writer
                .str(item.id)
                .str(item.label)
                .u8(item.kind.tag())
                .u8(item.checked as u8)
                .u8(item.enabled as u8);
        }
        writer.finish()
    }
}

impl<'a> DecodeMessage<'a> for Menu<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        let tooltip = reader.read_str()?;
        let count = reader.read_u16()?;
        let items = (0..count)
            .map(|_| {
                Ok(Item {
                    id: reader.read_str()?,
                    label: reader.read_str()?,
                    kind: ItemKind::from_tag(reader.read_u8()?)?,
                    checked: reader.read_u8()? != 0,
                    enabled: reader.read_u8()? != 0,
                })
            })
            .collect::<Result<Vec<_>, DecodeError>>()?;
        reader.finish()?;
        Ok(Self { tooltip, items })
    }
}
