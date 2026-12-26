//! The COSMIC backend, through COSMIC's Wayland protocols.
//!
//! - Windows come from `ext_foreign_toplevel_list_v1`, with their state and
//!   geometry from `zcosmic_toplevel_info_v1` (version 2 and later); the
//!   geometry is relative to an output, placed through `xdg-output`.
//! - `zcosmic_toplevel_manager_v1` activates, minimizes, and restores.
//!
//! COSMIC places windows itself and offers no request to move one, so moving
//! is reported unsupported. Not offered here either: hotkeys, overlays,
//! popup menus, and drag events.

use std::collections::HashMap;

use cosmic_protocols::toplevel_info::v1::client::{
    zcosmic_toplevel_handle_v1, zcosmic_toplevel_info_v1,
};
use cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1;
use wayland_client::backend::ObjectId;
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_output, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1, ext_foreign_toplevel_list_v1,
};
use wayland_protocols::xdg::xdg_output::zv1::client::{zxdg_output_manager_v1, zxdg_output_v1};

use crate::modules::window_manager::keys::Hotkey;
use crate::modules::window_manager::model::{
    Capabilities, Id, MenuItem, Monitor, Overlay, Point, Rect, Snapshot, WindowInfo,
};
use crate::modules::window_manager::{Backend, RawEvent};

use ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1 as Foreign;
use zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1 as Handle;

#[derive(Default)]
struct Toplevel {
    foreign: Option<Foreign>,
    handle: Option<Handle>,
    title: String,
    app_id: String,
    /// Relative to `output`.
    geometry: Option<(ObjectId, Rect)>,
    minimized: bool,
    maximized: bool,
    activated: bool,
    /// Reported as opened, so later changes are news.
    announced: bool,
    rect: Rect,
}

#[derive(Default, Clone)]
struct Output {
    id: Id,
    rect: Rect,
}

#[derive(Default)]
struct State {
    toplevels: HashMap<Id, Toplevel>,
    /// The output object of each `xdg-output`, and what it reports.
    outputs: HashMap<ObjectId, Output>,
    xdg: HashMap<ObjectId, ObjectId>,
    info: Option<zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1>,
    focused: Option<Id>,
    events: Vec<RawEvent>,
    next: Id,
}

impl State {
    fn absolute(&self, top: &Toplevel) -> Rect {
        match &top.geometry {
            Some((output, rect)) => {
                let origin = self.outputs.get(output).map(|o| o.rect).unwrap_or_default();
                Rect {
                    x: origin.x + rect.x,
                    y: origin.y + rect.y,
                    w: rect.w,
                    h: rect.h,
                }
            }
            None => top.rect,
        }
    }

    fn monitor_of(&self, top: &Toplevel) -> Id {
        top.geometry
            .as_ref()
            .and_then(|(output, _)| self.outputs.get(output))
            .map_or(0, |o| o.id)
    }

    fn describe(&self, id: Id) -> Option<WindowInfo> {
        let top = self.toplevels.get(&id)?;
        Some(WindowInfo {
            id,
            title: top.title.clone(),
            class: top.app_id.clone(),
            rect: self.absolute(top),
            monitor: self.monitor_of(top),
            minimized: top.minimized,
            maximized: top.maximized,
        })
    }

    fn monitors(&self) -> Vec<Monitor> {
        self.outputs
            .values()
            .map(|o| Monitor {
                id: o.id,
                rect: o.rect,
                work: o.rect,
                corner_radius: 0,
            })
            .collect()
    }

    /// Reports a window once it has a title, its state, and its geometry.
    fn announce(&mut self, id: Id) {
        let Some(info) = self.describe(id) else {
            return;
        };
        let Some(top) = self.toplevels.get_mut(&id) else {
            return;
        };
        if !top.announced && top.handle.is_some() {
            top.announced = true;
            top.rect = info.rect;
            if !info.minimized {
                self.events.push(RawEvent::Opened(info));
            }
        }
    }
}

pub(crate) struct Cosmic {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    manager: zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1,
    seat: wl_seat::WlSeat,
}

impl Cosmic {
    /// Connects to the compositor, or `None` where COSMIC's protocols are
    /// missing.
    pub(crate) fn connect() -> Option<Self> {
        let conn = Connection::connect_to_env().ok()?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
        let qh = queue.handle();
        let mut state = State::default();
        let _list: ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1 =
            globals.bind(&qh, 1..=1, ()).ok()?;
        state.info = Some(globals.bind(&qh, 2..=3, ()).ok()?);
        let manager = globals.bind(&qh, 1..=4, ()).ok()?;
        let seat = globals.bind(&qh, 1..=8, ()).ok()?;
        let outputs =
            globals.bind::<zxdg_output_manager_v1::ZxdgOutputManagerV1, _, _>(&qh, 1..=3, ());
        if let Ok(xdg) = outputs {
            for global in globals.contents().clone_list() {
                if global.interface == wl_output::WlOutput::interface().name {
                    let output: wl_output::WlOutput =
                        globals
                            .registry()
                            .bind(global.name, global.version.min(4), &qh, ());
                    let xdg_output = xdg.get_xdg_output(&output, &qh, ());
                    state.next += 1;
                    state.outputs.insert(
                        output.id(),
                        Output {
                            id: state.next,
                            ..Output::default()
                        },
                    );
                    state.xdg.insert(xdg_output.id(), output.id());
                }
            }
        }
        // The starting state is not news.
        queue.roundtrip(&mut state).ok()?;
        queue.roundtrip(&mut state).ok()?;
        state.events.clear();
        Some(Self {
            conn,
            queue,
            state,
            manager,
            seat,
        })
    }

    fn handle(&self, id: Id) -> Result<&Handle, String> {
        self.state
            .toplevels
            .get(&id)
            .and_then(|top| top.handle.as_ref())
            .ok_or_else(|| "no such window".into())
    }

    fn flush(&self) -> Result<(), String> {
        self.conn.flush().map_err(|e| e.to_string())
    }
}

impl Backend for Cosmic {
    fn snapshot(&mut self) -> Snapshot {
        let mut ids: Vec<Id> = self.state.toplevels.keys().copied().collect();
        ids.sort_unstable();
        Snapshot {
            capabilities: Capabilities {
                list: true,
                move_windows: false,
                focus: true,
                minimize: true,
                hotkeys: false,
                overlays: false,
                menus: false,
            },
            platform: "cosmic".into(),
            windows: ids
                .iter()
                .filter_map(|id| self.state.describe(*id))
                .collect(),
            monitors: self.state.monitors(),
            focused: self.state.focused,
        }
    }

    fn poll(&mut self) -> Vec<RawEvent> {
        let _ = self.conn.flush();
        if let Some(guard) = self.queue.prepare_read() {
            // Non-blocking: nothing to read is not an error.
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.state);
        std::mem::take(&mut self.state.events)
    }

    fn move_window(&mut self, _id: Id, _rect: Rect, _raise: bool) -> Result<(), String> {
        Err("COSMIC places windows itself".into())
    }

    fn focus(&mut self, id: Id) -> Result<(), String> {
        self.manager.activate(self.handle(id)?, &self.seat);
        self.flush()
    }

    fn minimize(&mut self, id: Id) -> Result<(), String> {
        self.manager.set_minimized(self.handle(id)?);
        self.flush()
    }

    fn restore(&mut self, id: Id) -> Result<(), String> {
        let handle = self.handle(id)?.clone();
        self.manager.unset_minimized(&handle);
        self.manager.unset_maximized(&handle);
        self.flush()
    }

    fn register_hotkey(&mut self, _key: u32, _hotkey: Hotkey) -> Result<(), String> {
        Err("hotkeys are not offered on COSMIC yet".into())
    }

    fn unregister_hotkey(&mut self, _key: u32) {}

    fn set_overlay(&mut self, _key: u32, _overlay: &Overlay) {}

    fn clear_overlay(&mut self, _key: u32) {}

    fn show_menu(&mut self, _key: u32, _items: &[MenuItem], _at: Point, _accent: &str) {}
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            state.next += 1;
            let id = state.next;
            let handle = state
                .info
                .as_ref()
                .map(|info| info.get_cosmic_toplevel(&toplevel, qh, ()));
            state.toplevels.insert(
                id,
                Toplevel {
                    foreign: Some(toplevel),
                    handle,
                    ..Toplevel::default()
                },
            );
        }
    }

    wayland_client::event_created_child!(State, ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (Foreign, ()),
    ]);
}

impl Dispatch<Foreign, ()> for State {
    fn event(
        state: &mut Self,
        foreign: &Foreign,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(id) = state
            .toplevels
            .iter()
            .find(|(_, top)| top.foreign.as_ref() == Some(foreign))
            .map(|(id, _)| *id)
        else {
            return;
        };
        match event {
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(top) = state.toplevels.get_mut(&id) {
                    top.title = title;
                }
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(top) = state.toplevels.get_mut(&id) {
                    top.app_id = app_id;
                }
            }
            ext_foreign_toplevel_handle_v1::Event::Done => state.announce(id),
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                if let Some(top) = state.toplevels.remove(&id) {
                    if let Some(handle) = top.handle {
                        handle.destroy();
                    }
                    if top.announced {
                        state.events.push(RawEvent::Closed(id));
                    }
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
        _: zcosmic_toplevel_info_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<Handle, ()> for State {
    fn event(
        state: &mut Self,
        handle: &Handle,
        event: zcosmic_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(id) = state
            .toplevels
            .iter()
            .find(|(_, top)| top.handle.as_ref() == Some(handle))
            .map(|(id, _)| *id)
        else {
            return;
        };
        match event {
            zcosmic_toplevel_handle_v1::Event::State { state: bytes } => {
                let flags: Vec<u32> = bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| u32::from_ne_bytes(*c))
                    .collect();
                let has = |flag: zcosmic_toplevel_handle_v1::State| flags.contains(&(flag as u32));
                let (maximized, minimized, activated) = (
                    has(zcosmic_toplevel_handle_v1::State::Maximized),
                    has(zcosmic_toplevel_handle_v1::State::Minimized),
                    has(zcosmic_toplevel_handle_v1::State::Activated),
                );
                let Some(top) = state.toplevels.get_mut(&id) else {
                    return;
                };
                let announced = top.announced;
                let was = (top.maximized, top.minimized, top.activated);
                top.maximized = maximized;
                top.minimized = minimized;
                top.activated = activated;
                if !announced {
                    return;
                }
                if minimized != was.1 {
                    if minimized {
                        state.events.push(RawEvent::Minimized(id));
                    } else if let Some(info) = state.describe(id) {
                        state.events.push(RawEvent::Opened(info));
                    }
                }
                if maximized != was.0 && !minimized {
                    state.events.push(RawEvent::Maximized(id, maximized));
                }
                if activated && !was.2 {
                    state.focused = Some(id);
                    state.events.push(RawEvent::Focused(id));
                }
            }
            zcosmic_toplevel_handle_v1::Event::Geometry {
                output,
                x,
                y,
                width,
                height,
            } => {
                let rect = Rect {
                    x,
                    y,
                    w: width,
                    h: height,
                };
                let Some(top) = state.toplevels.get_mut(&id) else {
                    return;
                };
                top.geometry = Some((output.id(), rect));
                let announced = top.announced;
                let absolute = state
                    .toplevels
                    .get(&id)
                    .map(|top| state.absolute(top))
                    .unwrap_or_default();
                if let Some(top) = state.toplevels.get_mut(&id) {
                    if announced && top.rect != absolute {
                        top.rect = absolute;
                        state.events.push(RawEvent::Moved(id, absolute));
                    }
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1,
        _: zcosmic_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_output::WlOutput, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_output::WlOutput,
        _: wl_output::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<zxdg_output_manager_v1::ZxdgOutputManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &zxdg_output_manager_v1::ZxdgOutputManagerV1,
        _: zxdg_output_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<zxdg_output_v1::ZxdgOutputV1, ()> for State {
    fn event(
        state: &mut Self,
        xdg_output: &zxdg_output_v1::ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(output) = state.xdg.get(&xdg_output.id()).cloned() else {
            return;
        };
        let Some(entry) = state.outputs.get_mut(&output) else {
            return;
        };
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => {
                entry.rect.x = x;
                entry.rect.y = y;
            }
            zxdg_output_v1::Event::LogicalSize { width, height } => {
                entry.rect.w = width;
                entry.rect.h = height;
            }
            zxdg_output_v1::Event::Done => {
                let monitors = state.monitors();
                state.events.push(RawEvent::MonitorsChanged(monitors));
            }
            _ => {}
        }
    }
}
