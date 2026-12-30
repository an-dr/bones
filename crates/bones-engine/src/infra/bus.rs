mod adapter;
mod budget;
// Docs: Code style names each file after the single type it holds, so the
// module that holds `Bus` is `bus/bus.rs` inside `bus/`. The lint is right in
// general and wrong against a convention that is repository-wide and applied
// to every other type here.
#[allow(
    clippy::module_inception,
    reason = "one type per file, named after the type (Docs: Code style)"
)]
mod bus;
mod endpoint;
mod envelope;
mod handler;
mod module;
mod registry;
mod respond;
mod saved_state;
mod send_error;
mod state_error;
mod subscriptions;

pub use budget::{BudgetLimits, DropCounters, EndpointBudget};
pub use bus::Bus;
pub use endpoint::Endpoint;
pub use envelope::Envelope;
pub use handler::Handler;
#[cfg(feature = "presentation")]
pub use module::{offer_event, PlatformEvent};
pub use module::{
    Bridge, BridgeContext, BridgeModule, BridgePersistence, BridgePublisher, Module, ModuleContext,
    ModuleRegistration, ServiceRegistry,
};
pub use registry::Registry;
pub use respond::Respond;
pub use send_error::SendError;
pub use state_error::StateError;
#[cfg(any(feature = "wasm", feature = "lua"))]
pub(crate) use subscriptions::Subscriptions;

#[cfg(test)]
mod tests;
