use std::collections::BTreeMap;
use std::sync::Arc;

use super::Widget;
use crate::modules::game_engine::ui::model::BUILT_IN_KINDS;

/// The widgets documents may name, by node type.
#[derive(Clone, Default)]
pub struct Widgets(BTreeMap<String, Arc<dyn Widget>>);

impl Widgets {
    /// Adds a widget under a node type. A built-in type or a name already
    /// taken is refused.
    pub fn register(&mut self, name: &str, widget: impl Widget + 'static) -> Result<(), String> {
        if BUILT_IN_KINDS.contains(&name) {
            return Err(format!("`{name}` is a built-in node type"));
        }
        if self.0.contains_key(name) {
            return Err(format!("widget `{name}` is already registered"));
        }
        self.0.insert(name.to_owned(), Arc::new(widget));
        Ok(())
    }

    /// Whether a widget of this name exists.
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub(crate) fn get(&self, name: &str) -> Option<&dyn Widget> {
        self.0.get(name).map(AsRef::as_ref)
    }
}
