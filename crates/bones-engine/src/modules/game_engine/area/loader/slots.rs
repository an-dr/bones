//! Numbered save slots, and what is persisted of them and the flags.

use std::collections::BTreeMap;

use bones_engine_messages::game_area::{SlotLoaded, Slots};
use bones_engine_messages::game_core::EntityOp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{op, out, Loader, Out};

pub(super) type Flags = BTreeMap<String, serde_json::Map<String, Value>>;

/// One saved game.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Slot {
    area: String,
    title: String,
    /// Where the followed entity was.
    at: (f32, f32),
    flags: Flags,
    /// Saved components by placed entity name.
    entities: BTreeMap<String, BTreeMap<String, Value>>,
    data: String,
}

/// What is persisted once a slot is filled; without one it is the flags
/// alone, which earlier versions wrote.
#[derive(Serialize, Deserialize)]
struct Persisted {
    bones_save: u32,
    flags: Flags,
    slots: BTreeMap<u32, Slot>,
}

impl Loader {
    /// Reads back what [`Self::saved_json`] wrote. Unreadable JSON leaves
    /// everything empty.
    pub fn restore_saved(&mut self, json: &[u8]) {
        match serde_json::from_slice::<Persisted>(json) {
            Ok(saved) => (self.flags, self.slots) = (saved.flags, saved.slots),
            Err(_) => {
                self.flags = serde_json::from_slice(json).unwrap_or_default();
                self.slots.clear();
            }
        }
    }

    /// The flags and slots, as JSON to save.
    pub fn saved_json(&self) -> Vec<u8> {
        if self.slots.is_empty() {
            return serde_json::to_vec(&self.flags).expect("flags serialise");
        }
        serde_json::to_vec(&Persisted {
            bones_save: 1,
            flags: self.flags.clone(),
            slots: self.slots.clone(),
        })
        .expect("saves serialise")
    }

    /// `game-area/slots`.
    pub fn slots_out(&self) -> Out {
        let list: Vec<Value> = self
            .slots
            .iter()
            .map(|(slot, saved)| {
                json!({"slot": slot, "area": saved.area, "title": saved.title, "data": saved.data})
            })
            .collect();
        out(&Slots {
            list: &Value::Array(list).to_string(),
        })
    }

    /// Fills a slot with the game as it is.
    pub fn save_slot(&mut self, slot: u32, data: &str) -> Result<Vec<Out>, String> {
        let current = self.current.as_ref().ok_or("no area is loaded")?;
        let store = self.components.as_ref().and_then(|store| store.read().ok());
        let entities = current
            .entities
            .iter()
            .filter_map(|(name, placed)| {
                let keep = &current.area.prefabs[&placed.prefab].save;
                let values: BTreeMap<String, Value> = keep
                    .iter()
                    .filter_map(|component| {
                        let value = store.as_ref()?.get(placed.entity_id, component)?;
                        Some((component.clone(), value.clone()))
                    })
                    .collect();
                (!values.is_empty()).then(|| (name.clone(), values))
            })
            .collect();
        let saved = Slot {
            area: current.name.clone(),
            title: current.area.title.clone(),
            at: self.target_at,
            flags: self.flags.clone(),
            entities,
            data: data.to_string(),
        };
        drop(store);
        self.slots.insert(slot, saved);
        self.save_flags();
        Ok(vec![self.slots_out()])
    }

    /// Brings a slot back. On an error nothing changes.
    pub fn load_slot(&mut self, slot: u32) -> Result<Vec<Out>, String> {
        let saved = self
            .slots
            .get(&slot)
            .cloned()
            .ok_or_else(|| format!("slot {slot} is empty"))?;
        // The flags decide what the area places, so they come first.
        let before = std::mem::replace(&mut self.flags, saved.flags.clone());
        let mut outs = match self.load(&saved.area) {
            Ok(outs) => outs,
            Err(error) => {
                self.flags = before;
                return Err(error);
            }
        };
        let current = self.current.as_ref().expect("just loaded");
        for (name, values) in &saved.entities {
            let Some(placed) = current.entities.get(name) else {
                continue;
            };
            for (component, value) in values {
                outs.push(op(EntityOp::SetComponent {
                    entity_id: placed.entity_id,
                    name: component.clone(),
                    json: value.to_string(),
                }));
            }
        }
        if let (true, Some(entity_id)) = (self.own_player, self.camera_target) {
            let (x, y) = saved.at;
            outs.push(op(EntityOp::SetPosition { entity_id, x, y }));
        }
        self.target_at = saved.at;
        outs.push(out(&SlotLoaded {
            slot,
            x: saved.at.0,
            y: saved.at.1,
            area: &saved.area,
            data: &saved.data,
        }));
        self.save_flags();
        Ok(outs)
    }

    /// Empties a save slot; an empty one stays as it is.
    pub fn clear_slot(&mut self, slot: u32) -> Vec<Out> {
        if self.slots.remove(&slot).is_none() {
            return Vec::new();
        }
        self.save_flags();
        vec![self.slots_out()]
    }

    /// Forgets every area's flags; the slots keep theirs.
    pub fn clear_flags(&mut self) -> Vec<Out> {
        self.flags.clear();
        self.save_flags();
        self.flags_out()
    }
}
