use std::sync::mpsc::{channel, Receiver};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use crate::infra::logging::Logger;
use bones_engine_messages::tray::{Menu, Selected, ENDPOINT};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};
use send_wrapper::SendWrapper;

use crate::modules::tray::icon::Icon;
use crate::modules::tray::sdl_tray::SdlTray;

/// The tray icon module. Compose it with `.module(Tray::new(...))` after
/// `.window(...)`: SDL creates the tray, so a headless engine has none.
///
/// - Subscribes to `tray/menu` and shows the latest menu.
/// - Publishes `tray/selected` when the user picks an entry.
/// - With [`Tray::close_to_tray`], closing the window hides it; with
///   [`Tray::start_hidden`], the window opens hidden. Both apply only when the
///   icon exists, so a desktop without a tray never loses the window. The
///   `window-control` service shows it again, and `exit-request` quits.
/// - Where the desktop has no tray, logs one warning and does nothing.
pub struct Tray {
    logger: Logger,
    icon_png: Vec<u8>,
    tooltip: String,
    bus: Option<Bus>,
    picks: Option<Receiver<String>>,
    /// `None` until `init`, and when the desktop refused a tray.
    tray: Option<SendWrapper<SdlTray>>,
    /// The latest menu, applied in `before_tick` on the main thread.
    pending: Option<Vec<u8>>,
    close_to_tray: bool,
    /// Still to hide the window once, for `start_hidden`.
    hide_at_start: bool,
}

impl Tray {
    /// A tray showing `icon_png`, a PNG of any size the platform scales, with
    /// `tooltip` until the first `tray/menu` sets another.
    pub fn new(logger: Logger, icon_png: impl Into<Vec<u8>>, tooltip: impl Into<String>) -> Self {
        Self {
            logger,
            icon_png: icon_png.into(),
            tooltip: tooltip.into(),
            bus: None,
            picks: None,
            tray: None,
            pending: None,
            close_to_tray: false,
            hide_at_start: false,
        }
    }

    /// Closing the window hides it instead of quitting, for an application
    /// that keeps running in the tray. A quit the session asks for, such as
    /// logging out, still quits.
    pub fn close_to_tray(mut self, close_to_tray: bool) -> Self {
        self.close_to_tray = close_to_tray;
        self
    }

    /// Opens the window hidden, as for an application started with the
    /// session to sit in the tray.
    pub fn start_hidden(mut self, hidden: bool) -> Self {
        self.hide_at_start = hidden;
        self
    }

    fn has_icon(&self) -> bool {
        self.tray.is_some()
    }

    fn apply(&mut self, payload: &[u8]) {
        let Some(tray) = self.tray.as_mut() else {
            return;
        };
        match Menu::decode(payload) {
            Ok(menu) => {
                tray.set_tooltip(menu.tooltip);
                tray.set_items(&menu.items);
            }
            Err(error) => self.logger.warn(
                ENDPOINT,
                &format!("ignored a malformed tray/menu: {error:?}"),
            ),
        }
    }
}

impl Handler for Tray {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == Menu::TOPIC {
            self.pending = Some(envelope.payload.clone());
        }
    }
}

impl Module for Tray {
    fn name(&self) -> &str {
        ENDPOINT
    }

    fn init(&mut self, context: &mut ModuleContext) -> Result<(), String> {
        self.bus = context.get_service::<Bus>().cloned();
        if self.bus.is_none() {
            return Err("no Bus service available".into());
        }
        context.subscribe(Menu::TOPIC);
        let (sender, receiver) = channel();
        self.picks = Some(receiver);
        let created = Icon::from_png(&self.icon_png)
            .and_then(|mut icon| SdlTray::create(&mut icon, &self.tooltip, sender));
        match created {
            Ok(tray) => {
                self.tray = Some(SendWrapper::new(tray));
                if self.close_to_tray {
                    // Otherwise SDL turns closing the last window into a quit.
                    sdl3::hint::set("SDL_QUIT_ON_LAST_WINDOW_CLOSE", "0");
                }
            }
            Err(error) => self
                .logger
                .warn(ENDPOINT, &format!("no tray icon on this desktop: {error}")),
        }
        Ok(())
    }

    fn filter_event(&mut self, event: &crate::infra::bus::PlatformEvent) -> bool {
        use sdl3::event::{Event, WindowEvent};
        let Event::Window {
            win_event: WindowEvent::CloseRequested,
            window_id,
            ..
        } = event
        else {
            return false;
        };
        if !(self.close_to_tray && self.has_icon()) {
            return false;
        }
        crate::modules::tray::sdl_tray::hide_window(*window_id);
        true
    }

    fn before_tick(&mut self) {
        if std::mem::take(&mut self.hide_at_start) && self.has_icon() {
            crate::modules::tray::sdl_tray::hide_all_windows();
        }
        if let Some(payload) = self.pending.take() {
            self.apply(&payload);
        }
        let (Some(bus), Some(picks)) = (&self.bus, &self.picks) else {
            return;
        };
        while let Ok(id) = picks.try_recv() {
            bus.publish(Envelope {
                topic: Selected::TOPIC.into(),
                sender: ENDPOINT.into(),
                correlation: None,
                payload: Selected { id: &id }.encode(),
            });
        }
    }

    fn shutdown(&mut self) {
        // Removed while SDL still runs, on the thread that made it.
        self.tray = None;
    }
}
