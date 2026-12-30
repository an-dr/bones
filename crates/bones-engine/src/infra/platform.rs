//! Platform layer (Docs: Platform design): the only component touching the OS.
//! Opens one SDL window, publishes keyboard, mouse, and gamepad events onto
//! `input/*`, except those a module takes first through `poll_events_with`.

use std::collections::HashMap;

use crate::infra::bus::{Bus, Envelope};
use bones_engine_messages::input::{
    GamepadAxis, GamepadButtonDown, GamepadButtonUp, GamepadConnected, GamepadDisconnected,
    KeyDown, KeyUp, MouseDown, MouseMove, MouseUp, MouseWheel,
};
use bones_engine_messages::{EncodeMessage, Message};

/// The value registered under the `window-surface` service: the OS window
/// itself, handed to whichever module claims it (Docs: Native modules design).
///
/// An alias rather than a wrapper, for the reason
/// [`PlatformEvent`](crate::infra::bus::PlatformEvent) is one: a module consuming
/// this service must name the exact type the provider registered, and it
/// should be able to do that through the engine's public surface instead of
/// depending on `sdl3` at a matching version.
pub type WindowSurface = sdl3::video::Window;

/// The OS window, its events, and the gamepads.
pub struct Platform {
    sdl: sdl3::Sdl,
    // `Option` so the window can be handed to a renderer later (`take_window`)
    // — event polling only needs the `Sdl` context, not this value itself.
    window: Option<sdl3::video::Window>,
    window_id: u32,
    text_input_active: bool,
    events: sdl3::EventPump,
    // Input a tool gives in the user's place, read beside `events`.
    input: crate::infra::window_input::WindowInput,
    quit_requested: bool,
    gamepad_subsystem: sdl3::GamepadSubsystem,
    // A gamepad only generates axis/button events while its `Gamepad`
    // handle stays open (`SDL_OpenGamepad`) — closed automatically (`Drop`)
    // when removed here on `ControllerDeviceRemoved`.
    gamepads: HashMap<u32, sdl3::gamepad::Gamepad>,
    // Queried once here (the window's own display, before any hand-off) —
    // deduped/sorted unique (width, height) pairs from every fullscreen-
    // capable mode SDL reports (`SDL_GetFullscreenDisplayModes`, genuinely
    // cross-platform), collapsing the refresh-rate/pixel-density variants
    // a single resolution usually has several of. Empty if the query
    // itself failed (e.g. no display attached), not an error - a caller
    // building a resolution picker can always fall back to its own known
    // default instead.
    display_modes: Vec<(u32, u32)>,
    // The desktop's own current resolution (`SDL_GetDesktopDisplayMode`),
    // same query-time and failure-is-`None` caveats as `display_modes`.
    native_display_mode: Option<(u32, u32)>,
}

impl Platform {
    /// Opens a centred, resizable window.
    pub fn new(title: &str, width: u32, height: u32) -> Result<Self, String> {
        Self::new_with_options(title, width, height, false)
    }

    /// Opens a window as [`Platform::new`] does, without a frame when
    /// `borderless`.
    pub fn new_with_options(
        title: &str,
        width: u32,
        height: u32,
        borderless: bool,
    ) -> Result<Self, String> {
        let sdl = sdl3::init().map_err(|e| e.to_string())?;
        let video = sdl.video().map_err(|e| e.to_string())?;
        let mut builder = video.window(title, width, height);
        builder.position_centered().resizable();
        if borderless {
            builder.borderless();
        }
        let window = builder.build().map_err(|e| e.to_string())?;
        let window_id = window.id();
        let events = sdl.event_pump().map_err(|e| e.to_string())?;
        let gamepad_subsystem = sdl.gamepad().map_err(|e| e.to_string())?;

        let display = window.get_display().ok();
        let mut display_modes: Vec<(u32, u32)> = display
            .as_ref()
            .and_then(|display| display.get_fullscreen_modes().ok())
            .map(|modes| {
                modes
                    .iter()
                    .map(|mode| (mode.w as u32, mode.h as u32))
                    .collect()
            })
            .unwrap_or_default();
        display_modes.sort_unstable();
        display_modes.dedup();
        let native_display_mode = display
            .as_ref()
            .and_then(|display| display.get_mode().ok())
            .map(|mode| (mode.w as u32, mode.h as u32));

        Ok(Self {
            sdl,
            window: Some(window),
            window_id,
            text_input_active: false,
            events,
            input: Default::default(),
            quit_requested: false,
            gamepad_subsystem,
            gamepads: HashMap::new(),
            display_modes,
            native_display_mode,
        })
    }

    /// Enables or disables SDL text input (and OS IME / on-screen keyboards)
    /// for the window, calling SDL only when `active` changes.
    pub fn set_text_input(&mut self, active: bool) {
        if self.text_input_active == active {
            return;
        }
        self.text_input_active = active;
        use sdl3::sys::keyboard::{SDL_StartTextInput, SDL_StopTextInput};
        use sdl3::sys::video::{SDL_GetWindowFromID, SDL_WindowID};
        // SAFETY: called on the frame thread that owns SDL video, and checked
        // for null in case the window has already been destroyed.
        unsafe {
            let window = SDL_GetWindowFromID(SDL_WindowID(self.window_id));
            if !window.is_null() {
                if active {
                    SDL_StartTextInput(window);
                } else {
                    SDL_StopTextInput(window);
                }
            }
        }
    }

    /// Floors how small the window can be resized, in addition to whatever
    /// size it opened at (`new`'s `width`/`height`). No-op if the window was
    /// already handed away via `take_window`.
    pub fn set_min_size(&mut self, width: u32, height: u32) -> Result<(), String> {
        match &mut self.window {
            Some(window) => window
                .set_minimum_size(width, height)
                .map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }

    /// Every fullscreen-capable resolution the window's own display
    /// reports, deduped and ascending — see this struct's own field doc
    /// comment. Empty, not an error, if the query failed.
    pub fn display_modes(&self) -> &[(u32, u32)] {
        &self.display_modes
    }

    /// The desktop's own current resolution, `None` if the query failed.
    pub fn native_display_mode(&self) -> Option<(u32, u32)> {
        self.native_display_mode
    }

    /// Hands the window over (e.g. to a renderer needing it for a `Canvas`).
    /// `None` if already taken. Keyboard input keeps working either way —
    /// `poll_events` only needs the `Sdl` context, never this value.
    pub fn take_window(&mut self) -> Option<sdl3::video::Window> {
        self.window.take()
    }

    /// Provides the window as the `window-surface` service
    /// (Docs: Native modules design, ADR-017), for whichever module's `init`
    /// ends up consuming it — a no-op if already taken. The only place that ever
    /// provides a `Window`, so a duplicate-provide error here would mean a
    /// logic bug in `Kernel::build`, not a normal runtime condition.
    ///
    /// Provides `window-control` beside it (ADR-035): a module that only
    /// needs to bring the window forward reads that instead, so it never
    /// competes with the renderer for the window itself.
    pub fn provide_window(&mut self, services: &mut crate::infra::bus::ServiceRegistry) {
        if let Some(window) = self.take_window() {
            services
                .provide(window_control(window.id()))
                .expect("window-control provided twice");
            services
                .provide(window)
                .expect("window-surface provided twice");
        }
    }

    /// Sets the id every window reports to the desktop, the Wayland app id and
    /// the X11 window class, through SDL's hint. Called before the window
    /// exists, since SDL reads it then.
    pub fn set_app_id(id: &str) {
        sdl3::hint::set("SDL_APP_ID", id);
    }

    /// Makes SDL open its window through X11 rather than Wayland, without
    /// touching the process environment.
    ///
    /// - Web panels embed GTK's X11 child views, which only an X11 window can
    ///   parent; SDL 3 prefers Wayland where a session offers it.
    /// - An SDL hint at override priority outranks a `SDL_VIDEO_DRIVER` the
    ///   user exported, and leaves that variable as it was, so every program
    ///   the application starts inherits the user's own value.
    /// - Must run before [`Platform::new`]. A no-op where X11 is not how
    ///   GTK is reached.
    pub fn select_x11_video_driver() {
        #[cfg(any(
            target_os = "linux",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd"
        ))]
        sdl3::hint::set_with_priority("SDL_VIDEO_DRIVER", "x11", &sdl3::hint::Hint::Override);
    }

    /// Makes SDL draw its window into memory rather than on a display, for
    /// tests and screenshots on a machine with no display at all.
    ///
    /// - Selected through an SDL hint at override priority, like
    ///   [`Platform::select_x11_video_driver`], so the process environment
    ///   is untouched.
    /// - The hint is process-wide: every window SDL opens afterwards in this
    ///   process is offscreen too.
    /// - Must run before [`Platform::new`]. `renderer/capture` reads the
    ///   frame back as on any window.
    pub fn select_offscreen_video_driver() {
        sdl3::hint::set_with_priority("SDL_VIDEO_DRIVER", "offscreen", &sdl3::hint::Hint::Override);
    }

    /// Takes back an unclaimed `window-surface` service (nothing consumed
    /// it — e.g. `.window(...)` with `.without_renderer()` and no module
    /// wanting it) so it stays open for the rest of the run, instead of
    /// being dropped — and closed — with the registry it briefly lived in.
    pub fn reclaim_window(&mut self, services: &mut crate::infra::bus::ServiceRegistry) {
        if let Some(window) = services.consume::<sdl3::video::Window>() {
            self.window = Some(window);
        }
    }

    /// Publishes an `input/*` envelope for every pending keyboard event, and
    /// records a window-close request for `quit_requested` to report.
    /// Only enqueues (`Bus::publish`) — the caller decides when to dispatch.
    pub fn poll_events(&mut self, bus: &Bus, sender: &str) {
        self.poll_events_with(bus, sender, |_| false);
    }

    /// Same as `poll_events`, but offers every non-`Quit` raw event to
    /// `consumed` first (ADR-008: top layer consumes) — a higher layer
    /// (e.g. the ui module's egui context) that claims an event by
    /// returning `true` stops it from ever reaching `input/*`. `Quit` is a
    /// session-lifecycle signal, not layered input, so it always bypasses
    /// `consumed`.
    pub fn poll_events_with(
        &mut self,
        bus: &Bus,
        sender: &str,
        mut consumed: impl FnMut(&sdl3::event::Event) -> bool,
    ) {
        let given = self.input.take();
        for event in self.events.poll_iter().chain(given) {
            if matches!(event, sdl3::event::Event::Quit { .. }) {
                self.quit_requested = true;
                continue;
            }
            // Connection lifecycle, not layered input (ADR-008) — a UI
            // layer consuming a keypress shouldn't be able to hide a
            // gamepad connecting/disconnecting from a game, so this
            // bypasses `consumed` the same way `Quit` does. Also owns
            // opening/closing the `Gamepad` handle that axis/button events
            // depend on, so it can't be handled by the stateless
            // `translate_event` below.
            match &event {
                sdl3::event::Event::ControllerDeviceAdded { which, .. } => {
                    // The public `sdl3::joystick::JoystickId` is a type
                    // alias, not a constructible newtype, and the crate
                    // exposes no `From<u32>` for it — this reaches through
                    // the crate's own `pub extern crate ... as sys`
                    // re-export to build one, rather than patching sdl3.
                    // Silently drops a device this fails to open (no
                    // logger available in Platform to report it to).
                    if let Ok(gamepad) = self
                        .gamepad_subsystem
                        .open(sdl3::sys::joystick::SDL_JoystickID(*which))
                    {
                        self.gamepads.insert(*which, gamepad);
                        bus.publish_message(sender, &GamepadConnected { id: *which });
                    }
                    continue;
                }
                sdl3::event::Event::ControllerDeviceRemoved { which, .. } => {
                    self.gamepads.remove(which);
                    bus.publish_message(sender, &GamepadDisconnected { id: *which });
                    continue;
                }
                _ => {}
            }
            if consumed(&event) {
                continue;
            }
            if let Some(envelope) = translate_event(&event, sender) {
                bus.publish(envelope);
            }
        }
    }

    /// The queue whose input arrives as if the OS had delivered it.
    pub fn window_input(&self) -> crate::infra::window_input::WindowInput {
        self.input.clone()
    }

    /// Whether the OS asked to close the window (e.g. the close button)
    /// since this `Platform` was created. Sticky — once true, stays true;
    /// the runner begins the orderly shutdown sequence instead of polling
    /// another frame.
    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// Injects a synthetic event into SDL's own queue, as if the OS had
    /// delivered it — for tests/tooling that simulate input without a real
    /// keypress. The next `poll_events` picks it up like any other event.
    /// For `KeyDown`/`KeyUp`, `scancode` must be `Some(..)` — SDL's own
    /// conversion needs it even though `translate_event` never reads it.
    pub fn inject_event(&self, event: sdl3::event::Event) -> Result<(), String> {
        self.sdl
            .event()
            .map_err(|e| e.to_string())?
            .push_event(event)
            .map_err(|e| e.to_string())
    }
}

/// The `window-control` service for the window SDL knows as `id`.
///
/// Looked up by id on every call rather than holding the window: the
/// renderer may have consumed the window by then, and a stale id simply
/// finds nothing.
fn window_control(id: u32) -> crate::infra::window_control::WindowControl {
    crate::infra::window_control::WindowControl::new(move || {
        use sdl3::sys::video::{
            SDL_GetWindowFromID, SDL_RaiseWindow, SDL_RestoreWindow, SDL_ShowWindow, SDL_WindowID,
        };
        // SAFETY: the handle is used only if SDL still knows the id, and
        // `WindowControl` documents that calls come from the frame thread,
        // which is the thread SDL's video subsystem was initialised on.
        unsafe {
            let window = SDL_GetWindowFromID(SDL_WindowID(id));
            if window.is_null() {
                return Err(format!("no window with id {id}"));
            }
            // A hidden window, such as one closed to the tray, comes back first.
            SDL_ShowWindow(window);
            SDL_RestoreWindow(window);
            if SDL_RaiseWindow(window) {
                Ok(())
            } else {
                Err(sdl3::get_error().to_string())
            }
        }
    })
}

fn translate_event(event: &sdl3::event::Event, sender: &str) -> Option<Envelope> {
    let (topic, payload) = match event {
        sdl3::event::Event::KeyDown {
            keycode: Some(key), ..
        } => {
            let key = key.to_string();
            (KeyDown::TOPIC, KeyDown { key: &key }.encode())
        }
        sdl3::event::Event::KeyUp {
            keycode: Some(key), ..
        } => {
            let key = key.to_string();
            (KeyUp::TOPIC, KeyUp { key: &key }.encode())
        }
        sdl3::event::Event::TextInput { text, .. } => (
            bones_engine_messages::input::Text::TOPIC,
            bones_engine_messages::input::Text { text }.encode(),
        ),
        sdl3::event::Event::MouseMotion {
            x, y, xrel, yrel, ..
        } => (
            MouseMove::TOPIC,
            MouseMove {
                x: *x,
                y: *y,
                dx: *xrel,
                dy: *yrel,
            }
            .encode(),
        ),
        sdl3::event::Event::MouseButtonDown {
            mouse_btn, x, y, ..
        } => (
            MouseDown::TOPIC,
            MouseDown {
                button: *mouse_btn as u8,
                x: *x,
                y: *y,
            }
            .encode(),
        ),
        sdl3::event::Event::MouseButtonUp {
            mouse_btn, x, y, ..
        } => (
            MouseUp::TOPIC,
            MouseUp {
                button: *mouse_btn as u8,
                x: *x,
                y: *y,
            }
            .encode(),
        ),
        sdl3::event::Event::MouseWheel {
            x, y, direction, ..
        } => {
            // Normalize "flipped" (natural scrolling) so `input/mouse-wheel`
            // always has the same sign convention regardless of the OS
            // setting that produced it.
            let flip = matches!(direction, sdl3::mouse::MouseWheelDirection::Flipped);
            let (x, y) = if flip { (-x, -y) } else { (*x, *y) };
            (MouseWheel::TOPIC, MouseWheel { x, y }.encode())
        }
        sdl3::event::Event::ControllerAxisMotion {
            which, axis, value, ..
        } => {
            let axis = format!("{axis:?}");
            // SDL's raw range is roughly i16::MIN..=i16::MAX (sticks) or
            // 0..=i16::MAX (triggers); normalize against MAX and clamp so
            // the negative extreme (MIN < -MAX) never exceeds -1.0.
            let value = (*value as f32 / i16::MAX as f32).clamp(-1.0, 1.0);
            (
                GamepadAxis::TOPIC,
                GamepadAxis {
                    id: *which,
                    axis: &axis,
                    value,
                }
                .encode(),
            )
        }
        sdl3::event::Event::ControllerButtonDown { which, button, .. } => {
            let button = format!("{button:?}");
            (
                GamepadButtonDown::TOPIC,
                GamepadButtonDown {
                    id: *which,
                    button: &button,
                }
                .encode(),
            )
        }
        sdl3::event::Event::ControllerButtonUp { which, button, .. } => {
            let button = format!("{button:?}");
            (
                GamepadButtonUp::TOPIC,
                GamepadButtonUp {
                    id: *which,
                    button: &button,
                }
                .encode(),
            )
        }
        _ => return None,
    };
    Some(Envelope {
        topic: topic.to_string(),
        sender: sender.to_string(),
        payload,
    })
}

#[cfg(test)]
mod tests;
