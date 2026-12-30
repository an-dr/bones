use crate::infra::bus::adapter::Patterns;

/// What an endpoint receives, without the endpoint itself.
///
/// A guest host stores this inside the guest. An [`Endpoint`](super::Endpoint)
/// there would own the handler that owns the guest, and neither would be freed.
#[derive(Clone)]
pub(crate) struct Subscriptions(pub(super) Patterns);

impl Subscriptions {
    /// Adds `pattern` unless it is there already.
    pub(crate) fn add(&self, pattern: impl Into<String>) {
        let pattern = pattern.into();
        let mut patterns = self.0.lock().unwrap();
        if !patterns.contains(&pattern) {
            patterns.push(pattern);
        }
    }
}
