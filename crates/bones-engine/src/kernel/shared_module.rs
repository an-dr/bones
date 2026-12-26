use std::sync::{Arc, Mutex};

use bones_engine_kernel_infra::bus::{Envelope, Handler, Module, Respond};

/// Forwards bus deliveries to a module shared with `BuiltKernel`, which
/// also drives its frame-phase hooks.
///
/// Written against `Box<dyn Module>` concretely rather than a generic
/// `T: Handler`: a generic version would need `impl Handler for Box<T>`,
/// which conflicts with `bus`'s existing blanket impl for `FnMut`
/// closures — a coherence conflict, not a design choice. Method-call
/// syntax finds `handle` through auto-deref instead.
pub(super) struct SharedModule(pub(super) Arc<Mutex<Box<dyn Module>>>);

impl Handler for SharedModule {
    fn handle(&mut self, envelope: &Envelope) {
        self.0.lock().unwrap().handle(envelope);
    }
}

/// `Mutex<T>` is `Sync` whenever `T: Send` (locking supplies the missing
/// synchronization itself), so this needs nothing beyond the `Send` that
/// `Handler` (a `Module` supertrait) already requires — not `Module: Sync`
/// itself, which `Renderer`'s deliberately-non-`Sync` `SendWrapper` (see
/// its own doc comment) could never satisfy.
impl Respond for SharedModule {
    fn respond(&self, sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        self.0.lock().unwrap().respond(sender, payload)
    }
}
