//! The native module contract (Docs: Native modules design, ADR-017): a bus endpoint
//! that additionally hooks the frame phases it needs and reaches sibling
//! capabilities through a typed service registry, instead of naming the
//! provider. Lives in `bus` (not `runner`, which drives it) so a module
//! never needs `runner` itself — only `bus`, which every module already uses
//! for `Handler`.

mod bridge_module;
mod module_context;
mod module_registration;
mod module_trait;
#[cfg(feature = "presentation")]
mod offer_event;
#[cfg(feature = "presentation")]
mod platform_event;
mod service_registry;

pub use bridge_module::{Bridge, BridgeContext, BridgeModule, BridgePersistence, BridgePublisher};
pub use module_context::ModuleContext;
pub use module_registration::ModuleRegistration;
pub use module_trait::Module;
#[cfg(feature = "presentation")]
pub use offer_event::offer_event;
#[cfg(feature = "presentation")]
pub use platform_event::PlatformEvent;
pub use service_registry::ServiceRegistry;

#[cfg(test)]
mod tests;
