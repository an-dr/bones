//! The `draw-target` service (Docs: Native modules design): the contract a module
//! that owns a drawing surface offers to a module that has pixels to draw
//! but no surface of its own: `renderer` provides it, and `ui` and any
//! other module that draws above the gfx scene share it.
//!
//! It lives here, in the shared tier behind the `presentation` feature
//! that its provider and consumers enable, for the same reason
//! `window-surface` does: a service is a contract *between* two optional
//! modules, so neither of them can own it without the consumer having to
//! depend on the provider's crate — which is exactly the coupling the
//! service registry exists to remove.
//!
//! Nothing here is SDL-specific, or even renderer-specific. The types are
//! plain data and the trait is five methods, so a replacement surface
//! (a wgpu backend, a headless recorder for tests) satisfies the same
//! contract without `ui` changing at all.

/// One vertex of a textured triangle mesh: position and UV in the same
/// units the producing module used (physical pixels), color as
/// premultiplied-alpha RGBA. Premultiplied, because egui feathers every edge
/// toward transparent: in straight alpha that is transparent black, and
/// interpolating toward it darkens the edge of every shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiVertex {
    /// Horizontal position.
    pub x: f32,
    /// Vertical position.
    pub y: f32,
    /// Horizontal texture coordinate, 0 to 1.
    pub u: f32,
    /// Vertical texture coordinate, 0 to 1.
    pub v: f32,
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Opacity.
    pub a: u8,
}

/// A texture-mapped triangle mesh with an axis-aligned scissor rect — the
/// shape egui's tessellator produces per clipped primitive.
#[derive(Debug, Clone, PartialEq)]
pub struct UiMesh {
    /// The corners the triangles share.
    pub vertices: Vec<UiVertex>,
    /// Three indices into `vertices` for each triangle.
    pub indices: Vec<u32>,
    /// Matches the id a prior `set_ui_texture` call registered.
    pub texture: u64,
    /// Scissor rect in physical pixels: (x, y, width, height).
    pub clip: (i32, i32, u32, u32),
}

/// A surface that accepts textured meshes drawn above whatever it has
/// already composited this frame.
///
/// `Send` because the consumer holds one as a field and is itself
/// registered as a bus endpoint, which `bus::Handler` requires to be
/// `Send`. A provider whose real state is thread-affine (SDL's canvas is)
/// satisfies that the same way `renderer` already does internally, with a
/// `SendWrapper` that keeps the constraint enforced rather than assumed.
pub trait DrawTarget: Send {
    /// Current surface size in physical pixels, for a consumer sizing its
    /// own output to match without holding a window handle.
    fn size(&self) -> (u32, u32);

    /// Registers or fully replaces the RGBA8 (premultiplied alpha) texture the
    /// consumer addresses as `id` in `UiMesh::texture`. `rgba.len()` must
    /// be `width * height * 4`.
    fn set_ui_texture(
        &mut self,
        id: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String>;

    /// Patches a sub-rectangle of a texture already registered by
    /// `set_ui_texture` (e.g. a font atlas growing as new glyphs are
    /// rasterized). Errors if `id` was never `set_ui_texture`-created.
    fn update_ui_texture_region(
        &mut self,
        id: u64,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String>;

    /// Drops a texture registered by `set_ui_texture`.
    fn free_ui_texture(&mut self, id: u64);

    /// A new handle onto the same surface, for another module that draws
    /// on it. Each handle has its own texture namespace, so two consumers
    /// can both use texture id `1` without overwriting each other's
    /// texture. Ids must stay below `2^48`.
    ///
    /// A consumer borrows the registered service with `get_service` and
    /// keeps a share, rather than `consume_service`-ing it, so that the
    /// service stays registered for the next module.
    fn share(&self) -> DrawTargetService;

    /// Draws one textured triangle mesh above every batch composited this
    /// frame (Docs: Presentation design). The caller is responsible for
    /// calling this after the surface's own `render` phase has run.
    fn draw_ui_mesh(&mut self, mesh: &UiMesh) -> Result<(), String>;
}

/// The service value itself: the provider `provide`s one of these, and
/// each consumer borrows it and keeps its own `share`.
///
/// A boxed trait object rather than the trait alone because
/// `ServiceRegistry` keys on a concrete `TypeId`, and both sides must name
/// the same one — `Box<dyn DrawTarget>` is that shared name.
pub type DrawTargetService = Box<dyn DrawTarget>;
