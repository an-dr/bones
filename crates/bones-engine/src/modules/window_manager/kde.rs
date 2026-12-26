//! The KDE Plasma backend for a Wayland session, through KWin's scripting.
//!
//! A Wayland compositor lets no other program see or place windows, but KWin
//! runs JavaScript it is handed over D-Bus, with its own view of every window.
//!
//! - A watcher script reports windows, focus, geometry, state, and outputs by
//!   calling a D-Bus object this backend registers.
//! - Each move, focus, minimize, or restore runs as a short script that KWin
//!   loads, runs, and drops.
//! - Each hotkey is a script that keeps a KWin shortcut registered.
//!
//! Written for KWin 6 (Plasma 6). Not offered here: overlays, popup menus,
//! and drag events.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::modules::window_manager::keys::{Hotkey, Key};
use crate::modules::window_manager::model::{
    Capabilities, Id, MenuItem, Monitor, Overlay, Point, Rect, Snapshot, WindowInfo,
};
use crate::modules::window_manager::{Backend, RawEvent};

const INTERFACE: &str = "org.bones.WindowManager";
const SCRIPTING: (&str, &str, &str) = ("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting");

/// What the scripts report, as they report it.
type Inbox = Arc<Mutex<Vec<(String, Value)>>>;

struct Receiver(Inbox);

#[zbus::interface(name = "org.bones.WindowManager")]
impl Receiver {
    fn event(&self, kind: String, data: String) {
        if let Ok(value) = serde_json::from_str(&data) {
            self.0.lock().unwrap().push((kind, value));
        }
    }
}

pub(crate) struct Kde {
    conn: zbus::blocking::Connection,
    service: String,
    inbox: Inbox,
    /// KWin's window ids are UUIDs; the bus carries `u32`.
    ids: HashMap<String, Id>,
    keys: HashMap<Id, String>,
    outputs: HashMap<String, Id>,
    known: HashMap<Id, WindowInfo>,
    focused: Option<Id>,
    monitors: Vec<Monitor>,
    /// The scripts kept loaded: the watcher and one per hotkey.
    loaded: Vec<String>,
    hotkeys: HashMap<u32, String>,
    next: u32,
}

impl Kde {
    /// Connects to the session bus and starts the watcher, or `None` when
    /// KWin's scripting is out of reach.
    pub(crate) fn connect() -> Option<Self> {
        let inbox: Inbox = Arc::default();
        let service = format!("org.bones.WindowManager.p{}", std::process::id());
        let conn = zbus::blocking::connection::Builder::session()
            .ok()?
            .name(service.as_str())
            .ok()?
            .serve_at("/", Receiver(inbox.clone()))
            .ok()?
            .build()
            .ok()?;
        let mut kde = Self {
            conn,
            service,
            inbox,
            ids: HashMap::new(),
            keys: HashMap::new(),
            outputs: HashMap::new(),
            known: HashMap::new(),
            focused: None,
            monitors: Vec::new(),
            loaded: Vec::new(),
            hotkeys: HashMap::new(),
            next: 0,
        };
        let watcher = format!("{}{}", kde.prelude(), WATCHER);
        let name = kde.load(&watcher)?;
        kde.loaded.push(name);
        // The watcher reports every window and output first, then `ready`:
        // that is the starting state, not news.
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut ready = false;
        while !ready && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
            let reports = std::mem::take(&mut *kde.inbox.lock().unwrap());
            for (kind, data) in reports {
                if kind == "ready" {
                    ready = true;
                }
                let _ = kde.apply(&kind, &data);
            }
        }
        ready.then_some(kde)
    }

    /// What every script starts with: how to reach this backend, and helpers.
    fn prelude(&self) -> String {
        format!(
            "const BONES = [{service:?}, \"/\", {INTERFACE:?}];\n{PRELUDE}",
            service = self.service
        )
    }

    /// Loads and runs a script; returns the plugin name it was loaded under.
    fn load(&mut self, source: &str) -> Option<String> {
        self.next += 1;
        let name = format!("bones-wm-{}-{}", std::process::id(), self.next);
        let path = std::env::temp_dir().join(format!("{name}.js"));
        std::fs::write(&path, source).ok()?;
        let (service, object, interface) = SCRIPTING;
        let reply = self
            .conn
            .call_method(
                Some(service),
                object,
                Some(interface),
                "loadScript",
                &(path.to_string_lossy().as_ref(), name.as_str()),
            )
            .ok()?;
        let id: i32 = reply.body().deserialize().ok()?;
        let script = format!("/Scripting/Script{id}");
        self.conn
            .call_method(
                Some(service),
                script.as_str(),
                Some("org.kde.kwin.Script"),
                "run",
                &(),
            )
            .ok()?;
        let _ = std::fs::remove_file(path);
        Some(name)
    }

    fn unload(&self, name: &str) {
        let (service, object, interface) = SCRIPTING;
        let _ = self.conn.call_method(
            Some(service),
            object,
            Some(interface),
            "unloadScript",
            &(name,),
        );
    }

    /// Runs a one-off command on the window `id`, then drops the script.
    fn command(&mut self, id: Id, body: &str) -> Result<(), String> {
        let key = self.keys.get(&id).ok_or("no such window")?.clone();
        let source = format!(
            "{prelude}const w = find({key:?});\nif (w) {{\n{body}\n}}\n",
            prelude = self.prelude()
        );
        let name = self.load(&source).ok_or("KWin refused the script")?;
        self.unload(&name);
        Ok(())
    }

    fn id(&mut self, key: &str) -> Id {
        if let Some(id) = self.ids.get(key) {
            return *id;
        }
        let id = self.ids.len() as Id + 1;
        self.ids.insert(key.to_string(), id);
        self.keys.insert(id, key.to_string());
        id
    }

    fn output(&mut self, name: &str) -> Id {
        let next = self.outputs.len() as Id + 1;
        *self.outputs.entry(name.to_string()).or_insert(next)
    }

    fn window(&mut self, data: &Value) -> Option<WindowInfo> {
        let id = self.id(data["key"].as_str()?);
        let output = self.output(data["output"].as_str().unwrap_or_default());
        Some(WindowInfo {
            id,
            title: data["title"].as_str().unwrap_or_default().to_string(),
            class: data["class"].as_str().unwrap_or_default().to_string(),
            rect: rect(&data["rect"])?,
            monitor: output,
            minimized: data["minimized"].as_bool().unwrap_or(false),
            maximized: data["maximized"].as_bool().unwrap_or(false),
        })
    }

    /// Updates the state from one report, and returns the event it is.
    fn apply(&mut self, kind: &str, data: &Value) -> Option<RawEvent> {
        match kind {
            "opened" => {
                let info = self.window(data)?;
                let fresh = self
                    .known
                    .get(&info.id)
                    .is_none_or(|old| old.minimized && !info.minimized);
                self.known.insert(info.id, info.clone());
                (fresh && !info.minimized).then_some(RawEvent::Opened(info))
            }
            "minimized" => {
                let id = self.id(data["key"].as_str()?);
                let info = self.known.get_mut(&id)?;
                info.minimized = true;
                Some(RawEvent::Minimized(id))
            }
            "closed" => {
                let id = self.id(data["key"].as_str()?);
                self.known.remove(&id).map(|_| RawEvent::Closed(id))
            }
            "focused" => {
                let id = self.id(data["key"].as_str()?);
                self.focused = Some(id);
                self.known
                    .contains_key(&id)
                    .then_some(RawEvent::Focused(id))
            }
            "moved" => {
                let id = self.id(data["key"].as_str()?);
                let rect = rect(&data["rect"])?;
                let info = self.known.get_mut(&id)?;
                (info.rect != rect).then(|| {
                    info.rect = rect;
                    RawEvent::Moved(id, rect)
                })
            }
            "maximized" => {
                let id = self.id(data["key"].as_str()?);
                let maximized = data["maximized"].as_bool()?;
                let info = self.known.get_mut(&id)?;
                (info.maximized != maximized).then(|| {
                    info.maximized = maximized;
                    RawEvent::Maximized(id, maximized)
                })
            }
            "settled" => {
                let id = self.id(data["key"].as_str()?);
                Some(RawEvent::Settled(
                    id,
                    rect(&data["rect"])?,
                    rect(&data["requested"])?,
                ))
            }
            "monitors" => {
                let mut monitors = Vec::new();
                for output in data.as_array()? {
                    monitors.push(Monitor {
                        id: self.output(output["name"].as_str().unwrap_or_default()),
                        rect: rect(&output["rect"])?,
                        work: rect(&output["work"])?,
                        corner_radius: 0,
                    });
                }
                self.monitors = monitors.clone();
                Some(RawEvent::MonitorsChanged(monitors))
            }
            "hotkey" => Some(RawEvent::Hotkey(data["key"].as_u64()? as u32)),
            _ => None,
        }
    }
}

impl Drop for Kde {
    fn drop(&mut self) {
        for name in self.loaded.iter().chain(self.hotkeys.values()) {
            self.unload(name);
        }
    }
}

fn rect(value: &Value) -> Option<Rect> {
    Some(Rect {
        x: value["x"].as_i64()? as i32,
        y: value["y"].as_i64()? as i32,
        w: value["w"].as_i64()? as i32,
        h: value["h"].as_i64()? as i32,
    })
}

/// A hotkey as Qt writes a shortcut, such as `Alt+Shift+Left`.
fn qt_shortcut(hotkey: &Hotkey) -> Option<String> {
    let m = hotkey.modifiers;
    let mut parts: Vec<String> = Vec::new();
    for (on, name) in [
        (m.win, "Meta"),
        (m.ctrl, "Ctrl"),
        (m.alt, "Alt"),
        (m.shift, "Shift"),
    ] {
        if on {
            parts.push(name.into());
        }
    }
    parts.push(match hotkey.key {
        Key::Letter(c) | Key::Digit(c) => c.to_ascii_uppercase().to_string(),
        Key::Left => "Left".into(),
        Key::Right => "Right".into(),
        Key::Up => "Up".into(),
        Key::Down => "Down".into(),
        Key::Space => "Space".into(),
        Key::Enter => "Return".into(),
        Key::Tab => "Tab".into(),
        Key::Function(n) => format!("F{n}"),
        Key::CapsLock => "CapsLock".into(),
    });
    Some(parts.join("+"))
}

fn js_rect(rect: Rect) -> String {
    format!(
        "{{ x: {}, y: {}, width: {}, height: {} }}",
        rect.x, rect.y, rect.w, rect.h
    )
}

impl Backend for Kde {
    fn snapshot(&mut self) -> Snapshot {
        Snapshot {
            capabilities: Capabilities {
                list: true,
                move_windows: true,
                focus: true,
                minimize: true,
                hotkeys: true,
                overlays: false,
                menus: false,
            },
            platform: "kde".into(),
            windows: self.known.values().cloned().collect(),
            monitors: self.monitors.clone(),
            focused: self.focused,
        }
    }

    fn poll(&mut self) -> Vec<RawEvent> {
        let reports = std::mem::take(&mut *self.inbox.lock().unwrap());
        reports
            .into_iter()
            .filter_map(|(kind, data)| self.apply(&kind, &data))
            .collect()
    }

    fn move_window(&mut self, id: Id, rect: Rect, raise: bool) -> Result<(), String> {
        let key = self.keys.get(&id).cloned().unwrap_or_default();
        let raise = if raise {
            "workspace.raiseWindow(w);"
        } else {
            ""
        };
        self.command(
            id,
            &format!(
                "w.setMaximize(false, false);\n\
                 w.frameGeometry = {target};\n\
                 {raise}\n\
                 send(\"settled\", {{ key: {key:?}, rect: rect(w.frameGeometry), requested: {requested} }});",
                target = js_rect(rect),
                requested = format_args!(
                    "{{ x: {}, y: {}, w: {}, h: {} }}",
                    rect.x, rect.y, rect.w, rect.h
                ),
            ),
        )
    }

    fn focus(&mut self, id: Id) -> Result<(), String> {
        self.command(id, "workspace.activeWindow = w;")
    }

    fn minimize(&mut self, id: Id) -> Result<(), String> {
        self.command(id, "w.minimized = true;")
    }

    fn restore(&mut self, id: Id) -> Result<(), String> {
        self.command(id, "w.minimized = false;\nw.setMaximize(false, false);")
    }

    fn register_hotkey(&mut self, key: u32, hotkey: Hotkey) -> Result<(), String> {
        let shortcut = qt_shortcut(&hotkey).ok_or("KWin cannot bind this key")?;
        let source = format!(
            "{prelude}registerShortcut(\"bones-{pid}-{key}\", \"bones {key}\", {shortcut:?},\n    () => send(\"hotkey\", {{ key: {key} }}));\n",
            prelude = self.prelude(),
            pid = std::process::id(),
        );
        let name = self
            .load(&source)
            .ok_or("KWin refused the shortcut script")?;
        self.hotkeys.insert(key, name);
        Ok(())
    }

    fn unregister_hotkey(&mut self, key: u32) {
        if let Some(name) = self.hotkeys.remove(&key) {
            self.unload(&name);
        }
    }

    fn set_overlay(&mut self, _key: u32, _overlay: &Overlay) {}

    fn clear_overlay(&mut self, _key: u32) {}

    fn show_menu(&mut self, _key: u32, _items: &[MenuItem], _at: Point, _accent: &str) {}
}

/// Helpers every script has, after `BONES` names this backend's D-Bus object.
const PRELUDE: &str = r#"
function send(kind, data) {
    callDBus(BONES[0], BONES[1], BONES[2], "event", kind, JSON.stringify(data));
}
function rect(g) {
    return { x: Math.round(g.x), y: Math.round(g.y), w: Math.round(g.width), h: Math.round(g.height) };
}
function key(w) { return String(w.internalId); }
function find(k) { return workspace.windowList().find(w => key(w) === k); }
"#;

/// Reports every managed window and output, then each change, then `ready`.
const WATCHER: &str = r#"
function managed(w) { return w.normalWindow && !w.skipTaskbar; }
function maximized(w) {
    const g = w.frameGeometry, a = workspace.clientArea(KWin.MaximizeArea, w);
    return g.width >= a.width && g.height >= a.height;
}
function info(w) {
    return {
        key: key(w), title: w.caption, class: w.resourceClass, rect: rect(w.frameGeometry),
        output: w.output ? w.output.name : "", minimized: w.minimized, maximized: maximized(w),
    };
}
function watch(w) {
    if (!managed(w)) return;
    send("opened", info(w));
    w.frameGeometryChanged.connect(() => {
        send("moved", { key: key(w), rect: rect(w.frameGeometry) });
        send("maximized", { key: key(w), maximized: maximized(w) });
    });
    w.minimizedChanged.connect(() => send(w.minimized ? "minimized" : "opened", info(w)));
}
function outputs() {
    send("monitors", workspace.screens.map(o => ({
        name: o.name, rect: rect(o.geometry),
        work: rect(workspace.clientArea(KWin.MaximizeArea, o, workspace.currentDesktop)),
    })));
}
outputs();
workspace.windowList().forEach(watch);
workspace.windowAdded.connect(watch);
workspace.windowRemoved.connect(w => send("closed", { key: key(w) }));
workspace.windowActivated.connect(w => { if (w) send("focused", { key: key(w) }); });
workspace.screensChanged.connect(outputs);
if (workspace.activeWindow) send("focused", { key: key(workspace.activeWindow) });
send("ready", {});
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_are_written_as_qt_shortcuts() {
        let shortcut = |text| qt_shortcut(&Hotkey::parse(text).unwrap()).unwrap();
        assert_eq!(shortcut("alt+shift+left"), "Alt+Shift+Left");
        assert_eq!(shortcut("win+ctrl+f4"), "Meta+Ctrl+F4");
        assert_eq!(shortcut("alt+q"), "Alt+Q");
    }

    #[test]
    fn a_report_names_a_rect_in_whole_pixels() {
        let value = serde_json::json!({ "x": -8, "y": 2, "w": 300, "h": 200 });
        assert_eq!(
            rect(&value),
            Some(Rect {
                x: -8,
                y: 2,
                w: 300,
                h: 200
            })
        );
        assert_eq!(rect(&serde_json::json!({ "x": 1 })), None);
    }
}
