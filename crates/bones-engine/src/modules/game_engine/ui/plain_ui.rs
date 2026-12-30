//! `Ui`: one screen's document, values, focus, and input.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fmt::Write as _;

use crate::modules::game_engine::ui::fonts::{AtlasImage, Fonts};
use crate::modules::game_engine::ui::layout::{build, ImageSizes, Placed, Problems, Sources};
use crate::modules::game_engine::ui::model::{
    Document, Kind, BUILT_IN_KINDS, NODE_FIELDS, STYLE_FIELDS,
};
use crate::modules::game_engine::ui::paint::{paint, Colors, Frame, ImageInfo, NodeState};
use crate::modules::game_engine::ui::value::{Record, Value};
use crate::modules::game_engine::ui::widget::Widgets;

/// Canvas pixels one step of the wheel or a direction key scrolls.
const SCROLL_STEP: f32 = 40.0;

/// A document that cannot be used, with where and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A UI direction or command, from whatever device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Key {
    /// Move focus up.
    Up,
    /// Move focus down.
    Down,
    /// Move focus left.
    Left,
    /// Move focus right.
    Right,
    /// Activate the focused button.
    Confirm,
    /// Send the document's `back` action.
    Back,
    /// Delete the last character of the focused input.
    Erase,
}

/// Input in logical canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Input {
    /// A direction or command.
    Key(Key),
    /// A typed character, for the focused input.
    Char(char),
    /// The wheel turned over a point.
    Wheel {
        /// Canvas x.
        x: i32,
        /// Canvas y.
        y: i32,
        /// Steps, positive away from the user, which scrolls up.
        steps: i32,
    },
    /// The pointer moved.
    PointerMove {
        /// Canvas x.
        x: i32,
        /// Canvas y.
        y: i32,
    },
    /// The primary button went down.
    PointerDown {
        /// Canvas x.
        x: i32,
        /// Canvas y.
        y: i32,
    },
    /// The primary button went up.
    PointerUp {
        /// Canvas x.
        x: i32,
        /// Canvas y.
        y: i32,
    },
}

/// One screen: a document, the values it binds to, and its focus.
pub struct Ui {
    doc: Document,
    values: BTreeMap<String, Value>,
    fonts: Fonts,
    images: BTreeMap<String, ImageInfo>,
    widgets: Widgets,
    strings: BTreeMap<String, String>,
    /// Scroll offsets by container key.
    scrolls: BTreeMap<String, f32>,
    canvas: (u32, u32),
    focused: Option<String>,
    pressed: Option<String>,
    actions: Vec<String>,
    problems: BTreeSet<String>,
}

impl Ui {
    /// A screen showing `doc`.
    pub fn new(doc: Document) -> Self {
        Self {
            doc,
            values: BTreeMap::new(),
            fonts: Fonts::new(),
            images: BTreeMap::new(),
            widgets: Widgets::default(),
            strings: BTreeMap::new(),
            scrolls: BTreeMap::new(),
            canvas: (800, 600),
            focused: None,
            pressed: None,
            actions: Vec::new(),
            problems: BTreeSet::new(),
        }
    }

    /// Parses a JSON document. The error names the JSON path at fault.
    pub fn from_json(json: &str) -> Result<Self, Error> {
        Self::with_widgets(json, Widgets::default())
    }

    /// Parses a JSON document that may name these widgets as node types.
    pub fn with_widgets(json: &str, widgets: Widgets) -> Result<Self, Error> {
        let mut ui = Self::new(parse_document(json, &widgets)?);
        ui.widgets = widgets;
        Ok(ui)
    }

    /// Draws widget nodes with these.
    pub fn set_widgets(&mut self, widgets: Widgets) {
        self.widgets = widgets;
    }

    /// The strings `{@key}` inserts, in the language to show.
    pub fn set_strings(&mut self, strings: BTreeMap<String, String>) {
        self.strings = strings;
    }

    /// Whether typing goes into the focused node.
    pub fn typing(&mut self) -> bool {
        let placed = self.layout();
        placed
            .iter()
            .any(|p| p.input.is_some() && Some(&p.key) == self.focused.as_ref())
    }

    /// Replaces the document, keeping values, fonts, and images; focus returns to the first button.
    pub fn set_document(&mut self, doc: Document) {
        self.doc = doc;
        self.focused = None;
        self.pressed = None;
        self.scrolls.clear();
    }

    /// The current document.
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// Sets a value the document binds to by `name`.
    pub fn set(&mut self, name: impl Into<String>, value: impl Into<Value>) {
        self.values.insert(name.into(), value.into());
    }

    /// Sets a list value a `list` node repeats over.
    pub fn set_list(&mut self, name: impl Into<String>, items: Vec<Record>) {
        self.values.insert(name.into(), Value::List(items));
    }

    /// The value set under `name`.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.values.get(name)
    }

    /// Adds a TTF/OTF font, used by `"font": "<name>"`.
    pub fn load_font(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.fonts.load(name, bytes).map_err(Error)
    }

    /// Makes a sprite the game loaded available as `"image": "<name>"`.
    pub fn register_image(&mut self, name: impl Into<String>, info: ImageInfo) {
        self.images.insert(name.into(), info);
    }

    /// Feeds one input; activations become actions.
    pub fn input(&mut self, input: Input) {
        let placed = self.layout();
        let buttons: Vec<&Placed> = placed
            .iter()
            .filter(|p| p.focusable() && p.visible())
            .collect();
        let current = placed
            .iter()
            .find(|p| p.focusable() && Some(&p.key) == self.focused.as_ref());
        match input {
            Input::Char(typed) => {
                if let Some((field, binding)) = current
                    .and_then(|p| Some((p.input.as_ref()?, p.input.as_ref()?.binding.clone()?)))
                {
                    if !typed.is_control() && field.value.chars().count() < field.max {
                        let value = format!("{}{typed}", field.value);
                        self.values.insert(binding, Value::Text(value));
                    }
                }
            }
            Input::Key(Key::Erase) => {
                if let Some(field) = current.and_then(|p| p.input.as_ref()) {
                    if let Some(binding) = &field.binding {
                        let mut value = field.value.clone();
                        value.pop();
                        self.values.insert(binding.clone(), Value::Text(value));
                    }
                }
            }
            Input::Wheel { x, y, steps } => {
                let under = placed
                    .iter()
                    .rev()
                    .find(|p| p.scroll.is_some() && p.visible() && p.rect.contains(x, y));
                if let Some(under) = under {
                    self.scroll_by(under, -(steps as f32) * SCROLL_STEP);
                }
            }
            Input::Key(Key::Back) => {
                if let Some(back) = self.doc.back.clone() {
                    self.actions.push(back);
                }
            }
            Input::Key(Key::Confirm) => {
                if let Some(button) = current {
                    match (&button.slider, &button.input, &button.action) {
                        (None, Some(field), Some(action)) => {
                            self.actions.push(format!("{action}:{}", field.value));
                        }
                        (None, None, Some(action)) => self.actions.push(action.clone()),
                        _ => {}
                    }
                }
            }
            Input::Key(direction) => {
                let slider = current.filter(|p| p.slider.is_some());
                let way = match direction {
                    Key::Left => -1.0,
                    Key::Right => 1.0,
                    _ => 0.0,
                };
                if let (Some(slider), true) = (slider, way != 0.0) {
                    let value = slider
                        .slider
                        .as_ref()
                        .map_or(0.0, |s| s.value + way * s.max / 10.0);
                    self.slide(slider, value);
                    return;
                }
                if let Some(list) = current.filter(|p| p.scroll.is_some()) {
                    let down = match direction {
                        Key::Up => -SCROLL_STEP,
                        Key::Down => SCROLL_STEP,
                        _ => 0.0,
                    };
                    if self.scroll_by(list, down) {
                        return;
                    }
                }
                // Within a container every item is in reach; from outside
                // only the ones in view.
                let inside = current.and_then(|p| p.scroller.clone());
                let reach: Vec<&Placed> = placed
                    .iter()
                    .filter(|p| p.focusable())
                    .filter(|p| p.visible() || (inside.is_some() && p.scroller == inside))
                    .collect();
                if let Some(next) = navigate(&reach, self.focused.as_deref(), direction) {
                    self.reveal(&placed, &next);
                    self.focused = Some(next);
                }
            }
            Input::PointerMove { x, y } => {
                if let Some(button) = hit(&buttons, x, y) {
                    self.focused = Some(button.key.clone());
                }
            }
            Input::PointerDown { x, y } => {
                self.pressed = hit(&buttons, x, y).map(|b| b.key.clone());
                if let Some(key) = &self.pressed {
                    self.focused = Some(key.clone());
                }
            }
            Input::PointerUp { x, y } => {
                let pressed = self.pressed.take();
                if let Some(button) = hit(&buttons, x, y) {
                    if pressed.as_ref() == Some(&button.key) {
                        if let Some(slider) = &button.slider {
                            // Where along it the pointer let go, in tenths.
                            let along =
                                f64::from(x - button.rect.x) / f64::from(button.rect.w.max(1));
                            self.slide(button, (along * 10.0).round() / 10.0 * slider.max);
                        } else if let Some(action) = &button.action {
                            self.actions.push(action.clone());
                        }
                    }
                }
            }
        }
    }

    /// Scrolls a container; returns whether it moved.
    fn scroll_by(&mut self, node: &Placed, by: f32) -> bool {
        let Some(scroll) = node.scroll else {
            return false;
        };
        let offset = (scroll.offset + by).clamp(0.0, scroll.max);
        self.scrolls.insert(node.key.clone(), offset);
        offset != scroll.offset
    }

    /// Scrolls the container around a node so the node is in view.
    fn reveal(&mut self, placed: &[Placed], key: &str) {
        let Some(node) = placed.iter().find(|p| p.key == key) else {
            return;
        };
        let Some(around) = placed
            .iter()
            .find(|p| p.scroll.is_some() && Some(&p.key) == node.scroller.as_ref())
        else {
            return;
        };
        let above = node.rect.y - around.rect.y;
        let below = (node.rect.y + node.rect.h as i32) - (around.rect.y + around.rect.h as i32);
        if above < 0 {
            self.scroll_by(around, above as f32);
        } else if below > 0 {
            self.scroll_by(around, below as f32);
        }
    }

    /// Moves a slider: the value it shows changes at once, and its action
    /// is sent as `<action>:<value>`.
    fn slide(&mut self, node: &Placed, value: f64) {
        let Some(slider) = &node.slider else {
            return;
        };
        let value = (value.clamp(0.0, slider.max) * 1000.0).round() / 1000.0;
        if value == slider.value {
            return;
        }
        if let Some(name) = &slider.binding {
            self.values.insert(name.clone(), Value::Number(value));
        }
        if let Some(action) = &node.action {
            self.actions.push(format!("{action}:{value}"));
        }
    }

    /// Actions sent since the last call, oldest first.
    pub fn take_actions(&mut self) -> Vec<String> {
        std::mem::take(&mut self.actions)
    }

    /// Moves focus to the button with this `id` (or action). Returns whether it exists.
    pub fn focus(&mut self, id: &str) -> bool {
        let placed = self.layout();
        let found = placed.iter().any(|p| p.focusable() && p.key == id);
        if found {
            self.focused = Some(id.to_owned());
        }
        found
    }

    /// The focused button's id, else its action.
    pub fn focused(&mut self) -> Option<String> {
        self.layout();
        self.focused.clone()
    }

    /// Lays the screen out on a `width`×`height` canvas and draws it.
    pub fn paint(&mut self, width: u32, height: u32) -> Frame {
        self.canvas = (width, height);
        let placed = self.layout();
        let focused = self.focused.clone();
        let pressed = self.pressed.clone();
        let states = |p: &Placed| NodeState {
            focused: Some(&p.key) == focused.as_ref(),
            pressed: Some(&p.key) == pressed.as_ref(),
        };
        let mut colors = Colors {
            theme: &self.doc.theme,
            problems: &mut self.problems,
        };
        paint(
            &placed,
            &states,
            &mut colors,
            &mut self.fonts,
            &self.images,
            &self.widgets,
            self.doc.layer,
        )
    }

    /// Glyph atlases that changed since the last call; upload them before drawing.
    pub fn take_atlas_updates(&mut self) -> Vec<AtlasImage> {
        self.fonts.take_updates()
    }

    /// One line per visible node: type, id, text, action, state, and rectangle.
    pub fn layout_dump(&mut self, width: u32, height: u32) -> String {
        self.canvas = (width, height);
        let placed = self.layout();
        let mut out = String::new();
        for p in &placed {
            let _ = write!(out, "{}{}", "  ".repeat(p.depth), kind_name(p.kind));
            if let Some(id) = &p.id {
                let _ = write!(out, " #{id}");
            }
            if let Some(text) = &p.text {
                let _ = write!(out, " {text:?}");
            }
            if let Some(action) = &p.action {
                let _ = write!(out, " [action={action}]");
            }
            if matches!(p.kind, Kind::Bar | Kind::Slider) {
                let _ = write!(out, " [{:.0}%]", p.ratio * 100.0);
            }
            if let Some((name, _)) = &p.widget {
                let _ = write!(out, " {name}");
            }
            if let Some(scroll) = p.scroll {
                let _ = write!(out, " [{:.0}/{:.0}]", scroll.offset, scroll.max);
            }
            if p.focusable() && Some(&p.key) == self.focused.as_ref() {
                out.push_str(" focused");
            }
            if !p.visible() {
                out.push_str(" hidden");
            }
            if p.disabled {
                out.push_str(" disabled");
            }
            let _ = writeln!(out, " @{},{} {}x{}", p.rect.x, p.rect.y, p.rect.w, p.rect.h);
        }
        out
    }

    /// Bindings never set, unknown classes, fonts, images, and colours.
    pub fn diagnostics(&mut self) -> Vec<String> {
        self.paint(self.canvas.0, self.canvas.1);
        self.problems.iter().cloned().collect()
    }

    /// Resolves and lays out the document, keeping focus on an existing button.
    fn layout(&mut self) -> Vec<Placed> {
        let sizes: ImageSizes = self
            .images
            .iter()
            .map(|(name, info)| (name.clone(), (info.width, info.height)))
            .collect();
        let mut problems = Problems::default();
        let sources = Sources {
            values: &self.values,
            strings: &self.strings,
            fonts: &self.fonts,
            images: &sizes,
            widgets: &self.widgets,
            scrolls: &self.scrolls,
        };
        let placed = build(&self.doc, &sources, self.canvas, &mut problems);
        for node in &placed {
            if let Some(scroll) = node.scroll {
                self.scrolls.insert(node.key.clone(), scroll.offset);
            }
        }
        self.problems = problems
            .missing_bindings
            .into_iter()
            .map(|name| match name.strip_prefix('@') {
                Some(key) => format!("string `{key}` has no translation"),
                None => format!("binding `{name}` is not set"),
            })
            .chain(problems.other)
            .collect();
        let mut buttons = placed.iter().filter(|p| p.focusable());
        let focus_exists = self
            .focused
            .as_ref()
            .is_some_and(|key| placed.iter().any(|p| p.focusable() && &p.key == key));
        if !focus_exists {
            self.focused = buttons.next().map(|b| b.key.clone());
        }
        placed
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Column => "column",
        Kind::Row => "row",
        Kind::Stack => "stack",
        Kind::Label => "label",
        Kind::Button => "button",
        Kind::Bar => "bar",
        Kind::Slider => "slider",
        Kind::Image => "image",
        Kind::Spacer => "spacer",
        Kind::List => "list",
        Kind::Input => "input",
        Kind::Scroll => "scroll",
        Kind::Widget => "widget",
    }
}

/// The topmost button under the point.
fn hit<'a>(buttons: &[&'a Placed], x: i32, y: i32) -> Option<&'a Placed> {
    buttons
        .iter()
        .rev()
        .find(|b| b.rect.contains(x, y) && b.clip.is_none_or(|area| area.contains(x, y)))
        .copied()
}

/// The button nearest the focused one in `direction`; Up and Down wrap around.
fn navigate(buttons: &[&Placed], focused: Option<&str>, direction: Key) -> Option<String> {
    let current = focused.and_then(|key| buttons.iter().find(|b| b.key == key));
    let Some(current) = current else {
        return buttons.first().map(|b| b.key.clone());
    };
    let (cx, cy) = current.rect.center();
    let best = buttons
        .iter()
        .filter(|b| b.key != current.key)
        .filter_map(|b| {
            let (bx, by) = b.rect.center();
            let (dx, dy) = (bx - cx, by - cy);
            let (along, across) = match direction {
                Key::Up => (-dy, dx.abs()),
                Key::Down => (dy, dx.abs()),
                Key::Left => (-dx, dy.abs()),
                Key::Right => (dx, dy.abs()),
                _ => return None,
            };
            (along > 0.5).then_some((along + 2.0 * across, b))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, b)| b.key.clone());
    if best.is_some() {
        return best;
    }
    // Wrap vertically: Down from the bottom goes to the topmost, Up from the top to the bottom-most.
    let wrapped = match direction {
        Key::Down => buttons
            .iter()
            .min_by(|a, b| a.rect.center().1.total_cmp(&b.rect.center().1)),
        Key::Up => buttons
            .iter()
            .max_by(|a, b| a.rect.center().1.total_cmp(&b.rect.center().1)),
        _ => None,
    };
    wrapped
        .filter(|b| b.key != current.key)
        .map(|b| b.key.clone())
}

/// Parses a document, naming the JSON path of any unknown field or bad value.
pub(crate) fn parse_document(json: &str, widgets: &Widgets) -> Result<Document, Error> {
    let mut raw: serde_json::Value =
        serde_json::from_str(json).map_err(|err| Error(format!("document is not JSON: {err}")))?;
    if let Some(root) = raw.get_mut("root") {
        name_widgets(root, widgets);
    }
    let mut problems = Vec::new();
    if let Some(root) = raw.get("root") {
        check_node_fields(root, "root", &mut problems);
    }
    if let Some(serde_json::Value::Object(styles)) = raw.get("styles") {
        for (name, style) in styles {
            check_fields(style, &format!("styles.{name}"), &[], &mut problems);
        }
    }
    if let Some(problem) = problems.first() {
        return Err(Error(problem.clone()));
    }
    serde_json::from_value(raw).map_err(|err| Error(format!("document is invalid: {err}")))
}

/// Turns a node typed as a registered widget into a `widget` node.
fn name_widgets(node: &mut serde_json::Value, widgets: &Widgets) {
    let Some(map) = node.as_object_mut() else {
        return;
    };
    let named = map
        .get("type")
        .and_then(|kind| kind.as_str())
        .filter(|kind| !BUILT_IN_KINDS.contains(kind) && widgets.contains(kind))
        .map(str::to_owned);
    if let Some(name) = named {
        map.insert("type".into(), "widget".into());
        map.insert("widget".into(), name.into());
    }
    if let Some(children) = map.get_mut("children").and_then(|c| c.as_array_mut()) {
        for child in children {
            name_widgets(child, widgets);
        }
    }
    if let Some(template) = map.get_mut("template") {
        name_widgets(template, widgets);
    }
}

fn check_node_fields(node: &serde_json::Value, path: &str, problems: &mut Vec<String>) {
    check_fields(node, path, NODE_FIELDS, problems);
    if let Some(serde_json::Value::Array(children)) = node.get("children") {
        for (i, child) in children.iter().enumerate() {
            check_node_fields(child, &format!("{path}.children[{i}]"), problems);
        }
    }
    if let Some(template) = node.get("template") {
        check_node_fields(template, &format!("{path}.template"), problems);
    }
}

fn check_fields(value: &serde_json::Value, path: &str, extra: &[&str], problems: &mut Vec<String>) {
    let serde_json::Value::Object(map) = value else {
        return;
    };
    for key in map.keys() {
        if extra.contains(&key.as_str()) || STYLE_FIELDS.contains(&key.as_str()) {
            continue;
        }
        let known = extra.iter().chain(STYLE_FIELDS);
        let hint = known
            .min_by_key(|candidate| edit_distance(candidate, key))
            .filter(|candidate| edit_distance(candidate, key) <= 3)
            .map(|candidate| format!(" (did you mean `{candidate}`?)"))
            .unwrap_or_default();
        problems.push(format!("{path}: unknown field `{key}`{hint}"));
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = if ca == *cb {
                previous
            } else {
                1 + previous.min(row[j]).min(row[j + 1])
            };
            previous = current;
        }
    }
    row[b.len()]
}
