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

    #[cfg(not(target_os = "windows"))]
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

    #[cfg(not(target_os = "windows"))]
    pub(super) fn start_resize(&self, _edge: &str, _on_resize: &mut dyn FnMut()) {}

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
