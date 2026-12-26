//! The X11 backend, for any window manager that follows EWMH: GNOME, KDE
//! Plasma, Xfce, and the rest in an X11 session.
//!
//! - Windows come from `_NET_CLIENT_LIST`, focus from `_NET_ACTIVE_WINDOW`,
//!   minimized and maximized from `_NET_WM_STATE`, and the visible frame from
//!   the client geometry plus `_NET_FRAME_EXTENTS`.
//! - Moves go through `_NET_MOVERESIZE_WINDOW`, focus through
//!   `_NET_ACTIVE_WINDOW`, and minimizing through `WM_CHANGE_STATE`, so the
//!   window manager stays in charge.
//! - Monitors come from RandR, the work area from `_NET_WORKAREA`.
//! - Hotkeys are key grabs on the root window, made once for each state of
//!   Caps Lock and Num Lock.
//! - Overlays are override-redirect windows shaped to their border and
//!   taking no input; a badge takes clicks.
//!
//! Not offered here: popup menus, translucent fills, rounded borders, and the
//! drag events, which X11 has no portable way to observe.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::CURRENT_TIME;

use crate::modules::window_manager::keys::{Hotkey, Key};
use crate::modules::window_manager::model::{
    Capabilities, Id, MenuItem, Monitor, Overlay, Point, Rect, Snapshot, WindowInfo,
};
use crate::modules::window_manager::{Backend, RawEvent};

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        _NET_CLIENT_LIST,
        _NET_ACTIVE_WINDOW,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_MAXIMIZED_HORZ,
        _NET_FRAME_EXTENTS,
        _NET_WORKAREA,
        _NET_MOVERESIZE_WINDOW,
        WM_CHANGE_STATE,
        UTF8_STRING,
    }
}

/// How long a moved window may take to report its new frame.
const SETTLE: Duration = Duration::from_millis(300);
const LOCK: u16 = 1 << 1;
const NUM_LOCK: u16 = 1 << 4;

struct Grab {
    keycode: u8,
    modifiers: u16,
}

struct Drawn {
    window: xproto::Window,
    badge: Option<String>,
    color: u32,
}

pub(crate) struct X11 {
    conn: RustConnection,
    root: xproto::Window,
    atoms: Atoms,
    known: HashMap<Id, WindowInfo>,
    focused: Option<Id>,
    monitors: Vec<Monitor>,
    /// Moves waiting to report the frame the window took.
    checks: Vec<(Id, Instant, Rect)>,
    grabs: HashMap<u32, Grab>,
    overlays: HashMap<u32, Drawn>,
    font: xproto::Font,
}

impl X11 {
    /// Connects to the display, or `None` when there is none to reach.
    pub(crate) fn connect() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots[screen].root;
        let atoms = Atoms::new(&conn).ok()?.reply().ok()?;
        conn.change_window_attributes(
            root,
            &xproto::ChangeWindowAttributesAux::new()
                .event_mask(xproto::EventMask::PROPERTY_CHANGE),
        )
        .ok()?;
        let _ = conn.randr_select_input(root, randr::NotifyMask::SCREEN_CHANGE);
        let font = conn.generate_id().ok()?;
        let _ = conn.open_font(font, b"fixed");
        let mut x11 = Self {
            conn,
            root,
            atoms,
            known: HashMap::new(),
            focused: None,
            monitors: Vec::new(),
            checks: Vec::new(),
            grabs: HashMap::new(),
            overlays: HashMap::new(),
            font,
        };
        x11.monitors = x11.read_monitors();
        for id in x11.client_list() {
            x11.watch(id);
            if let Some(info) = x11.describe(id) {
                x11.known.insert(id, info);
            }
        }
        x11.focused = x11.active().filter(|id| x11.known.contains_key(id));
        let _ = x11.conn.flush();
        Some(x11)
    }

    fn property32(&self, window: xproto::Window, atom: xproto::Atom) -> Vec<u32> {
        self.conn
            .get_property(false, window, atom, xproto::AtomEnum::ANY, 0, 1024)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .and_then(|reply| reply.value32().map(|values| values.collect()))
            .unwrap_or_default()
    }

    fn property_text(&self, window: xproto::Window, atom: xproto::Atom) -> Option<Vec<u8>> {
        let reply = self
            .conn
            .get_property(false, window, atom, xproto::AtomEnum::ANY, 0, 4096)
            .ok()?
            .reply()
            .ok()?;
        (!reply.value.is_empty()).then_some(reply.value)
    }

    fn client_list(&self) -> Vec<Id> {
        self.property32(self.root, self.atoms._NET_CLIENT_LIST)
    }

    fn active(&self) -> Option<Id> {
        self.property32(self.root, self.atoms._NET_ACTIVE_WINDOW)
            .first()
            .copied()
            .filter(|id| *id != 0)
    }

    fn watch(&self, id: Id) {
        let mask = xproto::EventMask::STRUCTURE_NOTIFY | xproto::EventMask::PROPERTY_CHANGE;
        let _ = self.conn.change_window_attributes(
            id,
            &xproto::ChangeWindowAttributesAux::new().event_mask(mask),
        );
    }

    /// Hidden (minimized) and maximized, from `_NET_WM_STATE`.
    fn state(&self, id: Id) -> (bool, bool) {
        let state = self.property32(id, self.atoms._NET_WM_STATE);
        let has = |atom| state.contains(&atom);
        (
            has(self.atoms._NET_WM_STATE_HIDDEN),
            has(self.atoms._NET_WM_STATE_MAXIMIZED_VERT)
                && has(self.atoms._NET_WM_STATE_MAXIMIZED_HORZ),
        )
    }

    /// The decorations around the client: left, right, top, bottom.
    fn extents(&self, id: Id) -> [i32; 4] {
        let e = self.property32(id, self.atoms._NET_FRAME_EXTENTS);
        match e.as_slice() {
            [l, r, t, b, ..] => [*l as i32, *r as i32, *t as i32, *b as i32],
            _ => [0; 4],
        }
    }

    /// The visible frame: the client in root coordinates, plus decorations.
    fn frame(&self, id: Id) -> Option<Rect> {
        let geometry = self.conn.get_geometry(id).ok()?.reply().ok()?;
        let origin = self
            .conn
            .translate_coordinates(id, self.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        let [l, r, t, b] = self.extents(id);
        Some(Rect {
            x: origin.dst_x as i32 - l,
            y: origin.dst_y as i32 - t,
            w: geometry.width as i32 + l + r,
            h: geometry.height as i32 + t + b,
        })
    }

    fn monitor_of(&self, rect: Rect) -> Id {
        let (cx, cy) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
        self.monitors
            .iter()
            .find(|m| {
                let r = m.rect;
                cx >= r.x && cx < r.x + r.w && cy >= r.y && cy < r.y + r.h
            })
            .or_else(|| self.monitors.first())
            .map_or(0, |m| m.id)
    }

    fn describe(&self, id: Id) -> Option<WindowInfo> {
        let rect = self.frame(id)?;
        let title = self
            .property_text(id, self.atoms._NET_WM_NAME)
            .or_else(|| self.property_text(id, xproto::AtomEnum::WM_NAME.into()))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        // WM_CLASS is "instance\0class\0"; the class names the program.
        let class = self
            .property_text(id, xproto::AtomEnum::WM_CLASS.into())
            .map(|bytes| {
                let parts: Vec<&[u8]> = bytes.split(|b| *b == 0).collect();
                String::from_utf8_lossy(parts.get(1).copied().unwrap_or_default()).into_owned()
            })
            .unwrap_or_default();
        let (minimized, maximized) = self.state(id);
        Some(WindowInfo {
            id,
            title,
            class,
            rect,
            monitor: self.monitor_of(rect),
            minimized,
            maximized,
        })
    }

    fn read_monitors(&self) -> Vec<Monitor> {
        let work = self.property32(self.root, self.atoms._NET_WORKAREA);
        let work = match work.as_slice() {
            [x, y, w, h, ..] => Some(Rect {
                x: *x as i32,
                y: *y as i32,
                w: *w as i32,
                h: *h as i32,
            }),
            _ => None,
        };
        let Some(reply) = self
            .conn
            .randr_get_monitors(self.root, true)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
        else {
            return Vec::new();
        };
        reply
            .monitors
            .iter()
            .map(|m| {
                let rect = Rect {
                    x: m.x as i32,
                    y: m.y as i32,
                    w: m.width as i32,
                    h: m.height as i32,
                };
                Monitor {
                    id: m.name,
                    rect,
                    work: work.map_or(rect, |work| intersect(rect, work)),
                    corner_radius: 0,
                }
            })
            .collect()
    }

    fn client_message(&self, window: xproto::Window, atom: xproto::Atom, data: [u32; 5]) {
        let event = xproto::ClientMessageEvent::new(32, window, atom, data);
        let mask =
            xproto::EventMask::SUBSTRUCTURE_REDIRECT | xproto::EventMask::SUBSTRUCTURE_NOTIFY;
        let _ = self.conn.send_event(false, self.root, mask, event);
    }

    fn unmaximize(&self, id: Id) {
        const REMOVE: u32 = 0;
        self.client_message(
            id,
            self.atoms._NET_WM_STATE,
            [
                REMOVE,
                self.atoms._NET_WM_STATE_MAXIMIZED_VERT,
                self.atoms._NET_WM_STATE_MAXIMIZED_HORZ,
                2,
                0,
            ],
        );
    }

    fn refresh_clients(&mut self, out: &mut Vec<RawEvent>) {
        let now = self.client_list();
        let gone: Vec<Id> = self
            .known
            .keys()
            .filter(|id| !now.contains(id))
            .copied()
            .collect();
        for id in gone {
            self.known.remove(&id);
            out.push(RawEvent::Closed(id));
        }
        for id in now {
            if self.known.contains_key(&id) {
                continue;
            }
            self.watch(id);
            if let Some(info) = self.describe(id) {
                self.known.insert(id, info.clone());
                if !info.minimized {
                    out.push(RawEvent::Opened(info));
                }
            }
        }
    }

    fn on_state(&mut self, id: Id, out: &mut Vec<RawEvent>) {
        let (hidden, maximized) = self.state(id);
        let Some(info) = self.known.get(&id).cloned() else {
            return;
        };
        if hidden != info.minimized {
            if hidden {
                out.push(RawEvent::Minimized(id));
            } else if let Some(fresh) = self.describe(id) {
                out.push(RawEvent::Opened(fresh));
            }
        }
        if maximized != info.maximized && !hidden {
            out.push(RawEvent::Maximized(id, maximized));
        }
        if let Some(entry) = self.known.get_mut(&id) {
            entry.minimized = hidden;
            entry.maximized = maximized;
        }
    }

    fn on_frame(&mut self, id: Id, out: &mut Vec<RawEvent>) {
        let Some(rect) = self.frame(id) else { return };
        let monitor = self.monitor_of(rect);
        let Some(info) = self.known.get_mut(&id) else {
            return;
        };
        if info.minimized {
            return;
        }
        if rect != info.rect {
            info.rect = rect;
            info.monitor = monitor;
            out.push(RawEvent::Moved(id, rect));
        }
        if let Some(at) = self.checks.iter().position(|(check, _, _)| *check == id) {
            let (_, _, requested) = self.checks.remove(at);
            out.push(RawEvent::Settled(id, rect, requested));
        }
    }

    fn keycode(&self, key: Key) -> Option<u8> {
        let keysym = keysym(key)?;
        let setup = self.conn.setup();
        let (min, max) = (setup.min_keycode, setup.max_keycode);
        let map = self
            .conn
            .get_keyboard_mapping(min, max - min + 1)
            .ok()?
            .reply()
            .ok()?;
        let per = map.keysyms_per_keycode as usize;
        map.keysyms
            .chunks(per.max(1))
            .position(|syms| syms.contains(&keysym))
            .map(|at| min + at as u8)
    }

    fn draw_badge(&self, drawn: &Drawn) {
        let Some(text) = &drawn.badge else { return };
        let Ok(gc) = self.conn.generate_id() else {
            return;
        };
        let aux = xproto::CreateGCAux::new()
            .foreground(0xffffff)
            .background(drawn.color)
            .font(self.font);
        if self.conn.create_gc(gc, drawn.window, &aux).is_ok() {
            let _ = self
                .conn
                .image_text8(gc, drawn.window, 6, 16, text.as_bytes());
            let _ = self.conn.free_gc(gc);
        }
    }

    /// The window directly below the root that holds `id`: its frame.
    fn toplevel(&self, mut id: xproto::Window) -> xproto::Window {
        while let Some(tree) = self.conn.query_tree(id).ok().and_then(|c| c.reply().ok()) {
            if tree.parent == self.root || tree.parent == 0 {
                return id;
            }
            id = tree.parent;
        }
        id
    }
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let right = (a.x + a.w).min(b.x + b.w);
    let bottom = (a.y + a.h).min(b.y + b.h);
    if right <= x || bottom <= y {
        return a;
    }
    Rect {
        x,
        y,
        w: right - x,
        h: bottom - y,
    }
}

/// The X keysym a key produces.
fn keysym(key: Key) -> Option<u32> {
    Some(match key {
        Key::Letter(c) => c.to_ascii_lowercase() as u32,
        Key::Digit(c) => c as u32,
        Key::Left => 0xff51,
        Key::Up => 0xff52,
        Key::Right => 0xff53,
        Key::Down => 0xff54,
        Key::Space => 0x20,
        Key::Enter => 0xff0d,
        Key::Tab => 0xff09,
        Key::Function(n) if (1..=24).contains(&n) => 0xffbe + u32::from(n) - 1,
        Key::Function(_) => return None,
        Key::CapsLock => 0xffe5,
    })
}

fn modifier_mask(hotkey: &Hotkey) -> u16 {
    let m = hotkey.modifiers;
    let mut mask = 0;
    if m.shift {
        mask |= 1;
    }
    if m.ctrl {
        mask |= 1 << 2;
    }
    if m.alt {
        mask |= 1 << 3;
    }
    if m.win {
        mask |= 1 << 6;
    }
    mask
}

/// `#rrggbb` as a TrueColor pixel.
fn pixel(color: (u8, u8, u8)) -> u32 {
    (u32::from(color.0) << 16) | (u32::from(color.1) << 8) | u32::from(color.2)
}

impl Backend for X11 {
    fn snapshot(&mut self) -> Snapshot {
        self.monitors = self.read_monitors();
        Snapshot {
            capabilities: Capabilities {
                list: true,
                move_windows: true,
                focus: true,
                minimize: true,
                hotkeys: true,
                overlays: true,
                menus: false,
            },
            platform: "x11".into(),
            windows: self.known.values().cloned().collect(),
            monitors: self.monitors.clone(),
            focused: self.focused,
        }
    }

    fn poll(&mut self) -> Vec<RawEvent> {
        let mut out = Vec::new();
        while let Ok(Some(event)) = self.conn.poll_for_event() {
            match event {
                Event::PropertyNotify(e) if e.window == self.root => {
                    if e.atom == self.atoms._NET_CLIENT_LIST {
                        self.refresh_clients(&mut out);
                    } else if e.atom == self.atoms._NET_ACTIVE_WINDOW {
                        let active = self.active().filter(|id| self.known.contains_key(id));
                        if active != self.focused {
                            self.focused = active;
                            if let Some(id) = active {
                                out.push(RawEvent::Focused(id));
                            }
                        }
                    } else if e.atom == self.atoms._NET_WORKAREA {
                        self.monitors = self.read_monitors();
                        out.push(RawEvent::MonitorsChanged(self.monitors.clone()));
                    }
                }
                Event::PropertyNotify(e) if self.known.contains_key(&e.window) => {
                    if e.atom == self.atoms._NET_WM_STATE {
                        self.on_state(e.window, &mut out);
                    } else if e.atom == self.atoms._NET_FRAME_EXTENTS {
                        self.on_frame(e.window, &mut out);
                    }
                }
                Event::ConfigureNotify(e) if self.known.contains_key(&e.window) => {
                    self.on_frame(e.window, &mut out);
                }
                Event::RandrScreenChangeNotify(_) => {
                    self.monitors = self.read_monitors();
                    out.push(RawEvent::MonitorsChanged(self.monitors.clone()));
                }
                Event::KeyPress(e) => {
                    let state = u16::from(e.state) & !(LOCK | NUM_LOCK);
                    if let Some((key, _)) = self
                        .grabs
                        .iter()
                        .find(|(_, g)| g.keycode == e.detail && g.modifiers == state)
                    {
                        out.push(RawEvent::Hotkey(*key));
                    }
                }
                Event::ButtonPress(e) => {
                    if let Some((key, _)) = self
                        .overlays
                        .iter()
                        .find(|(_, d)| d.window == e.event && d.badge.is_some())
                    {
                        out.push(RawEvent::OverlayClicked(*key));
                    }
                }
                Event::Expose(e) => {
                    if let Some(drawn) = self.overlays.values().find(|d| d.window == e.window) {
                        self.draw_badge(drawn);
                    }
                }
                _ => {}
            }
        }
        // A window that ignored the move still reports where it stayed.
        let now = Instant::now();
        let (late, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.checks)
            .into_iter()
            .partition(|(_, at, _)| now.duration_since(*at) > SETTLE);
        self.checks = waiting;
        for (id, _, requested) in late {
            if let Some(rect) = self.frame(id) {
                out.push(RawEvent::Settled(id, rect, requested));
            }
        }
        let _ = self.conn.flush();
        out
    }

    fn move_window(&mut self, id: Id, rect: Rect, raise: bool) -> Result<(), String> {
        let info = self.known.get(&id).ok_or("no such window")?;
        if info.maximized {
            self.unmaximize(id);
        }
        // The request places the client; the decorations go around it.
        let [l, r, t, b] = self.extents(id);
        const STATIC_GRAVITY: u32 = 10;
        const XYWH: u32 = 0b1111 << 8;
        const FROM_PAGER: u32 = 2 << 12;
        self.client_message(
            id,
            self.atoms._NET_MOVERESIZE_WINDOW,
            [
                STATIC_GRAVITY | XYWH | FROM_PAGER,
                (rect.x + l) as u32,
                (rect.y + t) as u32,
                (rect.w - l - r).max(1) as u32,
                (rect.h - t - b).max(1) as u32,
            ],
        );
        if raise {
            let _ = self.conn.configure_window(
                id,
                &xproto::ConfigureWindowAux::new().stack_mode(xproto::StackMode::ABOVE),
            );
        }
        self.checks.retain(|(check, _, _)| *check != id);
        self.checks.push((id, Instant::now(), rect));
        self.conn.flush().map_err(|e| e.to_string())
    }

    fn focus(&mut self, id: Id) -> Result<(), String> {
        self.client_message(
            id,
            self.atoms._NET_ACTIVE_WINDOW,
            [2, CURRENT_TIME, 0, 0, 0],
        );
        self.conn.flush().map_err(|e| e.to_string())
    }

    fn minimize(&mut self, id: Id) -> Result<(), String> {
        const ICONIC: u32 = 3;
        self.client_message(id, self.atoms.WM_CHANGE_STATE, [ICONIC, 0, 0, 0, 0]);
        self.conn.flush().map_err(|e| e.to_string())
    }

    fn restore(&mut self, id: Id) -> Result<(), String> {
        let (hidden, maximized) = self.state(id);
        if hidden {
            let _ = self.conn.map_window(id);
        }
        if maximized {
            self.unmaximize(id);
        }
        self.conn.flush().map_err(|e| e.to_string())
    }

    fn register_hotkey(&mut self, key: u32, hotkey: Hotkey) -> Result<(), String> {
        let keycode = self
            .keycode(hotkey.key)
            .ok_or("this keyboard has no such key")?;
        let modifiers = modifier_mask(&hotkey);
        for extra in [0, LOCK, NUM_LOCK, LOCK | NUM_LOCK] {
            self.conn
                .grab_key(
                    false,
                    self.root,
                    (modifiers | extra).into(),
                    keycode,
                    xproto::GrabMode::ASYNC,
                    xproto::GrabMode::ASYNC,
                )
                .map_err(|e| e.to_string())?
                .check()
                .map_err(|_| "another program holds this hotkey".to_string())?;
        }
        self.grabs.insert(key, Grab { keycode, modifiers });
        Ok(())
    }

    fn unregister_hotkey(&mut self, key: u32) {
        if let Some(grab) = self.grabs.remove(&key) {
            for extra in [0, LOCK, NUM_LOCK, LOCK | NUM_LOCK] {
                let _ =
                    self.conn
                        .ungrab_key(grab.keycode, self.root, (grab.modifiers | extra).into());
            }
            let _ = self.conn.flush();
        }
    }

    fn set_overlay(&mut self, key: u32, overlay: &Overlay) {
        let rect = overlay.rect;
        let color = pixel(overlay.rgb());
        let window = match self.overlays.get(&key) {
            Some(drawn) => drawn.window,
            None => {
                let Ok(window) = self.conn.generate_id() else {
                    return;
                };
                let aux = xproto::CreateWindowAux::new()
                    .override_redirect(1)
                    .background_pixel(color)
                    .event_mask(xproto::EventMask::BUTTON_PRESS | xproto::EventMask::EXPOSURE);
                let created = self.conn.create_window(
                    x11rb::COPY_DEPTH_FROM_PARENT,
                    window,
                    self.root,
                    rect.x as i16,
                    rect.y as i16,
                    rect.w.max(1) as u16,
                    rect.h.max(1) as u16,
                    0,
                    xproto::WindowClass::INPUT_OUTPUT,
                    x11rb::COPY_FROM_PARENT,
                    &aux,
                );
                if created.is_err() {
                    return;
                }
                window
            }
        };
        // A line is one pixel tall in the request; give it the border's width.
        let (w, h) = (
            rect.w.max(1),
            if rect.h == 0 {
                overlay.width.max(1)
            } else {
                rect.h
            },
        );
        let _ = self.conn.change_window_attributes(
            window,
            &xproto::ChangeWindowAttributesAux::new().background_pixel(color),
        );
        let _ = self.conn.configure_window(
            window,
            &xproto::ConfigureWindowAux::new()
                .x(rect.x)
                .y(rect.y)
                .width(w as u32)
                .height(h as u32),
        );
        let badge = overlay.badge.clone();
        if badge.is_none() && rect.h > 0 {
            // A border only: the bounding shape is the frame around the rect.
            let b = overlay.width.max(1) as i16;
            let (w, h) = (w as i16, h as i16);
            let frame = [
                xproto::Rectangle {
                    x: 0,
                    y: 0,
                    width: w as u16,
                    height: b as u16,
                },
                xproto::Rectangle {
                    x: 0,
                    y: h - b,
                    width: w as u16,
                    height: b as u16,
                },
                xproto::Rectangle {
                    x: 0,
                    y: 0,
                    width: b as u16,
                    height: h as u16,
                },
                xproto::Rectangle {
                    x: w - b,
                    y: 0,
                    width: b as u16,
                    height: h as u16,
                },
            ];
            let _ = self.conn.shape_rectangles(
                shape::SO::SET,
                shape::SK::BOUNDING,
                xproto::ClipOrdering::UNSORTED,
                window,
                0,
                0,
                &frame,
            );
        }
        if badge.is_none() {
            // Clicks fall through to the windows below.
            let _ = self.conn.shape_rectangles(
                shape::SO::SET,
                shape::SK::INPUT,
                xproto::ClipOrdering::UNSORTED,
                window,
                0,
                0,
                &[],
            );
        }
        let stacking = match overlay.attach {
            Some(id) => xproto::ConfigureWindowAux::new()
                .sibling(self.toplevel(id))
                .stack_mode(xproto::StackMode::ABOVE),
            None => xproto::ConfigureWindowAux::new().stack_mode(xproto::StackMode::ABOVE),
        };
        let _ = self.conn.map_window(window);
        let _ = self.conn.configure_window(window, &stacking);
        let drawn = Drawn {
            window,
            badge,
            color,
        };
        self.draw_badge(&drawn);
        self.overlays.insert(key, drawn);
        let _ = self.conn.flush();
    }

    fn clear_overlay(&mut self, key: u32) {
        if let Some(drawn) = self.overlays.remove(&key) {
            let _ = self.conn.destroy_window(drawn.window);
            let _ = self.conn.flush();
        }
    }

    fn show_menu(&mut self, _key: u32, _items: &[MenuItem], _at: Point, _accent: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touches the real display: run with `cargo test -p bones-engine --features window-manager --lib modules::window_manager -- --ignored`
    /// in an X11 session, or under a Wayland one with XWayland.
    #[test]
    #[ignore]
    fn the_display_reports_monitors_and_a_new_window() {
        let mut x11 = X11::connect().expect("an X display");
        let snapshot = x11.snapshot();
        assert_eq!(snapshot.platform, "x11");
        assert!(!snapshot.monitors.is_empty(), "no monitors: {snapshot:?}");
        // A client window of our own, which the window manager should list.
        let conn = &x11.conn;
        let window = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            window,
            x11.root,
            40,
            40,
            300,
            200,
            0,
            xproto::WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &xproto::CreateWindowAux::new().background_pixel(0x336699),
        )
        .unwrap();
        conn.map_window(window).unwrap();
        conn.flush().unwrap();
        let mut opened = false;
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(50));
            opened |= x11
                .poll()
                .iter()
                .any(|event| matches!(event, RawEvent::Opened(info) if info.id == window));
            if opened {
                break;
            }
        }
        let listed = x11.client_list().contains(&window);
        x11.conn.destroy_window(window).unwrap();
        x11.conn.flush().unwrap();
        assert!(opened || !listed, "listed but never reported as opened");
        eprintln!("window manager lists clients: {listed}; reported opened: {opened}");
        let hotkey = Hotkey::parse("alt+shift+f12").unwrap();
        x11.register_hotkey(1, hotkey).unwrap();
        x11.unregister_hotkey(1);
    }
}
