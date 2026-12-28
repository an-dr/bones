use std::sync::{Arc, Mutex};

use crate::infra::bus::{Module, ModuleContext, Registry, ServiceRegistry};

use super::shared_module::SharedModule;

/// Refuses a name that is taken, before `init` can have an effect: a second
/// endpoint would receive messages while only one of the two answers sends.
/// Then runs `module.init`, registers it on the bus under its own name and in
/// the call `Registry` under the same name (`Module::respond`, ADR-010 —
/// most modules never override it, so this is a harmless no-reply
/// registration for them), and applies the subscriptions it requested —
/// the same init-then-subscribe sequencing `attach_extension` uses for
/// WASM extensions (ADR-017 mirrors that contract for native modules).
pub(super) fn register_module(
    bus: &crate::infra::bus::Bus,
    registry: &Registry,
    services: &mut ServiceRegistry,
    modules: &mut Vec<Arc<Mutex<Box<dyn Module>>>>,
    mut module: Box<dyn Module>,
) -> Result<(), String> {
    let name = module.name().to_string();
    if registry.contains(&name) {
        return Err(format!(
            "two modules are named '{name}'; a name is the module's address on the bus, so it must be unique"
        ));
    }
    let topics = {
        let mut ctx = ModuleContext::new(services);
        module.init(&mut ctx)?;
        ctx.into_subscriptions()
    };
    let shared = Arc::new(Mutex::new(module));
    let ep = bus.register(name.clone(), SharedModule(shared.clone()));
    for topic in topics {
        ep.subscribe(topic);
    }
    registry.insert(name, Arc::new(SharedModule(shared.clone())));
    modules.push(shared);
    Ok(())
}
