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
        self.with_x11_gdk_window(|display, gdk_window, root_x, root_y| {
            gdk_window.begin_move_drag(1, root_x, root_y, 0);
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
