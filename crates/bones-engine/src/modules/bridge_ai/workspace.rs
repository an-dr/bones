use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The workspace the [`AiModule`](crate::modules::bridge_ai::AiModule) acts on and follows,
/// held by the application's native code and shared with the module.
#[derive(Debug, Clone, Default)]
pub struct Workspace(Arc<Mutex<Option<PathBuf>>>);

impl Workspace {
    /// Turns to the workspace at `root`, or to none.
    pub fn set(&self, root: Option<PathBuf>) {
        *self.0.lock().unwrap_or_else(|error| error.into_inner()) = root;
    }

    pub(crate) fn get(&self) -> Option<PathBuf> {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }
}
