//! Game screens as data: menus, HUDs, and dialogs described as documents,
//! laid out with flexbox, and drawn above the gfx scene.
//!
//! - [`GameUi`] is the native module. Register it with `.module(...)`;
//!   owners talk to it over the `game-ui/*` topics.
//! - [`Ui`] is one screen, with no engine attached: documents, values,
//!   input, a draw list, and a layout dump. The module runs one per shown
//!   screen; tests use it directly.
//!
//! The README describes the document format.

mod clip;
mod fonts;
mod images;
mod layout;
mod mesh;
mod model;
mod module;
mod paint;
mod plain_ui;
mod screens;
mod transition;
mod value;
mod widget;

pub use fonts::AtlasImage;
pub use model::{
    Align, BoolOrBinding, Direction, Document, Edges, Justify, Kind, Length, Node, NumberOrBinding,
    Position, StateStyle, Style, TextAlign, Theme,
};
pub use module::GameUi;
pub use paint::{Color, DrawCommand, Frame, ImageInfo, Rect, SpriteSource};
pub use plain_ui::{Error, Input, Key, Ui};
pub use transition::Transition;
pub use value::{record, Record, Value};
pub use widget::{Canvas, Widget, Widgets};

/// Parses a JSON document without creating a screen; the error names the JSON path at fault.
pub fn parse_document(json: &str) -> Result<Document, Error> {
    plain_ui::parse_document(json, &Widgets::default())
}

/// The JSON Schema of documents, for editors and validators. Committed as
/// `schemas/game-engine-ui.schema.json`; the user guide's document table is made
/// from it.
pub fn schema_json() -> String {
    let schema = schemars::schema_for!(Document);
    serde_json::to_string_pretty(&schema).expect("a schema serialises") + "\n"
}

#[cfg(test)]
mod tests;
