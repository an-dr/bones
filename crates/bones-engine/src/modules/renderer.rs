//! Renderer module (Docs: Native modules design, ADR-002, ADR-017): executes `gfx/*`
//! draw commands against one SDL window. A `crate::infra::bus::Module`: construction is
//! two-stage — `new` takes only a `Logger`, real SDL setup waits for
//! `init` to consume the `window-surface` service (the window itself,
//! provided by whoever configured one — `Kernel::build` today).

mod circle_geometry;
mod frame_capture;
mod inner;
mod pass;
mod renderer_module;
mod retained_draw;
mod screen;
mod shared_inner;
mod straight_alpha;
mod text_alignment;
mod text_rasterizer;
mod window_capture;

pub use renderer_module::Renderer;
