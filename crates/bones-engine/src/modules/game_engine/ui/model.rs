//! The document model: what a screen is, as data.
//!
//! Every type here deserialises from the JSON documents described in the
//! crate README, and the JSON Schema is generated from these same types, so
//! the README, the schema, and the code cannot drift apart silently.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::modules::game_engine::ui::transition::Transition;

/// A whole screen: theme, reusable styles, and the node tree.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Named colours, default text settings, and default styles per node type.
    #[serde(default)]
    pub theme: Theme,
    /// Reusable styles, applied to a node by its `class`.
    #[serde(default)]
    pub styles: BTreeMap<String, Style>,
    /// The action Back (Escape, gamepad B) sends from anywhere on the screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// Which screen is above which: a higher one is drawn on top. All screens
    /// are above the game's own drawing.
    #[serde(default = "default_layer")]
    pub layer: u8,
    /// The node laid out against the whole canvas; empty when unset, as in a theme-only document.
    #[serde(default)]
    pub root: Node,
    /// The name of a theme-only document the same owner showed, whose
    /// theme and styles this document inherits where it sets none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// How the screen arrives when shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enter: Option<Transition>,
    /// How the screen leaves when hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<Transition>,
}

impl Document {
    /// Whether this document only carries a theme and styles for others to extend.
    pub fn is_theme_only(&self) -> bool {
        self.root == Node::default()
    }

    /// Takes theme colours, theme settings, and styles from `base` wherever
    /// this document does not set its own, so screens can share one theme.
    pub fn inherit(&mut self, base: &Document) {
        for (name, color) in &base.theme.colors {
            self.theme
                .colors
                .entry(name.clone())
                .or_insert_with(|| color.clone());
        }
        if self.theme.text_size.is_none() {
            self.theme.text_size = base.theme.text_size;
        }
        if self.theme.button.is_none() {
            self.theme.button = base.theme.button.clone();
        }
        if self.theme.label.is_none() {
            self.theme.label = base.theme.label.clone();
        }
        if self.theme.bar.is_none() {
            self.theme.bar = base.theme.bar.clone();
        }
        for (name, style) in &base.styles {
            self.styles
                .entry(name.clone())
                .or_insert_with(|| style.clone());
        }
    }
}

fn default_layer() -> u8 {
    200
}

/// Document-wide defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// Colour names usable wherever a colour is expected. `text` is the default text colour.
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    /// Default text size in pixels (18 when unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_size: Option<f32>,
    /// Default style of every `button`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<Style>,
    /// Default style of every `label`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Style>,
    /// Default style of every `bar`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar: Option<Style>,
}

/// What a node is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Kind {
    /// Children top to bottom.
    #[default]
    Column,
    /// Children left to right.
    Row,
    /// Children on top of each other, each filling the stack.
    Stack,
    /// Text.
    Label,
    /// Focusable text that sends its action when activated.
    Button,
    /// A progress or health bar.
    Bar,
    /// A focusable bar whose value left and right, or a click, change.
    Slider,
    /// A registered image.
    Image,
    /// Empty space.
    Spacer,
    /// Repeats `template` for every record of a list value.
    List,
    /// A focusable line the player types into.
    Input,
    /// Children top to bottom in a viewport that scrolls.
    Scroll,
    /// A node type the game registered; naming it as the `type` does this.
    Widget,
}

/// The node types documents know without registration.
pub(crate) const BUILT_IN_KINDS: &[&str] = &[
    "column", "row", "stack", "label", "button", "bar", "slider", "image", "spacer", "list",
    "input", "scroll", "widget",
];

/// One node of the tree. Fields that do not apply to the node's `type` are ignored.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Node {
    /// What the node is.
    #[serde(rename = "type")]
    pub kind: Kind,
    /// Names the node in `layout_dump` and for `Ui::focus`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of an entry in the document's `styles`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// `true`, `false`, or a binding name holding a bool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<BoolOrBinding>,
    /// Child nodes of `column`, `row`, and `stack`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
    /// Text of a `label` or `button`; `{name}` inserts a value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Action a `button` sends; `{name}` inserts a value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Whether a `button` is disabled: `true`, `false`, or a binding name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<BoolOrBinding>,
    /// Current value of a `bar` or `slider`: a number or a binding name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<NumberOrBinding>,
    /// Full value of a `bar` or `slider` (1 when unset): a number or a binding name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<NumberOrBinding>,
    /// Colour of a `bar`'s filled part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Name of a registered image, for an `image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Source rectangle `[x, y, w, h]` within the image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<[u32; 4]>,
    /// Binding name of the list value a `list` repeats over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<String>,
    /// The node a `list` repeats; `{item.field}` and `{index}` refer to the current record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Box<Node>>,
    /// Direction a `list` repeats in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
    /// The registered widget a `widget` node is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<String>,
    /// What a widget is given; `{name}` in its strings inserts a value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    /// Layout and appearance.
    #[serde(flatten)]
    pub style: Style,
}

/// Direction of a `list`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[expect(clippy::exhaustive_enums)]
pub enum Direction {
    /// Top to bottom.
    Column,
    /// Left to right.
    Row,
}

/// Layout and appearance fields, shared by nodes, `styles`, and theme defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// Width: pixels, `"50%"`, or `"auto"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<Length>,
    /// Height: pixels, `"50%"`, or `"auto"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<Length>,
    /// Minimum width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_width: Option<Length>,
    /// Minimum height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_height: Option<Length>,
    /// Maximum width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Length>,
    /// Maximum height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<Length>,
    /// Space inside the border: `n`, `[vertical, horizontal]`, or `[top, right, bottom, left]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub padding: Option<Edges>,
    /// Space outside the border, in the same forms as `padding`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin: Option<Edges>,
    /// Pixels between children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<f32>,
    /// Flex grow factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grow: Option<f32>,
    /// Flex shrink factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrink: Option<f32>,
    /// Cross-axis alignment of the children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align_items: Option<Align>,
    /// Cross-axis alignment of this node within its parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align_self: Option<Align>,
    /// Main-axis distribution of the children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justify: Option<Justify>,
    /// `relative` (in the flow) or `absolute` (placed by `left`/`top`/`right`/`bottom`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    /// Offset from the parent's left edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Length>,
    /// Offset from the parent's top edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<Length>,
    /// Offset from the parent's right edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<Length>,
    /// Offset from the parent's bottom edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Length>,
    /// Fill colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// Border colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_color: Option<String>,
    /// Border width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_width: Option<f32>,
    /// Text colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Text size in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    /// Name of a loaded font.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Horizontal text alignment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_align: Option<TextAlign>,
    /// Appearance while focused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focused: Option<StateStyle>,
    /// Appearance while pressed by the pointer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<StateStyle>,
    /// Appearance while disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_style: Option<StateStyle>,
}

/// The appearance fields a state replaces.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StateStyle {
    /// Fill colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// Border colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_color: Option<String>,
    /// Border width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border_width: Option<f32>,
    /// Text colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// A size: pixels, a percentage string such as `"50%"`, or `"auto"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Length {
    /// Pixels in the logical canvas.
    Px(f32),
    /// `"50%"` or `"auto"`.
    Text(String),
}

/// Edge sizes: one value, `[vertical, horizontal]`, or `[top, right, bottom, left]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[expect(clippy::exhaustive_enums)]
pub enum Edges {
    /// The same on every side.
    All(f32),
    /// Two or four values.
    List(Vec<f32>),
}

/// A number, or the name of a value holding one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[expect(clippy::exhaustive_enums)]
pub enum NumberOrBinding {
    /// A fixed number.
    Number(f64),
    /// A binding name.
    Binding(String),
}

/// A bool, or the name of a value holding one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[expect(clippy::exhaustive_enums)]
pub enum BoolOrBinding {
    /// A fixed bool.
    Bool(bool),
    /// A binding name.
    Binding(String),
}

/// Cross-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Align {
    /// Start edge.
    Start,
    /// Centre.
    Center,
    /// End edge.
    End,
    /// Fill the cross axis.
    Stretch,
}

/// Main-axis distribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Justify {
    /// Packed at the start.
    Start,
    /// Packed in the centre.
    Center,
    /// Packed at the end.
    End,
    /// First and last at the edges, equal space between.
    SpaceBetween,
    /// Equal space around each child.
    SpaceAround,
    /// Equal space between and at the edges.
    SpaceEvenly,
}

/// How a node takes part in layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Position {
    /// In the flow.
    Relative,
    /// Out of the flow, placed by `left`/`top`/`right`/`bottom`.
    Absolute,
}

/// Horizontal text alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[expect(clippy::exhaustive_enums)]
pub enum TextAlign {
    /// Left edge.
    Left,
    /// Centre.
    Center,
    /// Right edge.
    Right,
}

macro_rules! merge_fields {
    ($target:expr, $over:expr; $($field:ident),* $(,)?) => {
        $( if $over.$field.is_some() { $target.$field = $over.$field.clone(); } )*
    };
}

impl Style {
    /// Overrides every field `over` sets.
    pub fn merge(&mut self, over: &Style) {
        merge_fields!(self, over;
            width, height, min_width, min_height, max_width, max_height,
            padding, margin, gap, grow, shrink, align_items, align_self, justify,
            position, left, top, right, bottom, background, border_color,
            border_width, color, size, font, text_align, focused, pressed,
            disabled_style,
        );
    }

    /// Replaces the appearance fields `state` sets.
    pub fn apply_state(&mut self, state: &StateStyle) {
        merge_fields!(self, state; background, border_color, border_width, color);
    }
}

/// Field names a node accepts: its own and the style fields.
pub(crate) const NODE_FIELDS: &[&str] = &[
    "type",
    "id",
    "class",
    "visible",
    "children",
    "text",
    "action",
    "disabled",
    "value",
    "max",
    "fill",
    "image",
    "src",
    "items",
    "template",
    "direction",
    "widget",
    "params",
];

/// Field names of `Style`, which a node accepts too.
pub(crate) const STYLE_FIELDS: &[&str] = &[
    "width",
    "height",
    "min_width",
    "min_height",
    "max_width",
    "max_height",
    "padding",
    "margin",
    "gap",
    "grow",
    "shrink",
    "align_items",
    "align_self",
    "justify",
    "position",
    "left",
    "top",
    "right",
    "bottom",
    "background",
    "border_color",
    "border_width",
    "color",
    "size",
    "font",
    "text_align",
    "focused",
    "pressed",
    "disabled_style",
];

impl Node {
    /// A node of `kind` with nothing else set.
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    /// A `column` of `children`.
    pub fn column(children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Column)
        }
    }

    /// A `row` of `children`.
    pub fn row(children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Row)
        }
    }

    /// A `stack` of `children`.
    pub fn stack(children: Vec<Node>) -> Self {
        Self {
            children,
            ..Self::new(Kind::Stack)
        }
    }

    /// A `label` showing `text`.
    pub fn label(text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            ..Self::new(Kind::Label)
        }
    }

    /// A `button` showing `text` that sends `action`.
    pub fn button(text: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            action: Some(action.into()),
            ..Self::new(Kind::Button)
        }
    }

    /// Sets the node's `id`.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the node's `class`.
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// Merges `style` into the node's own style.
    pub fn with_style(mut self, style: Style) -> Self {
        self.style.merge(&style);
        self
    }
}
