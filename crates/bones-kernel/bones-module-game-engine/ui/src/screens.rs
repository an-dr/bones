//! The screen stack: every shown screen, its owner, its values, and the
//! view that maps the logical canvas onto the window.

use std::collections::BTreeMap;

use crate::{parse_document, Document, Input, Key, Ui, Value};

/// A logical canvas the renderer has not reported yet is assumed to be this.
const DEFAULT_CANVAS: (u32, u32) = (800, 600);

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
}

impl Screens {
    pub fn new() -> Self {
        Self {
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
        let doc = parse_document(json).map_err(|e| format!("{owner}/{name}: {e}"))?;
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
            if entry.json != json {
                entry.json = json.to_owned();
                entry.doc = doc;
                entry.ui.set_document(effective);
            }
            self.sort();
            return Ok(());
        }
        let mut ui = Ui::new(effective);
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
        });
        self.sort();
        Ok(())
    }

    /// Removes a screen; returns it so its textures can be freed.
    pub fn hide(&mut self, owner: &str, name: &str) -> Option<Entry> {
        let at = self
            .entries
            .iter()
            .position(|e| e.owner == owner && e.name == name)?;
        Some(self.entries.remove(at))
    }

    /// Gives every shown screen of `owner` an image.
    pub fn register_image(&mut self, owner: &str, name: &str, info: crate::ImageInfo) {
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
        let (gone, kept) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| e.owner == owner);
        self.entries = kept;
        gone
    }

    /// Feeds input to the top screen that has a focusable button, and
    /// returns the actions it produced.
    pub fn input(&mut self, input: Input) -> Vec<Action> {
        let Some(at) = self
            .entries
            .iter_mut()
            .rposition(|e| e.ui.focused().is_some() || e.ui.document().back.is_some())
        else {
            return Vec::new();
        };
        let entry = &mut self.entries[at];
        entry.ui.input(input);
        entry
            .ui
            .take_actions()
            .into_iter()
            .map(|action| (entry.owner.clone(), entry.name.clone(), action))
            .collect()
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
        for entry in &mut self.entries {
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
/// confirm, Escape is Back.
pub(crate) fn key_for(key: &str) -> Option<Key> {
    Some(match key {
        "Up" | "W" => Key::Up,
        "Down" | "S" => Key::Down,
        "Left" | "A" => Key::Left,
        "Right" | "D" => Key::Right,
        "Return" | "Enter" | "Space" | "Keypad Enter" => Key::Confirm,
        "Escape" => Key::Back,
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

#[cfg(test)]
mod tests;
