//! egui UI module (ADR-005, Docs: Presentation design): decodes `ui/spec`
//! messages into an embedded `egui::Context`, publishes per-owner
//! `ui/<owner>/<event>` messages back, and submits the tessellated output
//! through the `draw-target` service (Docs: Native modules design) it consumes
//! at `init`.
//!
//! This module does not depend on the `renderer` module and never names
//! it: any module providing a surface can back it, which is what makes
//! `renderer` replaceable without touching anything here.

mod chrome;
mod display_scale;
mod draw_context;
mod fonts;
mod gallery;
mod input_translation;
mod kind;
mod look;
mod media;
mod native_door;
mod output_translation;
mod platform_output;
mod registry;
mod standard;
mod tree;
mod ui_module;

pub use bones_engine_messages::ui::Event;
pub use draw_context::DrawContext;
pub use egui;
pub use kind::Kind;
pub use ui_module::Ui;
