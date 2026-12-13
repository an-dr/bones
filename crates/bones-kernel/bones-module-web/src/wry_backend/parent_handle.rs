use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};
use sdl3::video::Window;

/// Shared owner of the SDL parent window used by wry child views.
pub(super) struct ParentHandle {
    window: Window,
}

impl ParentHandle {
    pub(super) fn new(window: &Window) -> Self {
        Self {
            window: window.clone(),
        }
    }

    pub(super) fn pixel_size(&self) -> (u32, u32) {
        self.window.size_in_pixels()
    }

    pub(super) fn minimize(&mut self) {
        self.window.minimize();
    }

    pub(super) fn toggle_maximize(&mut self) {
        if self.window.is_maximized() {
            self.window.restore();
        } else {
            self.window.maximize();
        }
    }

    pub(super) fn close(&self) {
        let mut event: sdl3::sys::events::SDL_Event = unsafe { std::mem::zeroed() };
        event.r#type = sdl3::sys::events::SDL_EventType::QUIT.0;
        unsafe {
            sdl3::sys::events::SDL_PushEvent(&mut event);
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn start_drag(&self) {
        self.send_nc_lbuttondown(2); // HTCAPTION
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    pub(super) fn start_drag(&self) {
        // Not `GdkWindow::begin_move_drag`: GTK 3's X11 backend returns early
        // from it for foreign windows (it checks WINDOW_IS_TOPLEVEL, while
        // begin_resize_drag accepts WINDOW_IS_TOPLEVEL_OR_FOREIGN), and the
        // SDL parent is a foreign window. Send the EWMH request ourselves,
        // as GDK does internally for a resize.
        self.with_x11_gdk_window(|display, gdk_window, root_x, root_y| {
            send_net_wm_moveresize(display, gdk_window, root_x, root_y, NET_WM_MOVERESIZE_MOVE);
        });
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    pub(super) fn start_drag(&self) {}

    #[cfg(target_os = "windows")]
    pub(super) fn start_resize(&self, edge: &str, on_resize: &mut dyn FnMut()) {
        let hit = match edge {
            "w" => 10,  // HTLEFT
            "e" => 11,  // HTRIGHT
            "n" => 12,  // HTTOP
            "nw" => 13, // HTTOPLEFT
            "ne" => 14, // HTTOPRIGHT
            "s" => 15,  // HTBOTTOM
            "sw" => 16, // HTBOTTOMLEFT
            "se" => 17, // HTBOTTOMRIGHT
            _ => return,
        };
        unsafe extern "C" fn resize_watch(
            userdata: *mut std::ffi::c_void,
            event: *mut sdl3::sys::events::SDL_Event,
        ) -> bool {
            if !event.is_null() && !userdata.is_null() {
                let kind = unsafe { (*event).r#type };
                if kind == sdl3::sys::events::SDL_EventType::WINDOW_PIXEL_SIZE_CHANGED.0
                    || kind == sdl3::sys::events::SDL_EventType::WINDOW_RESIZED.0
                {
                    let cb = unsafe { &mut *(userdata as *mut &mut dyn FnMut()) };
                    cb();
                }
            }
            true
        }
        let mut cb_ref: &mut dyn FnMut() = on_resize;
        let userdata = (&mut cb_ref as *mut &mut dyn FnMut()).cast::<std::ffi::c_void>();
        unsafe {
            sdl3::sys::events::SDL_AddEventWatch(Some(resize_watch), userdata);
        }
        self.send_nc_lbuttondown(hit);
        unsafe {
            sdl3::sys::events::SDL_RemoveEventWatch(Some(resize_watch), userdata);
        }
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    pub(super) fn start_resize(&self, edge: &str, _on_resize: &mut dyn FnMut()) {
        let Some(gdk_edge) = gdk_resize_edge(edge) else {
            return;
        };
        self.with_x11_gdk_window(|display, gdk_window, root_x, root_y| {
            gdk_window.begin_resize_drag(gdk_edge, 1, root_x, root_y, 0);
            display.flush();
        });
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    pub(super) fn start_resize(&self, _edge: &str, _on_resize: &mut dyn FnMut()) {}

    /// Sets the X11 background of the window and of its direct children,
    /// the X windows wry creates for each webview, to `rgb`.
    ///
    /// The X server clears a window's newly exposed area to its background
    /// the moment the window grows, well before WebKit repaints at the new
    /// size; wry creates its windows with a black background, which is what
    /// showed during a resize.
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    pub(super) fn set_background(&self, (r, g, b): (u8, u8, u8)) {
        use gtk::glib::translate::ToGlibPtr;
        use std::ffi::{c_uint, c_ulong};
        use xlib::*;

        self.with_x11_gdk_window(|display, gdk_window, _, _| {
            let pixel = (c_ulong::from(r) << 16) | (c_ulong::from(g) << 8) | c_ulong::from(b);
            // SAFETY: `display` is a live GdkX11Display and `gdk_window` an
            // X11 window on it; XQueryTree's child list is freed with XFree.
            unsafe {
                let xdisplay = gdk_x11_display_get_xdisplay(display.to_glib_none().0);
                let parent = gdk_x11_window_get_xid(gdk_window.to_glib_none().0);
                XSetWindowBackground(xdisplay, parent, pixel);
                let (mut root, mut tree_parent) = (0, 0);
                let mut children: *mut c_ulong = std::ptr::null_mut();
                let mut count: c_uint = 0;
                if XQueryTree(
                    xdisplay,
                    parent,
                    &mut root,
                    &mut tree_parent,
                    &mut children,
                    &mut count,
                ) != 0
                    && !children.is_null()
                {
                    for child in std::slice::from_raw_parts(children, count as usize) {
                        XSetWindowBackground(xdisplay, *child, pixel);
                    }
                    XFree(children.cast());
                }
            }
            display.flush();
        });
    }

    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    pub(super) fn set_background(&self, _rgb: (u8, u8, u8)) {}

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    fn with_x11_gdk_window(&self, f: impl FnOnce(&gtk::gdk::Display, &gtk::gdk::Window, i32, i32)) {
        use gtk::gdk::prelude::{DeviceExt, SeatExt};
        use gtk::glib::translate::{FromGlibPtrFull, ToGlibPtr};
        use raw_window_handle::RawWindowHandle;

        let Ok(handle) = self.window.window_handle() else {
            return;
        };
        let xid: std::ffi::c_ulong = match handle.as_raw() {
            RawWindowHandle::Xlib(xlib) => xlib.window,
            RawWindowHandle::Xcb(xcb) => std::ffi::c_ulong::from(xcb.window.get()),
            _ => return,
        };
        let Some(display) = gtk::gdk::Display::default() else {
            return;
        };
        let Some(pointer) = display.default_seat().and_then(|seat| seat.pointer()) else {
            return;
        };
        let (_, root_x, root_y) = pointer.position();

        unsafe extern "C" {
            fn gdk_x11_window_foreign_new_for_display(
                display: *mut gtk::gdk::ffi::GdkDisplay,
                window: std::ffi::c_ulong,
            ) -> *mut gtk::gdk::ffi::GdkWindow;
        }
        // SAFETY: `init_gtk` ensures `display` is a live `GdkX11Display` on the
        // GTK thread, and `gdk_x11_window_foreign_new_for_display` returns a
        // full-transfer nullable wrapper around the existing X11 window.
        let raw_window =
            unsafe { gdk_x11_window_foreign_new_for_display(display.to_glib_none().0, xid) };
        if raw_window.is_null() {
            return;
        }
        let gdk_window = unsafe { gtk::gdk::Window::from_glib_full(raw_window) };
        f(&display, &gdk_window, root_x, root_y);
    }

    #[cfg(target_os = "windows")]
    fn send_nc_lbuttondown(&self, hit_test: usize) {
        use raw_window_handle::RawWindowHandle;
        if let Ok(handle) = self.window.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                const WM_NCLBUTTONDOWN: u32 = 0x00A1;
                unsafe extern "system" {
                    fn ReleaseCapture() -> i32;
                    fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
                }
                unsafe {
                    ReleaseCapture();
                    SendMessageW(win32.hwnd.get(), WM_NCLBUTTONDOWN, hit_test, 0);
                }
            }
        }
    }
}

/// `_NET_WM_MOVERESIZE` direction that starts an interactive move (EWMH).
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub(super) const NET_WM_MOVERESIZE_MOVE: std::ffi::c_long = 8;

/// Asks the window manager to start an interactive move or resize of
/// `gdk_window`, driven by the left button at root position `(root_x, root_y)`.
///
/// Mirrors GDK's internal `wmspec_moveresize`: release the pointer grab the
/// webview holds from the button press, then send the EWMH client message to
/// the root window.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn send_net_wm_moveresize(
    display: &gtk::gdk::Display,
    gdk_window: &gtk::gdk::Window,
    root_x: i32,
    root_y: i32,
    direction: std::ffi::c_long,
) {
    use gtk::gdk::prelude::SeatExt;
    use gtk::glib::translate::ToGlibPtr;
    use std::ffi::{c_int, c_long};
    use xlib::*;
    const CLIENT_MESSAGE: c_int = 33;
    const SUBSTRUCTURE_NOTIFY_MASK: c_long = 1 << 19;
    const SUBSTRUCTURE_REDIRECT_MASK: c_long = 1 << 20;
    const SOURCE_APPLICATION: c_long = 1;

    if let Some(seat) = display.default_seat() {
        seat.ungrab();
    }
    // SAFETY: `display` is a live GdkX11Display and `gdk_window` an X11
    // window on it (see `with_x11_gdk_window`); the event is a fully
    // initialised, union-sized ClientMessage, as XSendEvent requires.
    unsafe {
        let xdisplay = gdk_x11_display_get_xdisplay(display.to_glib_none().0);
        let xid = gdk_x11_window_get_xid(gdk_window.to_glib_none().0);
        let mut event = XClientMessageEvent {
            kind: CLIENT_MESSAGE,
            serial: 0,
            send_event: 1,
            display: xdisplay,
            window: xid,
            message_type: XInternAtom(xdisplay, c"_NET_WM_MOVERESIZE".as_ptr(), 0),
            format: 32,
            data: [
                c_long::from(root_x),
                c_long::from(root_y),
                direction,
                1, // Button1
                SOURCE_APPLICATION,
            ],
            _pad: [0; 12],
        };
        XSendEvent(
            xdisplay,
            XDefaultRootWindow(xdisplay),
            0,
            SUBSTRUCTURE_REDIRECT_MASK | SUBSTRUCTURE_NOTIFY_MASK,
            &mut event,
        );
    }
    display.flush();
}

/// The few GDK-X11 and Xlib entry points the frameless window needs.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
mod xlib {
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};

    /// Xlib's `XClientMessageEvent`, padded to the size of the `XEvent` union.
    #[repr(C)]
    pub(super) struct XClientMessageEvent {
        pub(super) kind: c_int,
        pub(super) serial: c_ulong,
        pub(super) send_event: c_int,
        pub(super) display: *mut c_void,
        pub(super) window: c_ulong,
        pub(super) message_type: c_ulong,
        pub(super) format: c_int,
        pub(super) data: [c_long; 5],
        pub(super) _pad: [c_long; 12],
    }

    unsafe extern "C" {
        pub(super) fn gdk_x11_display_get_xdisplay(
            display: *mut gtk::gdk::ffi::GdkDisplay,
        ) -> *mut c_void;
        pub(super) fn gdk_x11_window_get_xid(window: *mut gtk::gdk::ffi::GdkWindow) -> c_ulong;
    }

    // libX11 is already loaded through GDK; name it so the linker resolves
    // the Xlib symbols directly.
    #[link(name = "X11")]
    unsafe extern "C" {
        pub(super) fn XDefaultRootWindow(display: *mut c_void) -> c_ulong;
        pub(super) fn XInternAtom(
            display: *mut c_void,
            name: *const c_char,
            only_if_exists: c_int,
        ) -> c_ulong;
        pub(super) fn XSendEvent(
            display: *mut c_void,
            window: c_ulong,
            propagate: c_int,
            mask: c_long,
            event: *mut XClientMessageEvent,
        ) -> c_int;
        pub(super) fn XSetWindowBackground(
            display: *mut c_void,
            window: c_ulong,
            pixel: c_ulong,
        ) -> c_int;
        pub(super) fn XQueryTree(
            display: *mut c_void,
            window: c_ulong,
            root: *mut c_ulong,
            parent: *mut c_ulong,
            children: *mut *mut c_ulong,
            count: *mut c_uint,
        ) -> c_int;
        pub(super) fn XFree(data: *mut c_void) -> c_int;
    }
}

impl HasWindowHandle for ParentHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.window.window_handle()
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub(super) fn gdk_resize_edge(edge: &str) -> Option<gtk::gdk::WindowEdge> {
    match edge {
        "nw" => Some(gtk::gdk::WindowEdge::NorthWest),
        "n" => Some(gtk::gdk::WindowEdge::North),
        "ne" => Some(gtk::gdk::WindowEdge::NorthEast),
        "w" => Some(gtk::gdk::WindowEdge::West),
        "e" => Some(gtk::gdk::WindowEdge::East),
        "sw" => Some(gtk::gdk::WindowEdge::SouthWest),
        "s" => Some(gtk::gdk::WindowEdge::South),
        "se" => Some(gtk::gdk::WindowEdge::SouthEast),
        _ => None,
    }
}
