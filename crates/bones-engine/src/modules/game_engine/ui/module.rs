//! The `game-ui` native module: owners show screens over `game-ui/*`, the
//! module routes input to the top screen and draws every screen above the
//! gfx scene through the shared `draw-target`.

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use crate::infra::draw_target::DrawTargetService;
use bones_engine_messages::game_ui::{
    Action, Frame, Hide, Image, Language, Set, Show, Strings, Value as WireValue,
};
use bones_engine_messages::input::{
    GamepadAxis, GamepadButtonDown, KeyDown, MouseDown, MouseMove, MouseUp, MouseWheel, Text,
};
use bones_engine_messages::lifecycle::{Event, LifecycleEvent};
use bones_engine_messages::renderer::LogicalCanvas;
use bones_engine_messages::tick::Tick;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::modules::game_engine::ui::images::Images;
use crate::modules::game_engine::ui::mesh::{self, WHITE};
use crate::modules::game_engine::ui::screens::{button_for, key_for, types, Entry, Screens};
use crate::modules::game_engine::ui::{Input, Record, Value, Widget};

/// The native module. Register it after the window, so the renderer's
/// `draw-target` exists when it initialises. Without a window it still
/// runs: screens take input and `game-ui/frame` reports them, but nothing
/// is drawn.
///
/// ```ignore
/// Kernel::new().window("Game", 800, 600).module(GameUi::new())
/// ```
pub struct GameUi {
    screens: Screens,
    bus: Option<Bus>,
    target: Option<DrawTargetService>,
    white_uploaded: bool,
    images: Images,
    /// Where the pointer last was, in UI units; the wheel turns there.
    pointer: (i32, i32),
    /// Whether an input had the focus when the last frame was drawn.
    typing: bool,
}

impl GameUi {
    /// No screens yet, and the built-in widgets.
    pub fn new() -> Self {
        Self {
            screens: Screens::new(),
            bus: None,
            target: None,
            white_uploaded: false,
            images: Images::default(),
            pointer: (0, 0),
            typing: false,
        }
    }

    /// Adds a node type of the game's own that documents may name.
    pub fn widget(mut self, name: &str, widget: impl Widget + 'static) -> Result<Self, String> {
        self.screens.widgets_mut().register(name, widget)?;
        Ok(self)
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish_message("game-ui", message);
        }
    }

    fn input(&mut self, input: Input) {
        for (owner, screen, action) in self.screens.input(input) {
            self.publish(&Action {
                owner: &owner,
                screen: &screen,
                action: &action,
            });
        }
    }

    fn free(&mut self, gone: Vec<Entry>) {
        let Some(target) = &mut self.target else {
            return;
        };
        for entry in gone {
            for atlas in entry.atlases.keys() {
                target.free_ui_texture(mesh::atlas_texture(entry.serial, *atlas));
            }
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        let Some(target) = &mut self.target else {
            return Ok(());
        };
        if !self.white_uploaded {
            target.set_ui_texture(WHITE, 1, 1, &[255; 4])?;
            self.white_uploaded = true;
        }
        for upload in self.images.take_uploads() {
            target.set_ui_texture(upload.texture, upload.width, upload.height, &upload.rgba)?;
        }
        let window = target.size();
        self.screens.set_window(window.0, window.1);
        let view = self.screens.view();
        for entry in self.screens.entries_mut() {
            let mut frame = entry.ui.paint(view.width, view.height);
            entry.animate(&mut frame);
            for atlas in entry.ui.take_atlas_updates() {
                let id = mesh::atlas_texture(entry.serial, atlas.atlas);
                target.set_ui_texture(
                    id,
                    atlas.width,
                    atlas.height,
                    &mesh::premultiplied(&atlas),
                )?;
                entry
                    .atlases
                    .insert(atlas.atlas, (atlas.width, atlas.height));
            }
            for m in mesh::meshes(&frame, entry, &self.images.sizes, view, window) {
                target.draw_ui_mesh(&m)?;
            }
        }
        Ok(())
    }
}

impl Default for GameUi {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for GameUi {
    fn name(&self) -> &str {
        "game-ui"
    }

    /// Shares the `draw-target` when there is one (ADR-031) and subscribes
    /// to the screen topics, input, the logical canvas, and extension
    /// lifecycles.
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.target = ctx
            .get_service::<DrawTargetService>()
            .map(|target| target.share());
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [
            Show::TOPIC,
            Hide::TOPIC,
            Image::TOPIC,
            Set::TOPIC,
            KeyDown::TOPIC,
            MouseMove::TOPIC,
            MouseDown::TOPIC,
            MouseUp::TOPIC,
            GamepadButtonDown::TOPIC,
            GamepadAxis::TOPIC,
            MouseWheel::TOPIC,
            Text::TOPIC,
            Strings::TOPIC,
            Language::TOPIC,
            Tick::TOPIC,
            LogicalCanvas::TOPIC,
            LifecycleEvent::TOPIC,
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }

    /// Publishes `game-ui/frame` when what is on screen changed. In the
    /// tick rather than `render`, so a headless run reports it too.
    fn after_tick(&mut self) {
        if let Some(text) = self.screens.take_frame() {
            self.publish(&Frame { text: &text });
        }
    }

    /// Draws every screen, bottom first, after the renderer composited the
    /// gfx scene.
    fn render(&mut self) {
        if let Err(err) = self.draw() {
            eprintln!("game-ui: {err}");
        }
        self.typing = self.screens.typing();
    }

    fn wants_text_input(&self) -> Option<bool> {
        Some(self.typing)
    }
}

impl Handler for GameUi {
    fn handle(&mut self, envelope: &Envelope) {
        let owner = envelope.sender.as_str();
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Show::TOPIC => {
                if let Ok(show) = Show::decode(payload) {
                    match self.screens.show(owner, show.screen, show.document) {
                        Ok(()) => {
                            for (name, info) in self.images.of(owner) {
                                self.screens.register_image(owner, name, info);
                            }
                        }
                        Err(err) => eprintln!("game-ui: {err}"),
                    }
                }
            }
            Image::TOPIC => {
                if let Ok(image) = Image::decode(payload) {
                    match self.images.add(owner, image.name, image.png_bytes) {
                        Ok(info) => self.screens.register_image(owner, image.name, info),
                        Err(err) => eprintln!("game-ui: {owner} image `{}`: {err}", image.name),
                    }
                }
            }
            Hide::TOPIC => {
                if let Ok(hide) = Hide::decode(payload) {
                    let gone = self.screens.hide(owner, hide.screen);
                    self.free(gone.into_iter().collect());
                }
            }
            Set::TOPIC => {
                if let Ok(set) = Set::decode(payload) {
                    match value_from_wire(set.value) {
                        Ok(value) => self.screens.set(owner, set.screen, set.name, value),
                        Err(err) => eprintln!("game-ui: {owner}/{}: {err}", set.screen),
                    }
                }
            }
            LifecycleEvent::TOPIC => {
                if let Ok(event) = LifecycleEvent::decode(payload) {
                    if matches!(event.event, Event::Stopped | Event::Faulted) {
                        let gone = self.screens.drop_owner(event.extension);
                        self.free(gone);
                        let textures = self.images.drop_owner(event.extension);
                        if let Some(target) = &mut self.target {
                            for texture in textures {
                                target.free_ui_texture(texture);
                            }
                        }
                    }
                }
            }
            LogicalCanvas::TOPIC => {
                if let Ok(canvas) = LogicalCanvas::decode(payload) {
                    self.screens.set_canvas(canvas.width, canvas.height);
                }
            }
            KeyDown::TOPIC => {
                if let Ok(down) = KeyDown::decode(payload) {
                    // A letter typed into an input arrives as text.
                    if let Some(key) = key_for(down.key) {
                        if !(types(down.key) && self.screens.typing()) {
                            self.input(Input::Key(key));
                        }
                    }
                }
            }
            GamepadButtonDown::TOPIC => {
                if let Some(key) = GamepadButtonDown::decode(payload)
                    .ok()
                    .and_then(|b| button_for(b.button))
                {
                    self.input(Input::Key(key));
                }
            }
            GamepadAxis::TOPIC => {
                if let Ok(axis) = GamepadAxis::decode(payload) {
                    if let Some(key) = self.screens.stick(axis.axis, axis.value) {
                        self.input(Input::Key(key));
                    }
                }
            }
            MouseMove::TOPIC => {
                if let Ok(m) = MouseMove::decode(payload) {
                    let (x, y) = self.screens.pointer(m.x, m.y);
                    self.pointer = (x, y);
                    self.input(Input::PointerMove { x, y });
                }
            }
            MouseDown::TOPIC => {
                if let Ok(m) = MouseDown::decode(payload) {
                    if m.button == 1 {
                        let (x, y) = self.screens.pointer(m.x, m.y);
                        self.input(Input::PointerDown { x, y });
                    }
                }
            }
            MouseUp::TOPIC => {
                if let Ok(m) = MouseUp::decode(payload) {
                    if m.button == 1 {
                        let (x, y) = self.screens.pointer(m.x, m.y);
                        self.input(Input::PointerUp { x, y });
                    }
                }
            }
            MouseWheel::TOPIC => {
                if let Ok(wheel) = MouseWheel::decode(payload) {
                    let (x, y) = self.pointer;
                    let steps = wheel.y.round() as i32;
                    self.input(Input::Wheel { x, y, steps });
                }
            }
            Text::TOPIC => {
                if let Ok(typed) = Text::decode(payload) {
                    for c in typed.text.chars() {
                        self.input(Input::Char(c));
                    }
                }
            }
            Strings::TOPIC => {
                if let Ok(strings) = Strings::decode(payload) {
                    if let Err(err) =
                        self.screens
                            .set_strings(owner, strings.language, strings.table)
                    {
                        eprintln!("game-ui: {err}");
                    }
                }
            }
            Language::TOPIC => {
                if let Ok(language) = Language::decode(payload) {
                    self.screens.set_language(language.code);
                }
            }
            Tick::TOPIC => {
                if let Ok(tick) = Tick::decode(payload) {
                    let gone = self.screens.advance(tick.dt);
                    self.free(gone);
                }
            }
            _ => {}
        }
    }
}

/// A wire value as a UI value; a list arrives as a JSON array of records.
pub(crate) fn value_from_wire(value: WireValue) -> Result<Value, String> {
    Ok(match value {
        WireValue::Bool(b) => Value::Bool(b),
        WireValue::Number(n) => Value::Number(f64::from(n)),
        WireValue::Text(t) => Value::Text(t.to_owned()),
        WireValue::List(json) => {
            let rows: Vec<serde_json::Map<String, serde_json::Value>> = serde_json::from_str(json)
                .map_err(|e| format!("list is not an array of objects: {e}"))?;
            Value::List(
                rows.into_iter()
                    .map(record_from_json)
                    .collect::<Result<_, _>>()?,
            )
        }
        _ => return Err("a value of an unknown type".into()),
    })
}

fn record_from_json(row: serde_json::Map<String, serde_json::Value>) -> Result<Record, String> {
    row.into_iter()
        .map(|(field, value)| Ok((field.clone(), field_from_json(&field, value)?)))
        .collect()
}

fn field_from_json(field: &str, value: serde_json::Value) -> Result<Value, String> {
    Ok(match value {
        serde_json::Value::Bool(b) => Value::Bool(b),
        serde_json::Value::Number(n) => Value::Number(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => Value::Text(s),
        other => {
            return Err(format!(
                "field {field} is {other}, not a bool, number, or string"
            ))
        }
    })
}

#[cfg(test)]
mod tests;
