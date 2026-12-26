//! Named JSON components with an optional validated native representation.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use serde::de::DeserializeOwned;
use serde_json::Value;

mod query;
pub use query::{ColliderSnapshot, QueryHit, QueryService, QueryShape, WorldQuery};

type Typed = Box<dyn Any + Send + Sync>;
type Parser = Box<dyn Fn(&Value) -> Result<Typed, String> + Send + Sync>;
type Validator = Box<dyn Fn(&Value) -> Result<(), String> + Send + Sync>;

/// Shared direct-query service made available to native modules.
pub type ComponentService = Arc<RwLock<ComponentStore>>;

struct Entry {
    json: Value,
    typed: Option<Typed>,
}

/// Stores arbitrary components by entity and name. Registration validates new
/// values and provides native access without parsing on every query.
#[derive(Default)]
pub struct ComponentStore {
    parsers: HashMap<String, Parser>,
    validators: HashMap<String, Vec<Validator>>,
    schemas: HashMap<String, Validator>,
    entities: HashMap<u32, HashMap<String, Entry>>,
}

impl ComponentStore {
    /// Validates a value if its name has a registered native type.
    pub fn validate(&self, name: &str, value: &Value) -> Result<(), String> {
        if let Some(parse) = self.parsers.get(name) {
            parse(value)?;
        }
        if let Some(check) = self.schemas.get(name) {
            check(value)?;
        }
        if let Some(validators) = self.validators.get(name) {
            for validate in validators {
                validate(value)?;
            }
        }
        Ok(())
    }

    /// Sets the check of what a component name means to whoever implements
    /// it, replacing an earlier one: the name has one implementation.
    pub fn set_schema<F>(&mut self, name: &str, check: F)
    where
        F: Fn(&Value) -> Result<(), String> + Send + Sync + 'static,
    {
        self.schemas.insert(name.to_owned(), Box::new(check));
    }

    /// Registers additional validation for a named component.
    pub fn register_validator<F>(&mut self, name: &str, validate: F) -> Result<(), String>
    where
        F: Fn(&Value) -> Result<(), String> + Send + Sync + 'static,
    {
        for entries in self.entities.values() {
            if let Some(entry) = entries.get(name) {
                validate(&entry.json)?;
            }
        }
        self.validators
            .entry(name.to_owned())
            .or_default()
            .push(Box::new(validate));
        Ok(())
    }
    /// Registers a type and validates any values already present atomically.
    pub fn register<T: DeserializeOwned + Send + Sync + 'static>(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        if self.parsers.contains_key(name) {
            return Err(format!("component `{name}` is already registered"));
        }
        let parse: Parser = Box::new(|value| {
            serde_json::from_value::<T>(value.clone())
                .map(|value| Box::new(value) as Typed)
                .map_err(|error| error.to_string())
        });
        let parsed: Vec<_> = self
            .entities
            .iter()
            .filter_map(|(id, components)| {
                components.get(name).map(|entry| (*id, parse(&entry.json)))
            })
            .map(|(id, result)| result.map(|value| (id, value)))
            .collect::<Result<_, _>>()?;
        for (id, value) in parsed {
            self.entities
                .get_mut(&id)
                .unwrap()
                .get_mut(name)
                .unwrap()
                .typed = Some(value);
        }
        self.parsers.insert(name.to_owned(), parse);
        Ok(())
    }

    /// Replaces a component, leaving the old value intact if validation fails.
    pub fn set(&mut self, entity: u32, name: &str, json: Value) -> Result<(), String> {
        if let Some(check) = self.schemas.get(name) {
            check(&json)?;
        }
        if let Some(validators) = self.validators.get(name) {
            for validate in validators {
                validate(&json)?;
            }
        }
        let typed = self
            .parsers
            .get(name)
            .map(|parse| parse(&json))
            .transpose()?;
        self.entities
            .entry(entity)
            .or_default()
            .insert(name.to_owned(), Entry { json, typed });
        Ok(())
    }

    /// Returns the original JSON representation.
    pub fn get(&self, entity: u32, name: &str) -> Option<&Value> {
        self.entities
            .get(&entity)?
            .get(name)
            .map(|entry| &entry.json)
    }

    /// Returns a registered component's cached native representation.
    pub fn get_typed<T: 'static>(&self, entity: u32, name: &str) -> Option<&T> {
        self.entities
            .get(&entity)?
            .get(name)?
            .typed
            .as_ref()?
            .downcast_ref()
    }

    /// Lists the names and JSON values attached to an entity.
    pub fn components(&self, entity: u32) -> impl Iterator<Item = (&str, &Value)> {
        self.entities
            .get(&entity)
            .into_iter()
            .flat_map(|entries| entries.iter())
            .map(|(name, entry)| (name.as_str(), &entry.json))
    }

    /// Lists entities with the named component.
    pub fn entities_with<'a>(&'a self, name: &'a str) -> impl Iterator<Item = u32> + 'a {
        self.entities
            .iter()
            .filter_map(move |(id, entries)| entries.contains_key(name).then_some(*id))
    }

    /// Removes one component.
    pub fn remove(&mut self, entity: u32, name: &str) {
        if let Some(entries) = self.entities.get_mut(&entity) {
            entries.remove(name);
            if entries.is_empty() {
                self.entities.remove(&entity);
            }
        }
    }

    /// Removes all components belonging to an entity.
    pub fn remove_entity(&mut self, entity: u32) {
        self.entities.remove(&entity);
    }

    /// Removes component values while retaining registered types.
    pub fn clear(&mut self) {
        self.entities.clear();
    }
}

#[cfg(test)]
mod tests;
