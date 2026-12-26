//! The screen stack: every shown screen, its owner, its values, and the
//! view that maps the logical canvas onto the window.

use std::collections::BTreeMap;

use crate::modules::game_engine::ui::plain_ui::parse_document;
use crate::modules::game_engine::ui::{Document, Frame, Input, Key, Ui, Value, Widgets};

/// A logical canvas the renderer has not reported yet is assumed to be this.
const DEFAULT_CANVAS: (u32, u32) = (800, 600);

/// The language strings fall back to, and the one shown at first.
const DEFAULT_LANGUAGE: &str = "en";

/// A stick past this deflection counts as a direction press.
const STICK_THRESHOLD: f32 = 0.5;

/// One shown screen.
pub(crate) struct Entry {
    pub owner: String,
    pub name: String,
    /// Unique for the module's lifetime; keys the screen's textures.
    pub serial: u64,
    json: String,
    /// The document as shown, before its theme was applied.
    doc: Document,
    pub ui: Ui,
    /// Glyph atlases uploaded so far: index to size in pixels.
    pub atlases: BTreeMap<u32, (u32, u32)>,
    /// How far into place the screen is, `0` to `1`.
    shown: f32,
    /// Hidden, and playing its way out.
    leaving: bool,
}

impl Entry {
    /// Applies the screen's arrival or departure to what it drew.
    pub fn animate(&self, frame: &mut Frame) {
        let doc = self.ui.document();
        let way = if self.leaving { doc.exit } else { doc.enter };
        if let (Some(way), true) = (way, self.shown < 1.0) {
            way.apply(frame, self.shown);
        }
    }
}

/// An action for an owner: owner, screen, action.
pub(crate) type Action = (String, String, String);

/// How the UI's logical units map onto the window.
///
/// The UI keeps the canvas's scale but fills the window: it is scaled
/// uniformly by how much the canvas would grow to fit the window, and laid
/// out on the window size divided by that scale. Text and panels keep
/// their proportions on any window, and anchored elements stay at the
/// window's edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct View {
    pub scale: f32,
    pub width: u32,
    pub height: u32,
}

impl View {
    pub fn new(canvas: (u32, u32), window: (u32, u32)) -> Self {
        let (cw, ch) = (canvas.0.max(1) as f32, canvas.1.max(1) as f32);
        let (ww, wh) = (window.0.max(1) as f32, window.1.max(1) as f32);
        let scale = (ww / cw).min(wh / ch);
        Self {
            scale,
            width: (ww / scale).round() as u32,
            height: (wh / scale).round() as u32,
        }
    }

    /// A window point in the UI's logical units.
    pub fn to_ui(self, x: f32, y: f32) -> (i32, i32) {
        (
            (x / self.scale).floor() as i32,
            (y / self.scale).floor() as i32,
        )
    }
}

/// Every shown screen, bottom to top by layer, then by when it was shown.
pub(crate) struct Screens {
    entries: Vec<Entry>,
    values: BTreeMap<(String, String), BTreeMap<String, Value>>,
    /// Theme-only documents, by owner and name, for others to extend.
    themes: BTreeMap<(String, String), Document>,
    next_serial: u64,
    canvas: (u32, u32),
    /// The draw-target's size; `None` headless, where the window is the canvas.
    window: Option<(u32, u32)>,
    stick: (i8, i8),
    last_frame: String,
    widgets: Widgets,
    /// String tables by owner and language.
    strings: BTreeMap<(String, String), BTreeMap<String, String>>,
    language: String,
}

impl Screens {
    pub fn new() -> Self {
        Self {
            widgets: Widgets::default(),
            strings: BTreeMap::new(),
            language: DEFAULT_LANGUAGE.to_owned(),
            entries: Vec::new(),
            values: BTreeMap::new(),
            themes: BTreeMap::new(),
            next_serial: 1,
            canvas: DEFAULT_CANVAS,
            window: None,
            stick: (0, 0),
            last_frame: String::new(),
        }
    }

    /// The widgets documents may name.
    pub fn widgets_mut(&mut self) -> &mut Widgets {
        &mut self.widgets
    }

    /// Takes an owner's strings in one language, as a JSON object.
    pub fn set_strings(&mut self, owner: &str, language: &str, json: &str) -> Result<(), String> {
        let table = serde_json::from_str(json)
            .map_err(|e| format!("{owner}: strings are not an object of strings: {e}"))?;
        self.strings
            .insert((owner.to_owned(), language.to_owned()), table);
        self.translate();
        Ok(())
    }

    pub fn set_language(&mut self, code: &str) {
        self.language = code.to_owned();
        self.translate();
    }

    fn translate(&mut self) {
        for entry in &mut self.entries {
            entry
                .ui
                .set_strings(table(&self.strings, &entry.owner, &self.language));
        }
    }

    pub fn set_canvas(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.canvas = (width, height);
        }
    }

    pub fn set_window(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.window = Some((width, height));
        }
    }

    pub fn view(&self) -> View {
        View::new(self.canvas, self.window.unwrap_or(self.canvas))
    }

    /// Shows a screen, or replaces its document when it changed. A
    /// theme-only document is kept for the owner's other screens to
    /// extend, and is not drawn.
    pub fn show(&mut self, owner: &str, name: &str, json: &str) -> Result<(), String> {
        let doc =
            parse_document(json, &self.widgets).map_err(|e| format!("{owner}/{name}: {e}"))?;
        if doc.is_theme_only() {
            self.themes.insert((owner.to_owned(), name.to_owned()), doc);
            let themes = &self.themes;
            for entry in &mut self.entries {
                if entry.owner == owner && entry.doc.extends.as_deref() == Some(name) {
                    entry.ui.set_document(resolve(themes, owner, &entry.doc));
                }
            }
            return Ok(());
        }
        let effective = resolve(&self.themes, owner, &doc);
        if let Some(entry) = self.find_mut(owner, name) {
            entry.leaving = false;
            if entry.json != json {
                entry.json = json.to_owned();
                entry.doc = doc;
                entry.ui.set_document(effective);
            }
            self.sort();
            return Ok(());
        }
        let shown = if effective.enter.is_some() { 0.0 } else { 1.0 };
        let mut ui = Ui::new(effective);
        ui.set_widgets(self.widgets.clone());
        ui.set_strings(table(&self.strings, owner, &self.language));
        let key = (owner.to_owned(), name.to_owned());
        for (binding, value) in self.values.get(&key).into_iter().flatten() {
            ui.set(binding.clone(), value.clone());
        }
        let serial = self.next_serial;
        self.next_serial += 1;
        self.entries.push(Entry {
            owner: owner.to_owned(),
            name: name.to_owned(),
            serial,
            json: json.to_owned(),
            doc,
            ui,
            atlases: BTreeMap::new(),
            shown,
            leaving: false,
        });
        self.sort();
        Ok(())
    }

    /// Removes a screen; returns it so its textures can be freed. A screen
    /// with a way out stays until [`Self::advance`] has played it.
    pub fn hide(&mut self, owner: &str, name: &str) -> Option<Entry> {
        let at = self
            .entries
            .iter()
            .position(|e| e.owner == owner && e.name == name)?;
        if self.entries[at].ui.document().exit.is_some() {
            self.entries[at].leaving = true;
            return None;
        }
        Some(self.entries.remove(at))
    }

    /// Moves arrivals and departures on by `dt` seconds; returns the
    /// screens that finished leaving.
    pub fn advance(&mut self, dt: f32) -> Vec<Entry> {
        for entry in &mut self.entries {
            let doc = entry.ui.document();
            let (way, direction) = if entry.leaving {
                (doc.exit, -1.0)
            } else {
                (doc.enter, 1.0)
            };
            let duration = way.map_or(0.0, |way| way.duration);
            entry.shown = if duration > 0.0 {
                (entry.shown + direction * dt / duration).clamp(0.0, 1.0)
            } else if entry.leaving {
                0.0
            } else {
                1.0
            };
        }
        let (gone, kept) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| e.leaving && e.shown <= 0.0);
        self.entries = kept;
        gone
    }

    /// Gives every shown screen of `owner` an image.
    pub fn register_image(
        &mut self,
        owner: &str,
        name: &str,
        info: crate::modules::game_engine::ui::ImageInfo,
    ) {
        for entry in self.entries.iter_mut().filter(|e| e.owner == owner) {
            entry.ui.register_image(name, info);
        }
    }

    /// Sets a value, kept for the screen even while it is not shown.
    pub fn set(&mut self, owner: &str, name: &str, binding: &str, value: Value) {
        if let Some(entry) = self.find_mut(owner, name) {
            entry.ui.set(binding.to_owned(), value.clone());
        }
        self.values
            .entry((owner.to_owned(), name.to_owned()))
            .or_default()
            .insert(binding.to_owned(), value);
    }

    /// Forgets everything an owner showed or set; returns its screens.
    pub fn drop_owner(&mut self, owner: &str) -> Vec<Entry> {
        self.values.retain(|(o, _), _| o != owner);
        self.themes.retain(|(o, _), _| o != owner);
        self.strings.retain(|(o, _), _| o != owner);
        let (gone, kept) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| e.owner == owner);
        self.entries = kept;
        gone
    }

    /// Feeds input to the top screen that has a focusable button, and
    /// returns the actions it produced.
    pub fn input(&mut self, input: Input) -> Vec<Action> {
        let Some(entry) = self.listening() else {
            return Vec::new();
        };
        entry.ui.input(input);
        entry
            .ui
            .take_actions()
            .into_iter()
            .map(|action| (entry.owner.clone(), entry.name.clone(), action))
            .collect()
    }

    /// Whether the screen taking input has a focused input to type into.
    pub fn typing(&mut self) -> bool {
        self.listening().is_some_and(|entry| entry.ui.typing())
    }

    /// The screen input goes to.
    fn listening(&mut self) -> Option<&mut Entry> {
        self.entries.iter_mut().rev().find_map(|entry| {
            let takes = !entry.leaving
                && (entry.ui.focused().is_some() || entry.ui.document().back.is_some());
            takes.then_some(entry)
        })
    }

    /// A window-space pointer position in UI units.
    pub fn pointer(&self, x: f32, y: f32) -> (i32, i32) {
        self.view().to_ui(x, y)
    }

    /// The direction a gamepad stick move means, once per crossing.
    pub fn stick(&mut self, axis: &str, value: f32) -> Option<Key> {
        let dir = if value > STICK_THRESHOLD {
            1
        } else if value < -STICK_THRESHOLD {
            -1
        } else {
            0
        };
        let (slot, positive, negative) = match axis {
            "LeftX" => (&mut self.stick.0, Key::Right, Key::Left),
            "LeftY" => (&mut self.stick.1, Key::Down, Key::Up),
            _ => return None,
        };
        let previous = std::mem::replace(slot, dir);
        match (previous, dir) {
            (p, 1) if p != 1 => Some(positive),
            (p, -1) if p != -1 => Some(negative),
            _ => None,
        }
    }

    pub fn entries_mut(&mut self) -> &mut [Entry] {
        &mut self.entries
    }

    /// Every screen's layout dump, bottom first, when it changed since the last call.
    pub fn take_frame(&mut self) -> Option<String> {
        let view = self.view();
        let mut text = String::new();
        for entry in self.entries.iter_mut().filter(|e| !e.leaving) {
            text.push_str(&format!("screen {}/{}\n", entry.owner, entry.name));
            text.push_str(&entry.ui.layout_dump(view.width, view.height));
        }
        if text == self.last_frame {
            return None;
        }
        self.last_frame = text.clone();
        Some(text)
    }

    fn find_mut(&mut self, owner: &str, name: &str) -> Option<&mut Entry> {
        self.entries
            .iter_mut()
            .find(|e| e.owner == owner && e.name == name)
    }

    fn sort(&mut self) {
        self.entries
            .sort_by_key(|e| (e.ui.document().layer, e.serial));
    }
}

/// An owner's strings in `language`, over its strings in the default one.
fn table(
    strings: &BTreeMap<(String, String), BTreeMap<String, String>>,
    owner: &str,
    language: &str,
) -> BTreeMap<String, String> {
    [DEFAULT_LANGUAGE, language]
        .iter()
        .filter_map(|&code| strings.get(&(owner.to_owned(), code.to_owned())))
        .flat_map(|table| table.clone())
        .collect()
}

/// `doc` with the theme it extends applied, when the owner showed that theme.
fn resolve(themes: &BTreeMap<(String, String), Document>, owner: &str, doc: &Document) -> Document {
    let mut effective = doc.clone();
    if let Some(theme) = doc
        .extends
        .as_ref()
        .and_then(|name| themes.get(&(owner.to_owned(), name.clone())))
    {
        effective.inherit(theme);
    }
    effective
}

/// The UI key a bus key name means: arrows and WASD move, Enter and Space
/// confirm, Escape is Back, and Backspace erases.
pub(crate) fn key_for(key: &str) -> Option<Key> {
    Some(match key {
        "Up" | "W" => Key::Up,
        "Down" | "S" => Key::Down,
        "Left" | "A" => Key::Left,
        "Right" | "D" => Key::Right,
        "Return" | "Enter" | "Space" | "Keypad Enter" => Key::Confirm,
        "Escape" => Key::Back,
        "Backspace" => Key::Erase,
        _ => return None,
    })
}

/// The UI key a gamepad button means: D-pad moves, South (A) confirms,
/// East (B) is Back.
pub(crate) fn button_for(button: &str) -> Option<Key> {
    Some(match button {
        "DPadUp" => Key::Up,
        "DPadDown" => Key::Down,
        "DPadLeft" => Key::Left,
        "DPadRight" => Key::Right,
        "South" => Key::Confirm,
        "East" => Key::Back,
        _ => return None,
    })
}

/// Whether a key name is one that types a character, which an input takes
/// as text rather than as a command.
pub(crate) fn types(key: &str) -> bool {
    key == "Space" || key.chars().count() == 1
}

#[cfg(test)]
mod tests;
