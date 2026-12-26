//! Between the module's model and the `window-manager/*` messages.

use bones_engine_messages::window_manager as wm;

use crate::modules::window_manager::model::{
    Capabilities, Monitor, Point, Rect, Snapshot, WindowInfo,
};

pub(crate) fn rect(rect: wm::Rect) -> Rect {
    Rect {
        x: rect.x,
        y: rect.y,
        w: rect.w,
        h: rect.h,
    }
}

pub(crate) fn wire_rect(rect: Rect) -> wm::Rect {
    wm::Rect {
        x: rect.x,
        y: rect.y,
        w: rect.w,
        h: rect.h,
    }
}

pub(crate) fn point(point: wm::Point) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}

pub(crate) fn wire_point(point: Point) -> wm::Point {
    wm::Point {
        x: point.x,
        y: point.y,
    }
}

pub(crate) fn window(info: &WindowInfo) -> wm::Window<'_> {
    wm::Window {
        id: info.id,
        title: &info.title,
        class: &info.class,
        rect: wire_rect(info.rect),
        monitor: info.monitor,
        minimized: info.minimized,
        maximized: info.maximized,
    }
}

pub(crate) fn monitor(monitor: &Monitor) -> wm::Monitor {
    wm::Monitor {
        id: monitor.id,
        rect: wire_rect(monitor.rect),
        work: wire_rect(monitor.work),
        corner_radius: monitor.corner_radius,
    }
}

fn capabilities(c: Capabilities) -> wm::Capabilities {
    wm::Capabilities {
        list: c.list,
        move_windows: c.move_windows,
        focus: c.focus,
        minimize: c.minimize,
        hotkeys: c.hotkeys,
        overlays: c.overlays,
        menus: c.menus,
    }
}

pub(crate) fn snapshot(snapshot: &Snapshot) -> wm::Snapshot<'_> {
    wm::Snapshot {
        capabilities: capabilities(snapshot.capabilities),
        platform: &snapshot.platform,
        windows: snapshot.windows.iter().map(window).collect(),
        monitors: snapshot.monitors.iter().map(monitor).collect(),
        focused: snapshot.focused.unwrap_or(0),
    }
}
