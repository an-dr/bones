//! The SDL calls, kept in one place. Everything here runs on the thread that
//! initialised SDL, which is the thread every module hook runs on.

use std::ffi::{c_void, CString};
use std::ptr;
use std::sync::mpsc::Sender;

use bones_engine_messages::tray::{Item, ItemKind};
use sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32;
use sdl3::sys::surface::{SDL_CreateSurfaceFrom, SDL_DestroySurface};
use sdl3::sys::tray::*;

use crate::modules::tray::icon::Icon;

/// One entry's callback data: where to report the pick, and what to say.
struct Pick {
    picks: Sender<String>,
    id: String,
}

unsafe extern "C" fn on_pick(userdata: *mut c_void, _entry: *mut SDL_TrayEntry) {
    // SAFETY: `userdata` is a `Pick` that `SdlTray` keeps alive until it has
    // removed the entry pointing at it.
    let pick = unsafe { &*(userdata as *const Pick) };
    let _ = pick.picks.send(pick.id.clone());
}

/// A live SDL tray and the callback data its entries point at.
pub(crate) struct SdlTray {
    tray: *mut SDL_Tray,
    menu: *mut SDL_TrayMenu,
    picks: Sender<String>,
    // Boxed: SDL holds each `Pick`'s address, which must not move when the
    // list grows.
    #[allow(clippy::vec_box)]
    entries: Vec<Box<Pick>>,
}

impl SdlTray {
    pub fn create(icon: &mut Icon, tooltip: &str, picks: Sender<String>) -> Result<Self, String> {
        let tooltip = CString::new(tooltip).map_err(|e| e.to_string())?;
        // SAFETY: the surface borrows `icon.rgba` for the call only; SDL turns
        // it into the platform's own icon before `SDL_CreateTray` returns.
        let tray = unsafe {
            let surface = SDL_CreateSurfaceFrom(
                icon.width as i32,
                icon.height as i32,
                SDL_PIXELFORMAT_RGBA32,
                icon.rgba.as_mut_ptr() as *mut c_void,
                (icon.width * 4) as i32,
            );
            let tray = SDL_CreateTray(surface, tooltip.as_ptr());
            if !surface.is_null() {
                SDL_DestroySurface(surface);
            }
            tray
        };
        if tray.is_null() {
            return Err(sdl3::get_error().to_string());
        }
        // SAFETY: `tray` is live, and a new tray has no menu yet.
        let menu = unsafe { SDL_CreateTrayMenu(tray) };
        if menu.is_null() {
            let error = sdl3::get_error().to_string();
            // SAFETY: `tray` is live and owned here.
            unsafe { SDL_DestroyTray(tray) };
            return Err(error);
        }
        Ok(Self {
            tray,
            menu,
            picks,
            entries: Vec::new(),
        })
    }

    pub fn set_tooltip(&self, tooltip: &str) {
        if let Ok(tooltip) = CString::new(tooltip) {
            // SAFETY: `self.tray` is live until `drop`; SDL copies the text.
            unsafe { SDL_SetTrayTooltip(self.tray, tooltip.as_ptr()) };
        }
    }

    /// Replaces every entry with `items`, in order.
    pub fn set_items(&mut self, items: &[Item<'_>]) {
        self.clear();
        let mut position = 0;
        for item in items {
            let inserted = match item.kind {
                // SAFETY: `self.menu` is live; a null label makes a separator.
                ItemKind::Separator => unsafe {
                    !SDL_InsertTrayEntryAt(self.menu, position, ptr::null(), SDL_TRAYENTRY_BUTTON)
                        .is_null()
                },
                // A kind this engine does not know is still an entry to pick.
                _ => self.insert(position, item),
            };
            if inserted {
                position += 1;
            }
        }
    }

    fn insert(&mut self, position: i32, item: &Item<'_>) -> bool {
        let Ok(label) = CString::new(item.label) else {
            return false;
        };
        let mut flags = match item.kind {
            ItemKind::Check if item.checked => SDL_TRAYENTRY_CHECKBOX | SDL_TRAYENTRY_CHECKED,
            ItemKind::Check => SDL_TRAYENTRY_CHECKBOX,
            _ => SDL_TRAYENTRY_BUTTON,
        };
        if !item.enabled {
            flags |= SDL_TRAYENTRY_DISABLED;
        }
        // SAFETY: `self.menu` is live; SDL copies the label.
        let entry = unsafe { SDL_InsertTrayEntryAt(self.menu, position, label.as_ptr(), flags) };
        if entry.is_null() {
            return false;
        }
        let pick = Box::new(Pick {
            picks: self.picks.clone(),
            id: item.id.to_string(),
        });
        // SAFETY: the `Pick` stays in `self.entries` until `clear` has removed
        // this entry, so the pointer outlives every callback.
        unsafe {
            SDL_SetTrayEntryCallback(entry, Some(on_pick), &*pick as *const Pick as *mut c_void)
        };
        self.entries.push(pick);
        true
    }

    fn clear(&mut self) {
        // SAFETY: `self.menu` is live. The array SDL returns is valid only
        // until the menu changes, so the entries are copied out first.
        unsafe {
            let mut count = 0;
            let list = SDL_GetTrayEntries(self.menu, &mut count);
            let entries: Vec<*mut SDL_TrayEntry> = if list.is_null() {
                Vec::new()
            } else {
                (0..count.max(0) as usize)
                    .map(|i| *list.add(i) as *mut SDL_TrayEntry)
                    .collect()
            };
            for entry in entries {
                SDL_RemoveTrayEntry(entry);
            }
        }
        self.entries.clear();
    }
}

impl Drop for SdlTray {
    fn drop(&mut self) {
        // SAFETY: destroying the tray destroys its menu and entries, after
        // which no callback can reach `self.entries`.
        unsafe { SDL_DestroyTray(self.tray) };
    }
}

/// Hides the window SDL knows as `id`, if it still exists.
pub(crate) fn hide_window(id: u32) {
    use sdl3::sys::video::{SDL_GetWindowFromID, SDL_HideWindow, SDL_WindowID};
    // SAFETY: the handle is used only if SDL still knows the id, on the
    // thread SDL's video subsystem was initialised on.
    unsafe {
        let window = SDL_GetWindowFromID(SDL_WindowID(id));
        if !window.is_null() {
            SDL_HideWindow(window);
        }
    }
}

/// Hides every window the application has: the engine opens one.
pub(crate) fn hide_all_windows() {
    use sdl3::sys::stdinc::SDL_free;
    use sdl3::sys::video::{SDL_GetWindows, SDL_HideWindow};
    // SAFETY: the list is SDL's and freed here after use, on the thread
    // SDL's video subsystem was initialised on.
    unsafe {
        let mut count = 0;
        let list = SDL_GetWindows(&mut count);
        if list.is_null() {
            return;
        }
        for i in 0..count.max(0) as usize {
            SDL_HideWindow(*list.add(i));
        }
        SDL_free(list as *mut core::ffi::c_void);
    }
}
