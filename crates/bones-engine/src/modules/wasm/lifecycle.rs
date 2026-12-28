//! The topic every extension state transition is published on
//! (Docs: Messaging design, Extensions design), so tooling and other extensions
//! can observe loads, faults, and reloads.

use crate::infra::bus::Bus;
use bones_engine_messages::lifecycle::LifecycleEvent;

pub use bones_engine_messages::lifecycle::Event;

/// Publishes `name`'s transition on `core/lifecycle`, `sender` stamped as
/// the publishing component (e.g. `"engine"`), not `name` itself — the
/// event is about `name`, not from it.
pub fn publish(bus: &Bus, sender: &str, name: &str, event: Event) {
    let message = LifecycleEvent {
        event,
        extension: name,
    };
    bus.publish_message(sender, &message);
}

#[cfg(test)]
mod tests;
