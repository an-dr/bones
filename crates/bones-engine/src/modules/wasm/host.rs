//! Extension host (Docs: Structure): loads one WASM component against the
//! contract (`wit/extension.wit`) and calls its exports. Registers as an ordinary
//! bus endpoint: modules and extensions are indistinguishable
//! on the bus. Topic subscriptions (including `core/tick`) are opt-in,
//! requested by the extension itself via the `subscribe` import, in `init`
//! or later (Docs: Messaging design).

mod contract_version;
mod diagnostics;
mod extension_timeouts;

use crate::infra::exit::ExitRequest;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use diagnostics::Diagnostics;
pub use extension_timeouts::ExtensionTimeouts;

use crate::infra::bus::{
    Bus, Endpoint, EndpointBudget, Envelope, Handler, Registry, Subscriptions,
};
use crate::infra::logging::Logger;
use crate::infra::permissions::{Call, Permissions};
use crate::modules::wasm::contract::bones::extension::host_api::{
    DisplayMode, Host as HostApiImports, Level, SendError,
};
use crate::modules::wasm::contract::Extension;
use bones_engine_messages::tick::Tick;
use bones_engine_messages::{DecodeMessage, Message};
use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Config, Engine, Store};

/// How often the background thread `new_engine` spawns advances the shared
/// epoch counter every loaded extension's calls are budgeted against.
pub const EPOCH_TICK_INTERVAL: Duration = Duration::from_millis(5);

fn map_send_error(err: crate::infra::bus::SendError) -> SendError {
    match err {
        crate::infra::bus::SendError::UnknownEndpoint => SendError::UnknownEndpoint,
        crate::infra::bus::SendError::Cycle => SendError::Cycle,
    }
}

/// The only `Engine` configuration `Host` works with — component model
/// support is not optional here, so this avoids a caller forgetting it.
/// Epoch interruption (ADR-007's time budget) needs a ticker advancing the
/// shared epoch counter for `Store::set_epoch_deadline` to mean anything in
/// wall-clock terms; runs for the engine's lifetime, no shutdown needed for
/// a process-lifetime `Engine`.
pub fn new_engine() -> wasmtime::Result<Engine> {
    let mut config = Config::new();
    config.wasm_component_model(true).epoch_interruption(true);
    enable_compilation_cache(&mut config);
    let engine = Engine::new(&config)?;
    let ticker = engine.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(EPOCH_TICK_INTERVAL);
        ticker.increment_epoch();
    });
    Ok(engine)
}

pub use crate::infra::display::DisplayInfo;

/// Reuses compiled code across runs, keyed by the component's own bytes.
///
/// - Without it every launch runs Cranelift over the whole component again.
///   For a small extension that is unnoticeable; for a large one it is most of
///   the startup, and it is repeated identically every single time.
/// - Wasmtime owns the invalidation, so a rebuilt component or a different
///   engine version simply misses and recompiles. There is no stale-artifact
///   failure mode to guard against.
/// - Best effort: a read-only or unwritable cache directory is a slower start,
///   never a failed one, so a failure here is deliberately ignored.
fn enable_compilation_cache(config: &mut Config) {
    if let Ok(cache) = wasmtime::Cache::from_file(None) {
        config.cache(Some(cache));
    }
}

/// Names a missed load deadline as the cause, with its fix.
///
/// - What: wasmtime reports the epoch interrupt as a trap at whatever host
///   call the guest was in, such as `subscribe`, which reads as a bug there.
/// - Why: a slow machine or a large component needs a longer deadline, and
///   the log must say so rather than send the reader into the guest.
fn name_load_timeout(error: wasmtime::Error, load: Duration) -> wasmtime::Error {
    match error.downcast_ref::<wasmtime::Trap>() {
        Some(wasmtime::Trap::Interrupt) => error.context(format!(
            "instantiate and init took longer than the extension load timeout of {} ms; \
             raise it with Kernel::extension_load_timeout",
            load.as_millis()
        )),
        _ => error,
    }
}

/// Converts a wall-clock budget into the epoch ticks
/// `Store::set_epoch_deadline` counts.
///
/// - Rounds up, so a budget shorter than one tick still buys one.
/// - Saturates instead of wrapping, so an enormous budget reads as "no
///   practical limit" rather than a tiny one.
fn timeout_ticks(timeout: Duration) -> u64 {
    let interval = EPOCH_TICK_INTERVAL.as_millis().max(1);
    let ticks = timeout.as_millis().div_ceil(interval);
    u64::try_from(ticks).unwrap_or(u64::MAX).max(1)
}

fn read_tick_dt(envelope: &Envelope) -> Option<f32> {
    if envelope.topic != Tick::TOPIC {
        return None;
    }
    Tick::decode(&envelope.payload).ok().map(|tick| tick.dt)
}

// `State` and `Host` stay in one file rather than splitting further: `State`
// is purely `Host`'s internal store data (implements the WIT imports and
// `WasiView` only for `Host`'s own use), never meaningful on its own.
struct State {
    name: String,
    logger: Logger,
    bus: Bus,
    registry: Registry,
    wasi: wasmtime_wasi::WasiCtx,
    table: wasmtime_wasi::ResourceTable,
    requested_topics: Vec<String>,
    /// Attached once the extension is registered on the bus, so `subscribe`
    /// calls during `on_tick` or `on_message` take effect immediately.
    subscriptions: Option<Subscriptions>,
    budget: EndpointBudget,
    /// Shared with whoever runs the engine's own loop (`the kernel's `Kernel::run``)
    /// — set here, read there. Not `Host`'s to act on: closing the app is
    /// the run loop's job, this only signals the request.
    exit_requested: ExitRequest,
    display_info: DisplayInfo,
    diagnostics: Diagnostics,
    /// What the application granted this extension.
    permissions: Permissions,
}

impl State {
    /// Whether the application granted `call`; a refusal is logged.
    fn may(&mut self, call: Call<'_>) -> bool {
        match self.permissions.check(&self.name, call) {
            Ok(()) => true,
            Err(refusal) => {
                self.diagnostics
                    .report_refused(&self.logger, &self.name, refusal);
                false
            }
        }
    }

    fn attach(&mut self, endpoint: &Endpoint) {
        let subscriptions = endpoint.subscriptions();
        for topic in self.requested_topics.drain(..) {
            subscriptions.add(topic);
        }
        self.subscriptions = Some(subscriptions);
    }
}

impl HostApiImports for State {
    fn log(&mut self, level: Level, message: String) {
        let category = self.name.as_str();
        match level {
            Level::Debug => self.logger.debug(category, &message),
            Level::Info => self.logger.info(category, &message),
            Level::Warn => self.logger.warn(category, &message),
            Level::Error => self.logger.error(category, &message),
        }
    }

    fn name(&mut self) -> String {
        self.name.clone()
    }

    fn subscribe(&mut self, topic: String) {
        if !self.may(Call::Subscribe(&topic)) {
            return;
        }
        self.diagnostics
            .check_subscribe(&self.logger, &self.name, &topic);
        if let Some(subscriptions) = &self.subscriptions {
            subscriptions.add(topic);
        } else {
            self.requested_topics.push(topic);
        }
    }

    fn publish(&mut self, topic: String, payload: Vec<u8>) {
        if !self.may(Call::Publish(&topic)) {
            return;
        }
        if !self.budget.accept_publish() {
            return;
        }
        self.diagnostics
            .check_publish(&self.logger, &self.bus, &self.name, &topic, &payload);
        self.bus.publish(Envelope {
            topic,
            sender: self.name.clone(),
            payload,
        });
    }

    fn send(&mut self, endpoint: String, payload: Vec<u8>) -> Result<Vec<u8>, SendError> {
        if !self.may(Call::Send(&endpoint)) {
            // As if the endpoint did not exist: the log tells the developer,
            // and the extension learns nothing (ADR-081).
            return Err(SendError::UnknownEndpoint);
        }
        self.registry
            .call(&self.name, &endpoint, &payload)
            .map_err(map_send_error)
    }

    fn request_exit(&mut self) {
        if self.may(Call::Exit) {
            self.exit_requested.request();
        }
    }

    fn list_display_modes(&mut self) -> Vec<DisplayMode> {
        self.display_info
            .modes
            .iter()
            .map(|&(width, height)| DisplayMode { width, height })
            .collect()
    }

    fn native_display_mode(&mut self) -> Option<DisplayMode> {
        self.display_info
            .native
            .map(|(width, height)| DisplayMode { width, height })
    }
}

// wasm32-wasip2 components always import some WASI Preview 2 interfaces
// (poll, clocks, ...) via Rust's std runtime, even with no direct WASI use
// in the guest — deny-by-default context, no filesystem/network/stdio.
impl wasmtime_wasi::WasiView for State {
    fn ctx(&mut self) -> wasmtime_wasi::WasiCtxView<'_> {
        wasmtime_wasi::WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

pub struct Host {
    // wasmtime's ResourceTable (needed for the WASI plumbing above) holds
    // `Box<dyn Any + Send>`, not `Sync` — the Mutex is what makes `Host`
    // satisfy `Handler: Send + Sync`, not extra serialization (the bus
    // already serializes per-endpoint calls, ADR-013).
    store: Mutex<Store<State>>,
    bindings: Extension,
    /// Applied before every guest call after `init`, which got `load`.
    call_timeout: Duration,
    /// Set once a call traps or exceeds its time budget (ADR-007) and never
    /// cleared — a faulted `Host` is done; quarantining it (dropping this
    /// instance, releasing its registrations) is whoever holds it's job,
    /// not this flag's.
    faulted: AtomicBool,
}

impl Host {
    /// Loads `wasm_path`, links the `log`/`name`/`subscribe`/`publish`/`send`/
    /// `request-exit`/`list-display-modes`/`native-display-mode` imports,
    /// and calls `init` once — under the budget for loading, so a hanging
    /// `init` faults instead of blocking `load` forever.
    /// `name` is this extension's bus endpoint id — the `sender` on
    /// envelopes it publishes and the name `send` (ADR-010) reaches it by;
    /// `bus` is what `publish` reaches, `registry` is what `send` reaches,
    /// `exit_requested` is what `request-exit` sets (the caller's own clone
    /// is how it later reads that request), `display_info` backs the two
    /// display-mode query imports, and `budget` rejects guest publish floods.
    /// `timeouts` carries the wall-clock budgets for loading and for every
    /// call after it; overrunning either traps.
    #[allow(clippy::too_many_arguments)]
    pub fn load(
        engine: &Engine,
        wasm_path: &str,
        name: &str,
        bus: Bus,
        registry: Registry,
        logger: Logger,
        exit_requested: ExitRequest,
        display_info: DisplayInfo,
        budget: EndpointBudget,
        timeouts: ExtensionTimeouts,
        permissions: Permissions,
    ) -> wasmtime::Result<Self> {
        let component = Component::from_file(engine, wasm_path)?;
        contract_version::check(engine, &component)?;
        let mut linker = Linker::new(engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;
        Extension::add_to_linker::<_, HasSelf<_>>(&mut linker, |state: &mut State| state)?;

        let mut store = Store::new(
            engine,
            State {
                name: name.to_string(),
                logger,
                bus,
                registry,
                wasi: wasmtime_wasi::WasiCtxBuilder::new().build(),
                table: wasmtime_wasi::ResourceTable::new(),
                requested_topics: Vec::new(),
                subscriptions: None,
                budget,
                exit_requested,
                display_info,
                diagnostics: Diagnostics::new(),
                permissions,
            },
        );
        // Epoch interruption traps immediately on any check once enabled
        // (Config::epoch_interruption) until a deadline is set — must be
        // set before instantiate, which can itself run guest code.
        store.set_epoch_deadline(timeout_ticks(timeouts.load));
        let bindings = Extension::instantiate(&mut store, &component, &linker)
            .map_err(|error| name_load_timeout(error, timeouts.load))?;
        bindings
            .bones_extension_extension_api()
            .call_init(&mut store)
            .map_err(|error| name_load_timeout(error, timeouts.load))?;

        Ok(Self {
            store: Mutex::new(store),
            bindings,
            call_timeout: timeouts.call,
            faulted: AtomicBool::new(false),
        })
    }

    /// Connects to the bus `Endpoint` after registration so `subscribe` calls
    /// made during `on_tick` or `on_message` subscribe immediately.
    pub fn attach_endpoint(&mut self, endpoint: &Endpoint) {
        self.store.get_mut().unwrap().data_mut().attach(endpoint);
    }

    /// Topics the extension asked for via `subscribe` during `init`.
    /// Drains the list; meant to be read once, right after `load`, by whoever
    /// registers this `Host` on the bus.
    pub fn requested_topics(&mut self) -> Vec<String> {
        std::mem::take(&mut self.store.get_mut().unwrap().data_mut().requested_topics)
    }

    /// Calls the extension's final cleanup hook under the normal call budget.
    ///
    /// A trap faults the instance but does not decide whether its owner may
    /// still release registrations and drop it.
    pub fn shutdown(&mut self) -> wasmtime::Result<()> {
        if self.is_faulted() {
            return Err(wasmtime::Error::msg(
                "cannot call shutdown on a faulted extension",
            ));
        }
        let store = self.store.get_mut().unwrap();
        store.set_epoch_deadline(timeout_ticks(self.call_timeout));
        match self
            .bindings
            .bones_extension_extension_api()
            .call_shutdown(&mut *store)
        {
            Ok(()) => Ok(()),
            Err(err) => {
                let state = store.data();
                state.logger.error(
                    "host",
                    &format!("'{}' trapped in shutdown: {err}", state.name),
                );
                self.faulted.store(true, Ordering::Relaxed);
                Err(err)
            }
        }
    }

    /// Whether a call has ever trapped or exceeded its time budget
    /// (ADR-007). Sticky — checked before every later call so a faulted
    /// extension is never called into again.
    pub fn is_faulted(&self) -> bool {
        self.faulted.load(Ordering::Relaxed)
    }

    /// Answers a direct `send` targeting this extension (ADR-010,
    /// `crate::infra::bus::Respond`): calls `on-message` with an empty topic — direct
    /// messages have none (Docs: Messaging design) — and returns its reply. Same
    /// timeout/fault handling as `Handler::handle`: a no-op once faulted,
    /// and a hang here faults the extension the same way a hang in
    /// `on-tick`/`on-message` would.
    pub fn respond(&mut self, sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        if self.is_faulted() {
            return None;
        }
        let store = self.store.get_mut().unwrap();
        store.set_epoch_deadline(timeout_ticks(self.call_timeout));
        match self
            .bindings
            .bones_extension_extension_api()
            .call_on_message(&mut *store, "", sender, payload)
        {
            Ok(reply) => reply,
            Err(err) => {
                let state = store.data();
                state.logger.error(
                    "host",
                    &format!(
                        "'{}' trapped in on-message answering a send from '{sender}': {err}",
                        state.name
                    ),
                );
                self.faulted.store(true, Ordering::Relaxed);
                None
            }
        }
    }
}

impl Handler for Host {
    /// `&mut self` already gives exclusive access (the bus never calls a
    /// handler concurrently, ADR-013), so the inner `Mutex` never contends.
    /// A no-op once faulted — quarantine (dropping/unregistering this
    /// instance) is the caller's job, not this method's; until that
    /// happens, silently ignoring further deliveries is the safe default.
    /// Any reply `on-message` returns is ignored here too — pub/sub
    /// delivery has nowhere to send it back to; only a direct `send`
    /// (`respond`) reads it.
    fn handle(&mut self, envelope: &Envelope) {
        if self.is_faulted() {
            return;
        }
        let store = self.store.get_mut().unwrap();
        store.set_epoch_deadline(timeout_ticks(self.call_timeout));
        let result = match read_tick_dt(envelope) {
            Some(dt) => self
                .bindings
                .bones_extension_extension_api()
                .call_on_tick(&mut *store, dt)
                .map(|()| None),
            None => self
                .bindings
                .bones_extension_extension_api()
                .call_on_message(
                    &mut *store,
                    &envelope.topic,
                    &envelope.sender,
                    &envelope.payload,
                ),
        };
        if let Err(err) = result {
            let call = match envelope.topic == Tick::TOPIC {
                true => "on-tick".to_string(),
                false => format!("on-message for '{}'", envelope.topic),
            };
            let state = store.data();
            state.logger.error(
                "host",
                &format!("'{}' trapped in {call}: {err}", state.name),
            );
            self.faulted.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests;
