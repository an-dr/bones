//! The desktop's windows, monitors, global hotkeys, overlays, and popup
//! menus on the bus (ADR-053): mechanisms only, so policy such as how to tile
//! lives in the guests that use them.
//!
//! Hotkeys and overlays belong to the guest that asked for them and are
//! released when it stops, faults, or reloads without asking for them again.
mod keys;
pub mod model;
mod trace;
mod wire;

#[cfg(target_os = "linux")]
mod cosmic;
#[cfg(target_os = "linux")]
mod kde;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry, Respond};
use crate::infra::logging::Logger;
use bones_engine_messages::lifecycle::{Event as Lifecycle, LifecycleEvent};
use bones_engine_messages::window_manager as wm;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

pub use keys::{Hotkey, Key, Modifiers};
pub use model::MenuItem;
use model::{Capabilities, Id, Monitor, Overlay, Point, Rect, Snapshot, WindowInfo};
pub use trace::Trace;

/// The module's endpoint, which answers a direct send with a snapshot.
const ENDPOINT: &str = wm::ENDPOINT;

/// What the operating system reported since the last poll.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RawEvent {
    /// A window appeared.
    Opened(WindowInfo),
    /// A window went away.
    Closed(Id),
    /// A window took the focus.
    Focused(Id),
    /// A window's frame changed.
    Moved(Id, Rect),
    /// The frame a window settled at after the move to `requested`.
    Settled(Id, Rect, Rect),
    /// The user started dragging or resizing the window.
    DragStarted(Id, Point),
    /// The window's frame and the cursor during a drag or resize.
    Dragging(Id, Rect, Point),
    /// The user ended a drag or resize of the window.
    Dragged(Id, Rect, Point),
    /// A window was maximized, or left that state.
    Maximized(Id, bool),
    /// A window was minimized.
    Minimized(Id),
    /// Monitors were added, removed, or rearranged; these are all of them.
    MonitorsChanged(Vec<Monitor>),
    /// The registered hotkey with this key was pressed.
    Hotkey(u32),
    /// The overlay with this key, a badge, was clicked.
    OverlayClicked(u32),
    /// The popup menu with this key closed: the chosen item, or none.
    Menu(u32, Option<u32>),
}

/// One platform's mechanisms. Methods report failures as text the module logs.
pub trait Backend: Send {
    /// The desktop as it is now.
    fn snapshot(&mut self) -> Snapshot;
    /// What happened since the last call.
    fn poll(&mut self) -> Vec<RawEvent>;
    /// Moves a window; `raise` also brings it in front of other windows,
    /// without focusing it.
    fn move_window(&mut self, id: Id, rect: Rect, raise: bool) -> Result<(), String>;
    /// Gives a window the focus.
    fn focus(&mut self, id: Id) -> Result<(), String>;
    /// Minimizes a window without moving focus.
    fn minimize(&mut self, _id: Id) -> Result<(), String> {
        Err("minimizing is not supported on this platform".into())
    }
    /// Restores a minimized window without focusing it.
    fn restore(&mut self, _id: Id) -> Result<(), String> {
        Err("restoring is not supported on this platform".into())
    }
    /// Claims `hotkey` for the whole desktop; each press comes back as
    /// [`RawEvent::Hotkey`] with `key`. Fails when another program holds it.
    fn register_hotkey(&mut self, key: u32, hotkey: Hotkey) -> Result<(), String>;
    /// Gives up the hotkey registered with `key`.
    fn unregister_hotkey(&mut self, key: u32);
    /// Draws an overlay, or replaces the one with the same `key`.
    fn set_overlay(&mut self, key: u32, overlay: &Overlay);
    /// Removes the overlay with `key`.
    fn clear_overlay(&mut self, key: u32);
    /// Opens a popup menu at a screen position; its outcome comes back as
    /// [`RawEvent::Menu`] with the same key.
    fn show_menu(&mut self, _key: u32, _items: &[MenuItem], _at: Point, _accent: &str) {}
}

/// The backend for platforms without desktop control in v1.
pub struct Unsupported;

impl Backend for Unsupported {
    fn snapshot(&mut self) -> Snapshot {
        Snapshot {
            capabilities: Capabilities::default(),
            platform: std::env::consts::OS.to_string(),
            ..Snapshot::default()
        }
    }
    fn poll(&mut self) -> Vec<RawEvent> {
        Vec::new()
    }
    fn move_window(&mut self, _: Id, _: Rect, _: bool) -> Result<(), String> {
        Err("window management is not supported on this platform".into())
    }
    fn focus(&mut self, _: Id) -> Result<(), String> {
        Err("window management is not supported on this platform".into())
    }
    fn register_hotkey(&mut self, _: u32, _: Hotkey) -> Result<(), String> {
        Err("global hotkeys are not supported on this platform".into())
    }
    fn unregister_hotkey(&mut self, _: u32) {}
    fn set_overlay(&mut self, _: u32, _: &Overlay) {}
    fn clear_overlay(&mut self, _: u32) {}
}

/// What the keyboard says while the user is asked to press a hotkey.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums)]
pub enum Capture {
    /// Nothing usable is held yet.
    Waiting,
    /// The user pressed Escape.
    Cancelled,
    /// The user pressed Delete or Backspace: no hotkey.
    Cleared,
    /// The hotkey held, in the text form `Hotkey::parse` reads.
    Combo(String),
    /// This platform cannot read the keyboard this way.
    Unsupported,
}

/// Reads the keys held right now; call it each frame while asking for a hotkey.
pub fn capture_hotkey() -> Capture {
    #[cfg(windows)]
    {
        windows::capture()
    }
    #[cfg(not(windows))]
    {
        Capture::Unsupported
    }
}

/// The backend for the platform this build runs on.
pub fn native_backend() -> Box<dyn Backend> {
    #[cfg(windows)]
    {
        Box::new(windows::Windows::start())
    }
    #[cfg(target_os = "linux")]
    {
        linux_backend()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Box::new(Unsupported)
    }
}

/// The backend for this Linux session: X11 in an X11 session, and in a
/// Wayland session the one for its desktop: KDE Plasma's through KWin, and
/// COSMIC's through its toplevel protocols. A
/// Wayland desktop without one reports every capability off rather than
/// touching only the X11 windows XWayland runs. The `BONES_WINDOW_MANAGER`
/// environment variable names one to use instead: `x11`, `kde`, or `cosmic`.
#[cfg(target_os = "linux")]
fn linux_backend() -> Box<dyn Backend> {
    let chosen = std::env::var("BONES_WINDOW_MANAGER").ok();
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let wayland = session == "wayland" || std::env::var_os("WAYLAND_DISPLAY").is_some();
    let name = chosen.unwrap_or_else(|| match () {
        _ if !wayland => "x11".into(),
        _ if desktop.split(':').any(|d| d.eq_ignore_ascii_case("kde")) => "kde".into(),
        _ if desktop.split(':').any(|d| d.eq_ignore_ascii_case("cosmic")) => "cosmic".into(),
        _ => String::new(),
    });
    if name == "cosmic" {
        if let Some(backend) = cosmic::Cosmic::connect() {
            return Box::new(backend);
        }
    }
    if name == "kde" {
        if let Some(backend) = kde::Kde::connect() {
            return Box::new(backend);
        }
    }
    if name == "x11" {
        if let Some(backend) = x11::X11::connect() {
            return Box::new(backend);
        }
    }
    Box::new(Unsupported)
}

/// A hotkey or overlay a guest owns: `(owner, its own id)`.
type Owned = (String, String);

struct State {
    backend: Box<dyn Backend>,
    hotkeys: HashMap<Owned, u32>,
    overlays: HashMap<Owned, u32>,
    /// The popup menus opened, by key.
    menus: HashMap<u32, Owned>,
    next_key: u32,
    /// For a guest that is reloading: what its replacement asked for so far.
    renewed: HashMap<String, HashSet<Owned>>,
    inbox: Vec<Envelope>,
    /// The guests that asked for the window trace.
    tracers: HashSet<String>,
    /// Moves asked for with a delay, and when each is due.
    delayed: Vec<(std::time::Instant, wm::Move)>,
}

impl State {
    fn key(&mut self) -> u32 {
        self.next_key += 1;
        self.next_key
    }

    fn renew(&mut self, owned: &Owned) {
        if let Some(renewed) = self.renewed.get_mut(&owned.0) {
            renewed.insert(owned.clone());
        }
    }

    fn release(&mut self, owner: &str, keep: Option<&HashSet<Owned>>) {
        if keep.is_none() {
            self.tracers.remove(owner);
        }
        let gone =
            |owned: &Owned| owned.0 == owner && !keep.is_some_and(|keep| keep.contains(owned));
        let hotkeys: Vec<(Owned, u32)> = self
            .hotkeys
            .iter()
            .filter(|(o, _)| gone(o))
            .map(|(o, k)| (o.clone(), *k))
            .collect();
        for (owned, key) in hotkeys {
            self.backend.unregister_hotkey(key);
            self.hotkeys.remove(&owned);
        }
        let overlays: Vec<(Owned, u32)> = self
            .overlays
            .iter()
            .filter(|(o, _)| gone(o))
            .map(|(o, k)| (o.clone(), *k))
            .collect();
        for (owned, key) in overlays {
            self.backend.clear_overlay(key);
            self.overlays.remove(&owned);
        }
    }
}

#[derive(Clone)]
struct Shared(Arc<Mutex<State>>);

impl Respond for Shared {
    fn respond(&self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
        let snapshot = self.0.lock().unwrap().backend.snapshot();
        Some(wire::snapshot(&snapshot).encode())
    }
}

/// The window manager module. Register it before the guest host, so guests
/// can query it during their own `init`.
pub struct WindowManager {
    logger: Logger,
    shared: Shared,
    bus: Option<Bus>,
    trace: Trace,
}

impl WindowManager {
    /// A module that acts through `backend`, usually [`native_backend`]'s.
    pub fn new(logger: Logger, backend: Box<dyn Backend>) -> Self {
        Self {
            logger,
            shared: Shared(Arc::new(Mutex::new(State {
                backend,
                hotkeys: HashMap::new(),
                overlays: HashMap::new(),
                menus: HashMap::new(),
                next_key: 0,
                renewed: HashMap::new(),
                inbox: Vec::new(),
                tracers: HashSet::new(),
                delayed: Vec::new(),
            }))),
            bus: None,
            trace: Trace::off(),
        }
    }

    /// Records what the module sees and does to `trace` while a guest asks
    /// for it on `window-manager/trace`.
    pub fn trace(mut self, trace: Trace) -> Self {
        self.trace = trace;
        self
    }

    fn publish<M: Message + EncodeMessage>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            let payload = message.encode();
            self.trace.message("out", M::TOPIC, None, &payload);
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: ENDPOINT.to_string(),
                payload,
            });
        }
    }

    fn apply(&self, state: &mut State, envelope: &Envelope) -> Result<(), String> {
        let owner = envelope.sender.clone();
        let payload = &envelope.payload;
        let bad = |err: bones_engine_messages::DecodeError| {
            format!("bad payload on {}: {err:?}", envelope.topic)
        };
        match envelope.topic.as_str() {
            LifecycleEvent::TOPIC => {
                let event = LifecycleEvent::decode(payload).map_err(|err| err.to_string())?;
                let name = event.extension.to_string();
                match event.event {
                    Lifecycle::Reloading => {
                        state.renewed.insert(name, HashSet::new());
                    }
                    Lifecycle::Reloaded => {
                        let keep = state.renewed.remove(&name).unwrap_or_default();
                        state.release(&name, Some(&keep));
                    }
                    Lifecycle::Stopped | Lifecycle::Faulted => {
                        state.renewed.remove(&name);
                        state.release(&name, None);
                    }
                    _ => {}
                }
            }
            wm::Move::TOPIC => {
                let request = wm::Move::decode(payload).map_err(bad)?;
                // A newer move of the window replaces one still waiting.
                state
                    .delayed
                    .retain(|(_, waiting)| waiting.id != request.id);
                if request.delay > 0 {
                    let due = std::time::Instant::now()
                        + std::time::Duration::from_millis(request.delay.into());
                    state.delayed.push((due, request));
                } else {
                    state.backend.move_window(
                        request.id,
                        wire::rect(request.rect),
                        request.raise,
                    )?;
                }
            }
            wm::Trace::TOPIC => {
                if wm::Trace::decode(payload).map_err(bad)?.on {
                    state.tracers.insert(owner);
                } else {
                    state.tracers.remove(&owner);
                }
            }
            wm::Focus::TOPIC => {
                state
                    .backend
                    .focus(wm::Focus::decode(payload).map_err(bad)?.id)?;
            }
            wm::Minimize::TOPIC => {
                state
                    .backend
                    .minimize(wm::Minimize::decode(payload).map_err(bad)?.id)?;
            }
            wm::Restore::TOPIC => {
                state
                    .backend
                    .restore(wm::Restore::decode(payload).map_err(bad)?.id)?;
            }
            wm::RegisterHotkey::TOPIC => {
                let request = wm::RegisterHotkey::decode(payload).map_err(bad)?;
                let hotkey = Hotkey::parse(request.keys)?;
                let owned = (owner, request.id.to_string());
                if let Some(old) = state.hotkeys.remove(&owned) {
                    state.backend.unregister_hotkey(old);
                }
                let key = state.key();
                state
                    .backend
                    .register_hotkey(key, hotkey)
                    .map_err(|err| format!("{}: {err}", request.keys))?;
                state.renew(&owned);
                state.hotkeys.insert(owned, key);
            }
            wm::UnregisterHotkey::TOPIC => {
                let request = wm::UnregisterHotkey::decode(payload).map_err(bad)?;
                if let Some(key) = state.hotkeys.remove(&(owner, request.id.to_string())) {
                    state.backend.unregister_hotkey(key);
                }
            }
            wm::SetOverlay::TOPIC => {
                let request = wm::SetOverlay::decode(payload).map_err(bad)?;
                let overlay = Overlay {
                    rect: wire::rect(request.rect),
                    color: request.color.to_string(),
                    width: request.width,
                    fill: (request.fill > 0.0).then_some(request.fill),
                    radius: request.radius,
                    badge: (!request.badge.is_empty()).then(|| request.badge.to_string()),
                    attach: (request.attach != 0).then_some(request.attach),
                    fade_in: (request.fade_in != 0).then_some(request.fade_in),
                };
                let owned = (owner, request.id.to_string());
                let key = match state.overlays.get(&owned) {
                    Some(key) => *key,
                    None => state.key(),
                };
                state.backend.set_overlay(key, &overlay);
                state.renew(&owned);
                state.overlays.insert(owned, key);
            }
            wm::Menu::TOPIC => {
                let request = wm::Menu::decode(payload).map_err(bad)?;
                let key = state.key();
                state.menus.insert(key, (owner, request.id.to_string()));
                let items: Vec<MenuItem> = request
                    .items
                    .iter()
                    .map(|item| MenuItem {
                        id: item.id,
                        label: item.label.to_string(),
                        checked: item.checked,
                        window: (item.window != 0).then_some(item.window),
                    })
                    .collect();
                let accent = if request.accent.is_empty() {
                    "#00bcd4"
                } else {
                    request.accent
                };
                state
                    .backend
                    .show_menu(key, &items, wire::point(request.at), accent);
            }
            wm::ClearOverlay::TOPIC => {
                let request = wm::ClearOverlay::decode(payload).map_err(bad)?;
                if let Some(key) = state.overlays.remove(&(owner, request.id.to_string())) {
                    state.backend.clear_overlay(key);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn translate(&self, state: &State, event: RawEvent) {
        match event {
            RawEvent::Opened(info) => self.publish(&wm::WindowOpened {
                window: wire::window(&info),
            }),
            RawEvent::Closed(id) => self.publish(&wm::WindowClosed { id }),
            RawEvent::Focused(id) => self.publish(&wm::WindowFocused { id }),
            RawEvent::Minimized(id) => self.publish(&wm::WindowMinimized { id }),
            RawEvent::Settled(id, rect, requested) => self.publish(&wm::WindowSettled {
                id,
                rect: wire::wire_rect(rect),
                requested: wire::wire_rect(requested),
            }),
            RawEvent::DragStarted(id, cursor) => self.publish(&wm::DragStarted {
                id,
                cursor: wire::wire_point(cursor),
            }),
            RawEvent::Dragging(id, rect, cursor) => self.publish(&wm::Dragging {
                id,
                rect: wire::wire_rect(rect),
                cursor: wire::wire_point(cursor),
            }),
            RawEvent::Dragged(id, rect, cursor) => self.publish(&wm::DragEnded {
                id,
                rect: wire::wire_rect(rect),
                cursor: wire::wire_point(cursor),
            }),
            RawEvent::Maximized(id, maximized) => {
                self.publish(&wm::WindowMaximized { id, maximized })
            }
            RawEvent::Moved(id, rect) => self.publish(&wm::WindowMoved {
                id,
                rect: wire::wire_rect(rect),
            }),
            RawEvent::MonitorsChanged(monitors) => self.publish(&wm::MonitorsChanged {
                monitors: monitors.iter().map(wire::monitor).collect(),
            }),
            RawEvent::Hotkey(key) => {
                if let Some(((owner, id), _)) = state.hotkeys.iter().find(|(_, k)| **k == key) {
                    self.publish(&wm::HotkeyPressed { owner, id });
                }
            }
            RawEvent::OverlayClicked(key) => {
                if let Some(((owner, id), _)) = state.overlays.iter().find(|(_, k)| **k == key) {
                    self.publish(&wm::OverlayClicked { owner, id });
                }
            }
            RawEvent::Menu(key, item) => {
                if let Some((owner, id)) = state.menus.get(&key) {
                    self.publish(&wm::MenuChosen { owner, id, item });
                }
            }
        }
    }
}

impl Handler for WindowManager {
    fn handle(&mut self, envelope: &Envelope) {
        // Applied after the tick, outside any guest's call.
        self.shared.0.lock().unwrap().inbox.push(envelope.clone());
    }
}

impl Module for WindowManager {
    fn name(&self) -> &str {
        ENDPOINT
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("the window manager needs the bus service")?,
        );
        let registry = ctx
            .get_service::<Registry>()
            .cloned()
            .ok_or("the window manager needs the registry service")?;
        // Answered outside the module's own lock, so a guest can ask during
        // its `init` while this module is busy.
        registry.insert(ENDPOINT, Arc::new(self.shared.clone()));
        for topic in [
            wm::Move::TOPIC,
            wm::Focus::TOPIC,
            wm::Minimize::TOPIC,
            wm::Restore::TOPIC,
            wm::Trace::TOPIC,
            wm::RegisterHotkey::TOPIC,
            wm::UnregisterHotkey::TOPIC,
            wm::SetOverlay::TOPIC,
            wm::ClearOverlay::TOPIC,
            wm::Menu::TOPIC,
            LifecycleEvent::TOPIC,
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }

    fn before_tick(&mut self) {
        let shared = self.shared.clone();
        let mut state = shared.0.lock().unwrap();
        if self.trace.snapshot_due() {
            let snapshot = state.backend.snapshot();
            let payload = wire::snapshot(&snapshot).encode();
            self.trace
                .message("snapshot", "window-manager/snapshot", None, &payload);
        }
        let now = std::time::Instant::now();
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut state.delayed)
            .into_iter()
            .partition(|(at, _)| *at <= now);
        state.delayed = waiting;
        for (_, request) in due {
            if let Err(err) =
                state
                    .backend
                    .move_window(request.id, wire::rect(request.rect), request.raise)
            {
                self.logger.warn(ENDPOINT, &format!("delayed move: {err}"));
            }
        }
        let events = state.backend.poll();
        // A window that moves many times in a frame is reported once.
        let mut moved: HashMap<Id, Rect> = HashMap::new();
        let mut dragging: HashMap<Id, (Rect, Point)> = HashMap::new();
        for event in events {
            match event {
                RawEvent::Moved(id, rect) => {
                    moved.insert(id, rect);
                }
                RawEvent::Dragging(id, rect, cursor) => {
                    dragging.insert(id, (rect, cursor));
                }
                // The end of a drag comes after its last position.
                RawEvent::Dragged(id, rect, cursor) => {
                    if let Some((rect, cursor)) = dragging.remove(&id) {
                        self.translate(&state, RawEvent::Dragging(id, rect, cursor));
                    }
                    self.translate(&state, RawEvent::Dragged(id, rect, cursor));
                }
                other => self.translate(&state, other),
            }
        }
        for (id, rect) in moved {
            self.translate(&state, RawEvent::Moved(id, rect));
        }
        for (id, (rect, cursor)) in dragging {
            self.translate(&state, RawEvent::Dragging(id, rect, cursor));
        }
    }

    fn after_tick(&mut self) {
        let shared = self.shared.clone();
        let mut state = shared.0.lock().unwrap();
        let inbox = std::mem::take(&mut state.inbox);
        for envelope in inbox {
            self.trace.message(
                "in",
                &envelope.topic,
                Some(&envelope.sender),
                &envelope.payload,
            );
            if let Err(err) = self.apply(&mut state, &envelope) {
                self.trace.record(serde_json::json!({
                    "kind": "error",
                    "topic": envelope.topic,
                    "sender": envelope.sender,
                    "error": err,
                }));
                self.logger.warn(
                    ENDPOINT,
                    &format!("{} from '{}': {err}", envelope.topic, envelope.sender),
                );
            }
            // Started or stopped by a request, or by its guest stopping.
            let wanted = !state.tracers.is_empty();
            if wanted != self.trace.enabled() {
                if let Err(err) = self.trace.set_enabled(wanted) {
                    self.logger.warn(ENDPOINT, &err);
                    state.tracers.clear();
                }
            }
        }
    }

    fn shutdown(&mut self) {
        let mut state = self.shared.0.lock().unwrap();
        let owners: HashSet<String> = state
            .hotkeys
            .keys()
            .chain(state.overlays.keys())
            .map(|o| o.0.clone())
            .collect();
        for owner in owners {
            state.release(&owner, None);
        }
    }
}

#[cfg(test)]
mod tests;
