use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use crate::infra::draw_target::DrawTargetService;
use crate::infra::runner::read_tick_dt;
use crate::modules::game_engine::components::{ColliderSnapshot, ComponentService, QueryService};
use bones_engine_messages::game::Event as GameEvent;
use bones_engine_messages::game_ui::{Hide, Set, Show, Value as UiValue};
use bones_engine_messages::gameplay::Damage;
use bones_engine_messages::gfx::{ClearDrawBatch, DrawRect, SetCamera, SetView};
use bones_engine_messages::input::{KeyDown, MouseMove};
use bones_engine_messages::inspector::Overlay;
use bones_engine_messages::renderer::LogicalCanvas;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};
use serde_json::{json, Value};

use crate::modules::game_engine::inspector::overlay::{lines, DOCUMENT, LAYER, SCREEN};
use crate::modules::game_engine::inspector::trace::Trace;
use crate::modules::game_engine::inspector::view::View;

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "inspector";

/// How near its center the cursor finds an entity without a collider.
const REACH: f32 = 16.0;

/// The native module. Register it after game-core and the window.
///
/// It answers direct sends in JSON:
///
/// - `{}` lists every entity with its position and component names;
/// - `{"entity": id}` describes one: position, collider, components, what
///   gameplay drives it with, and its recent events;
/// - `{"at": [x, y]}` describes the entity at a world point;
/// - `{"events": id}` lists recent game events, of every entity when `0`.
pub struct Inspector {
    key: String,
    shown: bool,
    /// Whether the overlay is on screen and must be taken down.
    drawn: bool,
    cursor: (f32, f32),
    view: View,
    panel: String,
    trace: Trace,
    bus: Option<Bus>,
    registry: Option<Registry>,
    components: Option<ComponentService>,
    queries: Option<QueryService>,
    target: Option<DrawTargetService>,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            key: "F4".into(),
            shown: false,
            drawn: false,
            cursor: (0.0, 0.0),
            view: View::default(),
            panel: String::new(),
            trace: Trace::default(),
            bus: None,
            registry: None,
            components: None,
            queries: None,
            target: None,
        }
    }
}

impl Inspector {
    /// An inspector with its overlay hidden.
    pub fn new() -> Self {
        Self::default()
    }

    /// The key that shows and hides the overlay; `F4` unless set, and none
    /// when empty.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: NAME.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }

    fn position(&self, entity: u32) -> Option<(f32, f32)> {
        let world = self.queries.as_ref()?.read().ok()?;
        let centers = world.centers();
        let at = centers.binary_search_by_key(&entity, |(id, _)| *id).ok()?;
        Some(centers[at].1)
    }

    fn collider(&self, entity: u32) -> Option<ColliderSnapshot> {
        let world = self.queries.as_ref()?.read().ok()?;
        world
            .colliders()
            .iter()
            .find(|body| body.entity == Some(entity))
            .copied()
    }

    /// The entity whose collider, the smallest when several, covers a world
    /// point; else the one centered nearest it.
    fn entity_at(&self, (x, y): (f32, f32)) -> Option<u32> {
        let world = self.queries.as_ref()?.read().ok()?;
        let covering = world
            .colliders()
            .iter()
            .filter(|body| {
                (x - body.position.0).abs() <= body.half.0
                    && (y - body.position.1).abs() <= body.half.1
            })
            .filter_map(|body| Some((body.half.0 * body.half.1, body.entity?)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, entity)| entity);
        covering.or_else(|| {
            world
                .centers()
                .iter()
                .map(|&(id, at)| ((at.0 - x).hypot(at.1 - y), id))
                .filter(|(distance, _)| *distance <= REACH)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, id)| id)
        })
    }

    fn components(&self, entity: u32) -> serde_json::Map<String, Value> {
        let Some(store) = self.components.as_ref().and_then(|store| store.read().ok()) else {
            return serde_json::Map::new();
        };
        store
            .components(entity)
            .map(|(name, value)| (name.to_owned(), value.clone()))
            .collect()
    }

    fn describe(&self, entity: u32) -> Value {
        let Some(position) = self.position(entity) else {
            return Value::Null;
        };
        let gameplay = self
            .registry
            .as_ref()
            .and_then(|registry| {
                let ask = json!({ "inspect": entity }).to_string();
                registry.call(NAME, "gameplay", ask.as_bytes()).ok()
            })
            .and_then(|reply| serde_json::from_slice::<Value>(&reply).ok());
        json!({
            "entity": entity,
            "position": [position.0, position.1],
            "collider": self.collider(entity),
            "components": self.components(entity),
            "gameplay": gameplay,
            "events": self.trace.of(entity),
        })
    }

    fn list(&self) -> Value {
        let centers = self
            .queries
            .as_ref()
            .and_then(|queries| Some(queries.read().ok()?.centers().to_vec()))
            .unwrap_or_default();
        let entities: Vec<Value> = centers
            .into_iter()
            .map(|(id, at)| {
                let names: Vec<String> = self.components(id).keys().cloned().collect();
                json!({"entity": id, "position": [at.0, at.1], "components": names})
            })
            .collect();
        json!({ "entities": entities })
    }

    fn answer(&self, query: &Value) -> Value {
        let id = |value: &Value| value.as_u64().and_then(|id| u32::try_from(id).ok());
        if let Some(entity) = query.get("entity").and_then(id) {
            return self.describe(entity);
        }
        if let Some(entity) = query.get("events").and_then(id) {
            return self.trace.of(entity);
        }
        if let Some(at) = query.get("at") {
            let point = (at[0].as_f64(), at[1].as_f64());
            let (Some(x), Some(y)) = point else {
                return json!({"error": "`at` is [x, y]"});
            };
            return self
                .entity_at((x as f32, y as f32))
                .map_or(Value::Null, |entity| self.describe(entity));
        }
        match query.as_object() {
            Some(object) if object.is_empty() => self.list(),
            _ => json!({"error": "expected {}, {entity}, {at}, or {events}"}),
        }
    }

    /// Redraws the overlay, or takes it down.
    fn draw(&mut self) {
        if !self.shown {
            if std::mem::take(&mut self.drawn) {
                self.publish(&ClearDrawBatch);
                self.publish(&Hide { screen: SCREEN });
                self.panel.clear();
            }
            return;
        }
        if let Some(target) = &self.target {
            self.view.window = target.size();
        }
        let entity = self.entity_at(self.view.world(self.cursor));
        match entity.and_then(|entity| self.collider(entity)) {
            Some(body) => self.publish(&DrawRect {
                x: (body.position.0 - body.half.0) as i32,
                y: (body.position.1 - body.half.1) as i32,
                w: (body.half.0 * 2.0) as u32,
                h: (body.half.1 * 2.0) as u32,
                filled: false,
                color: (120, 230, 255, 255),
                layer: LAYER,
                screen_space: false,
            }),
            None => self.publish(&ClearDrawBatch),
        }
        let seen = entity.map_or(Value::Null, |entity| self.describe(entity));
        let panel = lines(&seen);
        if panel != self.panel {
            self.publish(&Set {
                screen: SCREEN,
                name: "lines",
                value: UiValue::List(&panel),
            });
            self.panel = panel;
        }
        if !std::mem::replace(&mut self.drawn, true) {
            self.publish(&Show {
                screen: SCREEN,
                document: DOCUMENT,
            });
        }
    }
}

impl Module for Inspector {
    fn name(&self) -> &str {
        NAME
    }

    fn respond(&mut self, _sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        let answer = match serde_json::from_slice(payload) {
            Ok(query) => self.answer(&query),
            Err(error) => json!({"error": format!("not JSON: {error}")}),
        };
        serde_json::to_vec(&answer).ok()
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        self.registry = ctx.get_service::<Registry>().cloned();
        self.components = ctx.get_service::<ComponentService>().cloned();
        self.queries = ctx.get_service::<QueryService>().cloned();
        self.target = ctx
            .get_service::<DrawTargetService>()
            .map(|target| target.share());
        for topic in [
            Overlay::TOPIC,
            KeyDown::TOPIC,
            MouseMove::TOPIC,
            SetCamera::TOPIC,
            SetView::TOPIC,
            LogicalCanvas::TOPIC,
            GameEvent::TOPIC,
            Damage::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Inspector {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            self.trace.now += dt;
            self.draw();
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Overlay::TOPIC => {
                if let Ok(overlay) = Overlay::decode(payload) {
                    self.shown = overlay.on;
                }
            }
            KeyDown::TOPIC => {
                if KeyDown::decode(payload).is_ok_and(|down| down.key == self.key) {
                    self.shown = !self.shown;
                }
            }
            MouseMove::TOPIC => {
                if let Ok(mouse) = MouseMove::decode(payload) {
                    self.cursor = (mouse.x, mouse.y);
                }
            }
            SetCamera::TOPIC if envelope.sender == "game-core" => {
                if let Ok(camera) = SetCamera::decode(payload) {
                    self.view.camera = (camera.x, camera.y, camera.zoom);
                }
            }
            SetView::TOPIC if envelope.sender == "game-core" => {
                if let Ok(view) = SetView::decode(payload) {
                    if view.view == 0 {
                        self.view.origin = (view.x as f32, view.y as f32);
                    }
                }
            }
            LogicalCanvas::TOPIC => {
                if let Ok(canvas) = LogicalCanvas::decode(payload) {
                    self.view.canvas = (canvas.width, canvas.height);
                    if self.target.is_none() {
                        self.view.window = self.view.canvas;
                    }
                }
            }
            GameEvent::TOPIC => {
                if let Ok(event) = GameEvent::decode(payload) {
                    let data = serde_json::from_str(event.data).unwrap_or(Value::Null);
                    self.trace.record(event.entity, event.name, data);
                }
            }
            Damage::TOPIC => {
                if let Ok(damage) = Damage::decode(payload) {
                    let data = json!({"from": envelope.sender});
                    self.trace.record(damage.target, "gameplay.damage", data);
                }
            }
            _ => {}
        }
    }
}
