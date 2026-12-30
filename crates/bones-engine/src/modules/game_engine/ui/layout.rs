//! Resolving a document against values, then laying it out with taffy.
//!
//! `build` runs in two passes. First it resolves the document: bindings are
//! filled in, hidden nodes dropped, lists expanded, and each node's style
//! merged from theme, class, and its own fields. Then the resolved tree is
//! laid out by taffy against the canvas, and flattened into `Placed` nodes
//! in paint order, each with its rectangle in canvas coordinates.

use std::collections::{BTreeMap, BTreeSet};

use taffy::prelude::*;
use taffy::{compute_leaf_layout, AvailableSpace, LayoutInput, LayoutOutput};

use crate::modules::game_engine::ui::fonts::Fonts;
use crate::modules::game_engine::ui::model::{
    Align as UiAlign, BoolOrBinding, Direction, Document, Edges, Justify as UiJustify, Kind,
    Length, Node, NumberOrBinding, Position as UiPosition, Style as UiStyle, TextAlign,
};
use crate::modules::game_engine::ui::paint::Rect;
use crate::modules::game_engine::ui::value::{Scope, Value};
use crate::modules::game_engine::ui::widget::Widgets;

pub(crate) const DEFAULT_TEXT_SIZE: f32 = 18.0;
const DEFAULT_BAR_HEIGHT: f32 = 8.0;
const DEFAULT_INPUT_WIDTH: f32 = 200.0;
const DEFAULT_INPUT_LENGTH: usize = 32;

/// A node after layout, in paint order.
#[derive(Debug, Clone)]
pub(crate) struct Placed {
    pub kind: Kind,
    pub id: Option<String>,
    pub depth: usize,
    pub rect: Rect,
    pub style: UiStyle,
    pub text: Option<String>,
    pub action: Option<String>,
    pub disabled: bool,
    pub ratio: f32,
    pub slider: Option<Slider>,
    pub fill: Option<String>,
    pub image: Option<String>,
    pub src: Option<[u32; 4]>,
    pub input: Option<Field>,
    /// A widget node's name and parameters.
    pub widget: Option<(String, serde_json::Value)>,
    pub scroll: Option<Scrolling>,
    /// The viewport of the scroll containers around it.
    pub clip: Option<Rect>,
    /// The key of the innermost scroll container around it.
    pub scroller: Option<String>,
    /// Identifies a button across rebuilds: its id, else its action, else its tree path.
    pub key: String,
}

/// What the player has typed into an input.
#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub value: String,
    pub placeholder: String,
    /// The value it edits.
    pub binding: Option<String>,
    /// The most characters it takes.
    pub max: usize,
}

/// How far a scroll container is scrolled.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scrolling {
    pub offset: f32,
    pub max: f32,
    /// Nothing inside takes focus, so the container does.
    pub leaf: bool,
}

/// A slider's numbers.
#[derive(Debug, Clone)]
pub(crate) struct Slider {
    pub value: f64,
    pub max: f64,
    /// The value it shows, which a change also sets.
    pub binding: Option<String>,
}

impl Placed {
    /// Whether focus and the pointer stop here.
    pub fn focusable(&self) -> bool {
        let takes = match self.kind {
            Kind::Button | Kind::Slider | Kind::Input => true,
            Kind::Widget => self.action.is_some(),
            Kind::Scroll => self.scroll.is_some_and(|s| s.leaf && s.max > 0.0),
            _ => false,
        };
        takes && !self.disabled
    }

    /// Whether any of it can be seen through its scroll containers.
    pub fn visible(&self) -> bool {
        self.clip
            .is_none_or(|area| self.rect.intersect(area).is_some())
    }
}

/// Problems found while resolving, reported by `Ui::diagnostics`.
#[derive(Debug, Default)]
pub(crate) struct Problems {
    pub missing_bindings: BTreeSet<String>,
    pub other: BTreeSet<String>,
}

struct Resolved {
    kind: Kind,
    id: Option<String>,
    style: UiStyle,
    text: Option<String>,
    action: Option<String>,
    disabled: bool,
    ratio: f32,
    slider: Option<Slider>,
    fill: Option<String>,
    image: Option<String>,
    src: Option<[u32; 4]>,
    input: Option<Field>,
    widget: Option<(String, serde_json::Value)>,
    path: String,
    children: Vec<Resolved>,
}

/// What a leaf measures as, for taffy.
enum Measure {
    Text {
        font: String,
        size: f32,
        text: String,
        /// Whether it breaks into lines to fit its width, as a label does.
        wraps: bool,
    },
    /// An image or a widget.
    Fixed { width: f32, height: f32 },
}

/// Image sizes, by registered name.
pub(crate) type ImageSizes = BTreeMap<String, (u32, u32)>;

/// What a screen is laid out from.
pub(crate) struct Sources<'a> {
    pub values: &'a BTreeMap<String, Value>,
    pub strings: &'a BTreeMap<String, String>,
    pub fonts: &'a Fonts,
    pub images: &'a ImageSizes,
    pub widgets: &'a Widgets,
    /// Scroll offsets by container key.
    pub scrolls: &'a BTreeMap<String, f32>,
}

pub(crate) fn build(
    doc: &Document,
    sources: &Sources<'_>,
    canvas: (u32, u32),
    problems: &mut Problems,
) -> Vec<Placed> {
    let scope = Scope {
        values: sources.values,
        strings: sources.strings,
        item: None,
    };
    let Some(root) = resolve(doc, &doc.root, &scope, "root".to_owned(), problems) else {
        return Vec::new();
    };
    let (fonts, images) = (sources.fonts, sources.images);
    check_style_refs(&root, fonts, images, problems);
    check_widgets(&root, sources.widgets, problems);

    let mut tree: TaffyTree<Measure> = TaffyTree::new();
    let root_id = to_taffy(&mut tree, &root, sources);
    let available = Size {
        width: AvailableSpace::Definite(canvas.0 as f32),
        height: AvailableSpace::Definite(canvas.1 as f32),
    };
    tree.compute_layout_with_measure(root_id, available, |inputs, _, context, style| {
        measure_leaf(inputs, context, style, fonts)
    })
    .expect("layout of a tree we just built cannot fail");

    let mut placed = Vec::new();
    let around = Around {
        origin: (0.0, 0.0),
        depth: 0,
        clip: None,
        scroller: None,
    };
    flatten(&tree, root_id, &root, &around, sources.scrolls, &mut placed);
    placed
}

fn check_widgets(node: &Resolved, widgets: &Widgets, problems: &mut Problems) {
    if let Some((name, _)) = &node.widget {
        if !widgets.contains(name) {
            problems.other.insert(format!("unknown widget `{name}`"));
        }
    }
    for child in &node.children {
        check_widgets(child, widgets, problems);
    }
}

/// Parameters with the bindings in their strings filled in.
fn interpolated(
    value: &serde_json::Value,
    scope: &Scope<'_>,
    missing: &mut BTreeSet<String>,
) -> serde_json::Value {
    use serde_json::Value as Json;
    match value {
        Json::String(text) => Json::String(scope.interpolate(text, missing)),
        Json::Array(items) => Json::Array(
            items
                .iter()
                .map(|item| interpolated(item, scope, missing))
                .collect(),
        ),
        Json::Object(fields) => Json::Object(
            fields
                .iter()
                .map(|(key, item)| (key.clone(), interpolated(item, scope, missing)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn resolve(
    doc: &Document,
    node: &Node,
    scope: &Scope<'_>,
    path: String,
    problems: &mut Problems,
) -> Option<Resolved> {
    let missing = &mut problems.missing_bindings;
    let visible = match &node.visible {
        None | Some(BoolOrBinding::Bool(true)) => true,
        Some(BoolOrBinding::Bool(false)) => false,
        Some(BoolOrBinding::Binding(name)) => scope.bool(name, missing),
    };
    if !visible {
        return None;
    }

    let style = resolved_style(doc, node, problems);
    let missing = &mut problems.missing_bindings;
    let text = node.text.as_ref().map(|t| scope.interpolate(t, missing));
    let action = node.action.as_ref().map(|a| scope.interpolate(a, missing));
    let disabled = match &node.disabled {
        None => false,
        Some(BoolOrBinding::Bool(flag)) => *flag,
        Some(BoolOrBinding::Binding(name)) => scope.bool(name, missing),
    };
    let number =
        |field: &Option<NumberOrBinding>, default: f64, missing: &mut BTreeSet<String>| match field
        {
            None => default,
            Some(NumberOrBinding::Number(n)) => *n,
            Some(NumberOrBinding::Binding(name)) => scope.number(name, missing),
        };
    let mut slider = None;
    let ratio = if matches!(node.kind, Kind::Bar | Kind::Slider) {
        let value = number(&node.value, 0.0, missing);
        let max = number(&node.max, 1.0, missing);
        if node.kind == Kind::Slider && max > 0.0 {
            slider = Some(Slider {
                value: value.clamp(0.0, max),
                max,
                binding: match &node.value {
                    Some(NumberOrBinding::Binding(name)) => Some(name.clone()),
                    _ => None,
                },
            });
        }
        if max > 0.0 {
            (value / max).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    } else {
        0.0
    };

    let input = (node.kind == Kind::Input).then(|| {
        let binding = match &node.value {
            Some(NumberOrBinding::Binding(name)) => Some(name.clone()),
            _ => None,
        };
        // Nothing typed yet is not a mistake.
        let value = binding
            .as_ref()
            .and_then(|name| scope.values.get(name))
            .map(Value::to_string)
            .unwrap_or_default();
        let max = match &node.max {
            Some(NumberOrBinding::Number(n)) => n.max(0.0) as usize,
            _ => DEFAULT_INPUT_LENGTH,
        };
        Field {
            value,
            placeholder: text.clone().unwrap_or_default(),
            binding,
            max,
        }
    });
    let text = match &input {
        Some(field) => Some(field.value.clone()),
        None => text,
    };
    let widget = (node.kind == Kind::Widget).then(|| {
        let name = node.widget.clone().unwrap_or_default();
        let params = node.params.as_ref().map_or(serde_json::Value::Null, |p| {
            interpolated(p, scope, &mut problems.missing_bindings)
        });
        (name, params)
    });

    let (kind, children) = match node.kind {
        Kind::List => {
            let kind = match node.direction {
                Some(Direction::Row) => Kind::Row,
                _ => Kind::Column,
            };
            let mut children = Vec::new();
            match (&node.items, &node.template) {
                (Some(items), Some(template)) => {
                    let records = scope.list(items, &mut problems.missing_bindings);
                    for (index, record) in records.iter().enumerate() {
                        let item_scope = Scope {
                            values: scope.values,
                            strings: scope.strings,
                            item: Some((index, record)),
                        };
                        let child_path = format!("{path}[{index}]");
                        if let Some(child) =
                            resolve(doc, template, &item_scope, child_path, problems)
                        {
                            children.push(child);
                        }
                    }
                }
                _ => {
                    problems
                        .other
                        .insert(format!("{path}: a list needs both `items` and `template`"));
                }
            }
            (kind, children)
        }
        kind => {
            let children = node
                .children
                .iter()
                .enumerate()
                .filter_map(|(i, child)| {
                    resolve(doc, child, scope, format!("{path}.children[{i}]"), problems)
                })
                .collect();
            (kind, children)
        }
    };

    Some(Resolved {
        kind,
        id: node.id.clone(),
        style,
        text,
        action,
        disabled,
        ratio,
        slider,
        fill: node.fill.clone(),
        image: node.image.clone(),
        src: node.src,
        input,
        widget,
        path,
        children,
    })
}

/// Theme default for the node's type, then its class, then its own fields.
fn resolved_style(doc: &Document, node: &Node, problems: &mut Problems) -> UiStyle {
    let mut style = UiStyle {
        size: doc.theme.text_size,
        ..UiStyle::default()
    };
    if node.kind == Kind::Button {
        style.text_align = Some(TextAlign::Center);
    }
    let theme_default = match node.kind {
        Kind::Button | Kind::Input => doc.theme.button.as_ref(),
        Kind::Label => doc.theme.label.as_ref(),
        Kind::Bar | Kind::Slider => doc.theme.bar.as_ref(),
        _ => None,
    };
    if let Some(theme_default) = theme_default {
        style.merge(theme_default);
    }
    if let Some(class) = &node.class {
        match doc.styles.get(class) {
            Some(class_style) => style.merge(class_style),
            None => {
                problems.other.insert(format!("unknown class `{class}`"));
            }
        }
    }
    style.merge(&node.style);
    style
}

fn check_style_refs(node: &Resolved, fonts: &Fonts, images: &ImageSizes, problems: &mut Problems) {
    if let Some(font) = &node.style.font {
        if !fonts.has(font) {
            problems.other.insert(format!("unknown font `{font}`"));
        }
    }
    if let Some(image) = &node.image {
        if !images.contains_key(image) {
            problems.other.insert(format!("unknown image `{image}`"));
        }
    }
    for child in &node.children {
        check_style_refs(child, fonts, images, problems);
    }
}

fn length<T>(value: &Length) -> T
where
    T: FromLength + FromPercent + TaffyAuto,
{
    match value {
        Length::Px(px) => T::from_length(*px),
        Length::Text(text) => {
            let text = text.trim();
            match text.strip_suffix('%').map(|n| n.trim().parse::<f32>()) {
                Some(Ok(percent)) => T::from_percent(percent / 100.0),
                _ => match text.parse::<f32>() {
                    Ok(px) => T::from_length(px),
                    Err(_) => T::AUTO,
                },
            }
        }
    }
}

fn edges<T: FromLength + Copy>(value: &Option<Edges>) -> Option<taffy::Rect<T>> {
    let edges = match value.as_ref()? {
        Edges::All(v) => [*v; 4],
        Edges::List(list) => match list.as_slice() {
            [v] => [*v; 4],
            [vertical, horizontal] => [*vertical, *horizontal, *vertical, *horizontal],
            [top, right, bottom, left] => [*top, *right, *bottom, *left],
            _ => [0.0; 4],
        },
    };
    Some(taffy::Rect {
        top: T::from_length(edges[0]),
        right: T::from_length(edges[1]),
        bottom: T::from_length(edges[2]),
        left: T::from_length(edges[3]),
    })
}

fn align(value: UiAlign) -> AlignItems {
    match value {
        UiAlign::Start => AlignItems::START,
        UiAlign::Center => AlignItems::CENTER,
        UiAlign::End => AlignItems::END,
        UiAlign::Stretch => AlignItems::STRETCH,
    }
}

fn taffy_style(node: &Resolved) -> Style {
    let ui = &node.style;
    let mut style = Style::default();
    match node.kind {
        Kind::Row => style.flex_direction = FlexDirection::Row,
        Kind::Stack => {
            style.display = Display::Grid;
            style.grid_template_columns = vec![fr(1.0)];
            style.grid_template_rows = vec![fr(1.0)];
        }
        _ => style.flex_direction = FlexDirection::Column,
    }
    if let Some(v) = &ui.width {
        style.size.width = length(v);
    }
    if let Some(v) = &ui.height {
        style.size.height = length(v);
    }
    if matches!(node.kind, Kind::Bar | Kind::Slider) && ui.height.is_none() {
        style.size.height = Dimension::from_length(DEFAULT_BAR_HEIGHT);
    }
    // An input keeps its width while its text changes.
    if node.kind == Kind::Input && ui.width.is_none() {
        style.size.width = Dimension::from_length(DEFAULT_INPUT_WIDTH);
    }
    if node.kind == Kind::Scroll {
        style.overflow.y = taffy::Overflow::Scroll;
    }
    if let Some(v) = &ui.min_width {
        style.min_size.width = length(v);
    }
    if let Some(v) = &ui.min_height {
        style.min_size.height = length(v);
    }
    if let Some(v) = &ui.max_width {
        style.max_size.width = length(v);
    }
    if let Some(v) = &ui.max_height {
        style.max_size.height = length(v);
    }
    if let Some(padding) = edges(&ui.padding) {
        style.padding = padding;
    }
    if let Some(margin) = edges(&ui.margin) {
        style.margin = margin;
    }
    if let Some(width) = ui.border_width {
        style.border = taffy::Rect {
            top: LengthPercentage::from_length(width),
            right: LengthPercentage::from_length(width),
            bottom: LengthPercentage::from_length(width),
            left: LengthPercentage::from_length(width),
        };
    }
    if let Some(gap) = ui.gap {
        style.gap = Size {
            width: LengthPercentage::from_length(gap),
            height: LengthPercentage::from_length(gap),
        };
    }
    if let Some(grow) = ui.grow {
        style.flex_grow = grow;
    }
    if let Some(shrink) = ui.shrink {
        style.flex_shrink = shrink;
    }
    if let Some(value) = ui.align_items {
        style.align_items = align(value);
    }
    if let Some(value) = ui.align_self {
        style.align_self = Some(align(value));
    }
    if let Some(value) = ui.justify {
        style.justify_content = match value {
            UiJustify::Start => JustifyContent::START,
            UiJustify::Center => JustifyContent::CENTER,
            UiJustify::End => JustifyContent::END,
            UiJustify::SpaceBetween => JustifyContent::SPACE_BETWEEN,
            UiJustify::SpaceAround => JustifyContent::SPACE_AROUND,
            UiJustify::SpaceEvenly => JustifyContent::SPACE_EVENLY,
        };
    }
    if ui.position == Some(UiPosition::Absolute) {
        style.position = Position::Absolute;
    }
    for (field, slot) in [
        (&ui.left, &mut style.inset.left),
        (&ui.top, &mut style.inset.top),
        (&ui.right, &mut style.inset.right),
        (&ui.bottom, &mut style.inset.bottom),
    ] {
        if let Some(v) = field {
            *slot = length(v);
        }
    }
    style
}

fn to_taffy(tree: &mut TaffyTree<Measure>, node: &Resolved, sources: &Sources<'_>) -> NodeId {
    let style = taffy_style(node);
    let images = sources.images;
    // A stack is a one-cell grid: every child occupies that cell.
    let stack_child_style = |child: &Resolved| -> Style {
        let mut style = taffy_style(child);
        style.grid_row = Line {
            start: line(1),
            end: span(1),
        };
        style.grid_column = Line {
            start: line(1),
            end: span(1),
        };
        style
    };
    match node.kind {
        Kind::Label | Kind::Button | Kind::Input => {
            let size = node.style.size.unwrap_or(DEFAULT_TEXT_SIZE);
            let font = node.style.font.clone().unwrap_or_else(|| "default".into());
            let text = node.text.clone().unwrap_or_default();
            let wraps = node.kind == Kind::Label;
            let measure = Measure::Text {
                font,
                size,
                text,
                wraps,
            };
            tree.new_leaf_with_context(style, measure)
                .expect("taffy leaf")
        }
        Kind::Image => {
            let (w, h) = match (node.src, node.image.as_ref().and_then(|i| images.get(i))) {
                (Some([_, _, w, h]), _) => (w, h),
                (None, Some(&(w, h))) => (w, h),
                (None, None) => (0, 0),
            };
            tree.new_leaf_with_context(
                style,
                Measure::Fixed {
                    width: w as f32,
                    height: h as f32,
                },
            )
            .expect("taffy leaf")
        }
        Kind::Widget => {
            let (width, height) = node
                .widget
                .as_ref()
                .and_then(|(name, params)| Some(sources.widgets.get(name)?.measure(params)))
                .unwrap_or_default();
            tree.new_leaf_with_context(style, Measure::Fixed { width, height })
                .expect("taffy leaf")
        }
        Kind::Bar | Kind::Slider | Kind::Spacer => tree.new_leaf(style).expect("taffy leaf"),
        _ => {
            let children: Vec<NodeId> = node
                .children
                .iter()
                .map(|child| {
                    let id = to_taffy(tree, child, sources);
                    if node.kind == Kind::Stack {
                        tree.set_style(id, stack_child_style(child))
                            .expect("taffy style");
                    }
                    // What scrolls keeps its size instead of squeezing in.
                    if node.kind == Kind::Scroll {
                        let mut style = tree.style(id).expect("taffy style").clone();
                        style.flex_shrink = child.style.shrink.unwrap_or(0.0);
                        tree.set_style(id, style).expect("taffy style");
                    }
                    id
                })
                .collect();
            tree.new_with_children(style, &children)
                .expect("taffy node")
        }
    }
}

fn measure_leaf(
    inputs: LayoutInput,
    context: Option<&mut Measure>,
    style: &Style,
    fonts: &Fonts,
) -> LayoutOutput {
    compute_leaf_layout(
        inputs,
        style,
        |_, _| 0.0,
        |known, available| {
            let content = match context.as_deref() {
                Some(Measure::Text {
                    font,
                    size,
                    text,
                    wraps,
                }) => {
                    let line = if text.is_empty() { " " } else { text };
                    let limit = match (known.width, available.width) {
                        (Some(width), _) | (None, AvailableSpace::Definite(width)) => Some(width),
                        // As narrow as its longest word, so that a row can
                        // shrink the text instead of overflowing.
                        (None, AvailableSpace::MinContent) => Some(0.0),
                        _ => None,
                    };
                    let (w, h) = if *wraps {
                        fonts.measure_wrapped(font, *size, line, limit)
                    } else {
                        fonts.measure(font, *size, line)
                    };
                    let w = if text.is_empty() { 0.0 } else { w };
                    Size {
                        width: w,
                        height: h,
                    }
                }
                Some(Measure::Fixed { width, height }) => Size {
                    width: *width,
                    height: *height,
                },
                None => Size::ZERO,
            };
            Size {
                width: known.width.unwrap_or(content.width),
                height: known.height.unwrap_or(content.height),
            }
        },
    )
}

/// What a node inherits from the nodes around it.
struct Around {
    origin: (f32, f32),
    depth: usize,
    clip: Option<Rect>,
    scroller: Option<String>,
}

fn flatten(
    tree: &TaffyTree<Measure>,
    id: NodeId,
    node: &Resolved,
    around: &Around,
    scrolls: &BTreeMap<String, f32>,
    out: &mut Vec<Placed>,
) {
    let layout = tree.layout(id).expect("laid-out node");
    let x = around.origin.0 + layout.location.x;
    let y = around.origin.1 + layout.location.y;
    let key = node
        .id
        .clone()
        .or_else(|| node.action.clone())
        .unwrap_or_else(|| node.path.clone());
    let rect = Rect::new(
        x.round() as i32,
        y.round() as i32,
        layout.size.width.round().max(0.0) as u32,
        layout.size.height.round().max(0.0) as u32,
    );
    let children = tree.children(id).expect("children of a laid-out node");
    let scroll = (node.kind == Kind::Scroll).then(|| {
        let bottom = children
            .iter()
            .filter_map(|&child| tree.layout(child).ok())
            .map(|child| child.location.y + child.size.height + child.margin.bottom)
            .fold(0.0_f32, f32::max);
        let end = bottom + layout.padding.bottom + layout.border.bottom;
        let max = (end - layout.size.height).max(0.0).round();
        let offset = scrolls.get(&key).copied().unwrap_or(0.0).clamp(0.0, max);
        Scrolling {
            offset,
            max,
            leaf: true,
        }
    });
    let at = out.len();
    out.push(Placed {
        kind: node.kind,
        id: node.id.clone(),
        depth: around.depth,
        rect,
        style: node.style.clone(),
        text: node.text.clone(),
        action: node.action.clone(),
        disabled: node.disabled,
        ratio: node.ratio,
        slider: node.slider.clone(),
        fill: node.fill.clone(),
        image: node.image.clone(),
        src: node.src,
        input: node.input.clone(),
        widget: node.widget.clone(),
        scroll,
        clip: around.clip,
        scroller: around.scroller.clone(),
        key: key.clone(),
    });
    let inside = match scroll {
        Some(scroll) => Around {
            origin: (x, y - scroll.offset),
            depth: around.depth + 1,
            clip: Some(match around.clip {
                Some(outer) => outer.intersect(rect).unwrap_or_default(),
                None => rect,
            }),
            scroller: Some(key),
        },
        None => Around {
            origin: (x, y),
            depth: around.depth + 1,
            clip: around.clip,
            scroller: around.scroller.clone(),
        },
    };
    for (child_id, child) in children.into_iter().zip(&node.children) {
        flatten(tree, child_id, child, &inside, scrolls, out);
    }
    let takes_focus = out[at + 1..].iter().any(Placed::focusable);
    if let Some(scroll) = &mut out[at].scroll {
        scroll.leaf = !takes_focus;
    }
}

/// Content box: the rectangle inside border and padding.
pub(crate) fn content_rect(placed: &Placed) -> Rect {
    let border = placed.style.border_width.unwrap_or(0.0);
    let pad = edges::<f32>(&placed.style.padding).unwrap_or(taffy::Rect {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    });
    let left = (pad.left + border).round() as i32;
    let top = (pad.top + border).round() as i32;
    let right = (pad.right + border).round() as i32;
    let bottom = (pad.bottom + border).round() as i32;
    Rect::new(
        placed.rect.x + left,
        placed.rect.y + top,
        (placed.rect.w as i32 - left - right).max(0) as u32,
        (placed.rect.h as i32 - top - bottom).max(0) as u32,
    )
}
