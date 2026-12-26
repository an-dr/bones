use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::infra::draw_target::{DrawTarget, DrawTargetService, UiMesh};
use send_wrapper::SendWrapper;

use crate::modules::renderer::inner::Inner;

/// The SDL state, shared between `Renderer` itself and the
/// `draw-target` service it hands to whoever draws above it.
///
/// Two owners rather than one because the two access paths are genuinely
/// different: `Renderer` reaches this through bus dispatch (`gfx/*`
/// commands, the `render`/`present` phases), while the consumer of
/// `draw-target` reaches it from its own module hooks, holding no
/// reference to `Renderer` at all. Sharing the state instead of the
/// `Renderer` is what lets `ui` stop depending on this module.
///
/// `SendWrapper` inside the `Mutex`, not outside: it is what makes the
/// whole handle `Send` (which `DrawTarget` requires) while keeping SDL's
/// real thread-affinity enforced — touching the canvas from another thread
/// panics rather than corrupting, exactly as `Renderer`'s own wrapper
/// already promised.
#[derive(Clone)]
pub(crate) struct SharedInner(Arc<Mutex<SendWrapper<Inner>>>);

impl SharedInner {
    pub(crate) fn new(inner: Inner) -> Self {
        Self(Arc::new(Mutex::new(SendWrapper::new(inner))))
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, SendWrapper<Inner>> {
        self.0.lock().expect("renderer state mutex poisoned")
    }
}

/// Texture ids a consumer chooses stay below this; the bits above it hold
/// the handle's namespace.
const NAMESPACE_SHIFT: u32 = 48;

/// One consumer's handle onto the `draw-target` surface: the shared SDL
/// state plus the namespace that keeps its texture ids apart from every
/// other handle's (`DrawTarget::share`).
pub(crate) struct TargetHandle {
    inner: SharedInner,
    namespace: u64,
    next_namespace: Arc<AtomicU64>,
}

impl TargetHandle {
    /// The first handle, the one `renderer` provides as the service.
    pub(crate) fn new(inner: SharedInner) -> Self {
        Self {
            inner,
            namespace: 0,
            next_namespace: Arc::new(AtomicU64::new(1)),
        }
    }

    fn key(&self, id: u64) -> Result<u64, String> {
        namespaced(self.namespace, id)
    }
}

/// The renderer-wide texture key for a consumer's texture `id`.
fn namespaced(namespace: u64, id: u64) -> Result<u64, String> {
    if id >> NAMESPACE_SHIFT != 0 {
        return Err(format!("ui texture id {id} is not below 2^48"));
    }
    Ok((namespace << NAMESPACE_SHIFT) | id)
}

impl DrawTarget for TargetHandle {
    fn size(&self) -> (u32, u32) {
        self.inner.lock().canvas.window().size()
    }

    fn set_ui_texture(
        &mut self,
        id: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let key = self.key(id)?;
        self.inner.lock().set_ui_texture(key, width, height, rgba)
    }

    fn update_ui_texture_region(
        &mut self,
        id: u64,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let key = self.key(id)?;
        self.inner
            .lock()
            .update_ui_texture_region(key, x, y, width, height, rgba)
    }

    fn free_ui_texture(&mut self, id: u64) {
        if let Ok(key) = self.key(id) {
            self.inner.lock().free_ui_texture(key);
        }
    }

    fn share(&self) -> DrawTargetService {
        Box::new(Self {
            inner: self.inner.clone(),
            namespace: self.next_namespace.fetch_add(1, Ordering::Relaxed),
            next_namespace: self.next_namespace.clone(),
        })
    }

    fn draw_ui_mesh(&mut self, mesh: &UiMesh) -> Result<(), String> {
        let key = self.key(mesh.texture)?;
        let mesh = UiMesh {
            texture: key,
            ..mesh.clone()
        };
        self.inner.lock().draw_ui_mesh(&mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::namespaced;

    #[test]
    fn handles_keep_equal_texture_ids_apart() {
        assert_eq!(namespaced(0, 7), Ok(7));
        assert_ne!(namespaced(1, 7), namespaced(2, 7));
        assert_ne!(namespaced(1, 7), namespaced(0, 7));
    }

    #[test]
    fn ids_that_would_reach_the_namespace_bits_are_refused() {
        assert!(namespaced(1, 1 << 48).is_err());
        assert!(namespaced(1, (1 << 48) - 1).is_ok());
    }
}
