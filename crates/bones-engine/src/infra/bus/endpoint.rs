use std::sync::{Arc, Mutex};

use crate::infra::bus::adapter::{Adapter, Patterns};
use crate::infra::bus::subscriptions::Subscriptions;

/// One persistent adapter per endpoint, for the engine's lifetime (ADR-013);
/// subscribe/release just mutate its pattern set.
#[derive(Clone)]
pub struct Endpoint {
    pub(crate) name: String,
    pub(crate) adapter: Arc<Mutex<Adapter>>,
    pub(crate) patterns: Patterns,
}

impl Endpoint {
    /// The name messages from it carry as their sender.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Receives messages whose topic matches `pattern`: a topic, or a prefix
    /// ending in `*`. Duplicate patterns are ignored.
    pub fn subscribe(&self, pattern: impl Into<String>) {
        self.subscriptions().add(pattern);
    }

    /// A handle that subscribes for this endpoint without keeping it alive.
    pub(crate) fn subscriptions(&self) -> Subscriptions {
        Subscriptions(self.patterns.clone())
    }

    /// Ends the subscription made with exactly this pattern.
    pub fn release(&self, pattern: &str) {
        self.patterns().lock().unwrap().retain(|p| p != pattern);
    }

    /// Ends every subscription.
    pub fn release_all(&self) {
        self.patterns().lock().unwrap().clear();
    }

    fn patterns(&self) -> &Patterns {
        &self.patterns
    }
}
