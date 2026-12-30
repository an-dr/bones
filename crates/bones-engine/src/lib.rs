//! The public library surface of bones: the one crate an embedder depends on.
//!
//! Everything reachable from here is intended for embedders; everything not
//! reachable is an implementation detail: the infrastructure and the modules
//! are private, so an application has exactly the access every other
//! application has.
//!
//! The surface is curated rather than a glob of every internal module. Adding
//! to it is a deliberate act, which is the point: what is re-exported here is
//! what the engine promises to keep working. The optional libraries and the
//! messages keep versions of their own, and nothing of theirs arrives here
//! unnamed except the whole of [`messages`].
//!
//! An enum that may gain variants in a minor version is `#[non_exhaustive]`:
//! a `match` on it needs a `_` arm.
//!
//! Presentation *backends* (`renderer`, `ui`, `web`) are composed through
//! builder methods on [`Kernel`] and are deliberately absent — `.window(...)`
//! brings the renderer, `.ui()` and `.web()` add the others, and an embedder
//! never names their types. The one exception is [`web::WryPresentation`], for
//! web panels on an engine that runs without a window.
//!
//! What an embedder *must* be able to name is here instead, because the
//! signatures of this crate's own API demand it: [`Error`] and [`Result`] for
//! what [`Kernel::build`] and [`Kernel::run`] return, [`bus::PlatformEvent`]
//! for the argument of the hook a custom module overrides, and
//! [`platform::Platform`] for the value [`BuiltKernel`] hands back. A facade
//! that returns types the caller cannot write down is not a boundary, so none
//! of these require adding `sdl3` or `wasmtime` to a consumer's manifest.
//!
//! # Writing a native module
//!
//! A native module is a plain type implementing two traits from [`bus`]. On the
//! bus it is indistinguishable from a WASM extension (ADR-011) — same topics,
//! same delivery rules — it simply runs natively and in-process.
//!
//! ```
//! use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};
//! use bones_engine::logging::Logger;
//! use bones_engine::Kernel;
//!
//! #[derive(Default)]
//! struct Clock {
//!     logger: Logger,
//!     ticks: u64,
//! }
//!
//! // Bus deliveries arrive here, for whatever `init` subscribed to.
//! impl Handler for Clock {
//!     fn handle(&mut self, _envelope: &Envelope) {
//!         self.ticks += 1;
//!     }
//! }
//!
//! impl Module for Clock {
//!     fn name(&self) -> &str {
//!         "clock"
//!     }
//!
//!     // Runs once at build time, in registration order: request
//!     // subscriptions and resolve services here.
//!     fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
//!         ctx.subscribe("core/tick");
//!         self.logger = ctx.get_service::<Logger>().cloned().ok_or("no logger")?;
//!         self.logger.info("clock", "ready");
//!         Ok(())
//!     }
//! }
//!
//! # fn compose() -> bones_engine::Result<()> {
//! let engine = Kernel::new().module(Clock::default()).build()?;
//! # let _ = engine;
//! # Ok(())
//! # }
//! ```
//!
//! `render`, `present`, `respond`, `shutdown`, and `filter_event` are the other
//! hooks, each defaulting to a no-op — a module overrides only what it needs.
//! [`platform`] has an example of the input hook.
//!
//! These examples are compiled by the test suite, which is deliberate: every
//! type above is named through `bones_engine`, so if one stops being reachable
//! here the documentation stops building rather than going quietly wrong.
#![cfg_attr(docsrs, feature(doc_cfg))]
// A public item with no documentation is an unfinished promise: this crate is
// what the engine commits to keeping working, so `cargo xtask test`'s clippy gate
// (`-D warnings`) turns any gap here into a build failure.
#![warn(missing_docs)]
// An enum that may gain variants is `#[non_exhaustive]`; a closed one says so with
// `#[expect(clippy::exhaustive_enums)]`.
#![warn(clippy::exhaustive_enums)]

// First, so the modules below see its macro.
#[cfg(all(test, feature = "presentation"))]
#[macro_use]
mod sdl_test;

mod infra;
mod kernel;
mod modules;
mod support;

#[cfg(feature = "build")]
pub mod build;

#[cfg(feature = "test")]
pub mod test;

/// Composition: build an engine, then run or step it.
pub use kernel::{BuiltKernel, Kernel};

/// What [`Kernel::build`] and [`Kernel::run`] fail with.
///
/// The engine's fallible surface is uniform: every failure — a missing
/// `.window(...)`, an invalid tick rate, a component that will not
/// instantiate — arrives as one of these, carrying a chain of causes rather
/// than an enum of variants the facade would have to keep in step with every
/// layer beneath it.
pub use anyhow::Error;

/// The result type the engine's fallible calls return, so an embedder can
/// write `fn start() -> bones_engine::Result<()>` without naming [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Lifecycle, from the kernel infrastructure: the frame loop is module-agnostic,
/// so it lives in `infra` and is surfaced here rather than defined here.
pub use crate::infra::runner::{read_tick_dt, Runner};

/// The extension host (ADR-040), present with the `wasm` feature.
///
/// The builder's extension methods — `extensions_dir`, `startup_extension`,
/// `extension_controller`, and the budgets — register it for you. Name it
/// directly only to compose it by hand with `.module(...)`.
#[cfg(feature = "wasm")]
pub mod wasm {
    pub use crate::modules::wasm::host::ExtensionTimeouts;
    pub use crate::modules::wasm::{Permissions, Wasm};
}

/// The Lua guest host (ADR-051): guests as folders of Luau source, with the
/// WASM host's contract, edited in any text editor and reloaded in place.
/// Compose it with `.module(...)`; its [`LuaControl`](lua::LuaControl)
/// reloads, enables, and reports guests from the application.
#[cfg(feature = "lua")]
pub mod lua {
    pub use crate::modules::lua::{
        GuestRecord, GuestState, LogLine, LuaControl, LuaHost, Permissions,
    };
}

/// The message bus, and the traits a native module implements to join it.
pub mod bus {
    pub use crate::infra::bus::{
        Bridge, BridgeContext, BridgeModule, BridgePersistence, BridgePublisher, BudgetLimits, Bus,
        DropCounters, Endpoint, EndpointBudget, Envelope, Handler, Module, ModuleContext,
        ModuleRegistration, Registry, Respond, SendError, ServiceRegistry, StateError,
    };

    /// The raw platform event a module's `filter_event` hook is offered, and
    /// the function that offers it to the modules topmost first (ADR-008).
    ///
    /// `run` calls `offer_event` itself; it is public so a caller driving
    /// [`Runner::step`](crate::Runner::step) can route input on exactly the
    /// same terms instead of reimplementing the layering rule.
    #[cfg(feature = "presentation")]
    pub use crate::infra::bus::{offer_event, PlatformEvent};
}

/// The OS window and its event source (Docs: Platform design).
///
/// Present because [`BuiltKernel::platform`](crate::BuiltKernel) hands one
/// back, not because an embedder is expected to build one: `.window(...)`
/// creates it, and a module that wants the window itself consumes the
/// [`WindowSurface`](platform::WindowSurface) service rather than reaching
/// through here.
///
/// # Claiming input before it reaches the scene
///
/// A module that draws something interactive overrides `filter_event` to take
/// the events landing on it. Modules are offered each event topmost-first —
/// reverse registration order, so whatever was composed last is asked first
/// (ADR-008, ADR-031) — and a claimed event never becomes an `input/*` message,
/// so the game underneath never sees it.
///
/// ```
/// use bones_engine::bus::{Envelope, Handler, Module, ModuleContext, PlatformEvent};
/// use bones_engine::platform::{Platform, WindowSurface};
///
/// struct Overlay {
///     grabbing: bool,
/// }
///
/// impl Handler for Overlay {
///     fn handle(&mut self, _envelope: &Envelope) {}
/// }
///
/// impl Module for Overlay {
///     fn name(&self) -> &str {
///         "overlay"
///     }
///
///     fn init(&mut self, _ctx: &mut ModuleContext) -> Result<(), String> {
///         Ok(())
///     }
///
///     fn filter_event(&mut self, event: &PlatformEvent) -> bool {
///         // Returning true claims the event. Return false for anything this
///         // module only wants to observe.
///         match event {
///             PlatformEvent::MouseButtonDown { .. } if self.grabbing => true,
///             _ => false,
///         }
///     }
/// }
///
/// // A replacement renderer consumes the window itself. It is named, not
/// // stored: `WindowSurface` is not `Send` while `Handler` is, so a module
/// // keeping the window across frames needs its own thread-affinity wrapper.
/// fn take_window(ctx: &mut ModuleContext) -> Option<WindowSurface> {
///     ctx.consume_service::<WindowSurface>()
/// }
///
/// // A custom driver, rather than calling `run`, needs to name this too.
/// fn is_headless(platform: &Option<Platform>) -> bool {
///     platform.is_none()
/// }
/// # let _ = (take_window as fn(&mut ModuleContext) -> Option<WindowSurface>, is_headless as fn(&Option<Platform>) -> bool);
/// ```
#[cfg(feature = "presentation")]
pub mod platform {
    pub use crate::infra::platform::{Platform, WindowSurface};
}

/// The `window-control` service (ADR-035): bring the window to the front
/// without owning it. A custom module reads it with `get_service`.
pub mod window_control {
    pub use crate::infra::window_control::WindowControl;
}

/// The `exit-request` service (ADR-040): ask the kernel to begin orderly
/// shutdown from any module. [`BuiltKernel::exit_requested`](crate::BuiltKernel)
/// is the same flag.
pub mod exit {
    pub use crate::infra::exit::ExitRequest;
}

/// The `frame-control` service (Docs: Native modules design): pause the simulation and
/// step it frame by frame. [`BuiltKernel::frame_control`](crate::BuiltKernel)
/// is the same control.
pub mod frame_control {
    pub use crate::infra::frame_control::FrameControl;
}

/// The `display-info` service (ADR-040): the display's fullscreen modes and
/// desktop resolution, queried once before any window hand-off.
pub mod display {
    pub use crate::infra::display::DisplayInfo;
}

/// Single instance per user (ADR-035): claim the application's `app_uid` in `main`, before the
/// engine opens a window, then pass the [`instance::Primary`] to
/// [`Kernel::single_instance`].
///
/// ```no_run
/// use std::time::Duration;
/// use bones_engine::instance::{claim, Claim, Handoff};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let handoff = Handoff {
///     args: std::env::args().skip(1).collect(),
///     cwd: std::env::current_dir()?,
/// };
/// match claim("myapp", handoff, Duration::from_secs(2))? {
///     Claim::HandedOff => return Ok(()),
///     Claim::Primary(primary) => bones_engine::Kernel::new().single_instance(primary).run()?,
/// }
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "instance")]
pub mod instance {
    pub use crate::modules::single_instance::{claim, Claim, Handoff, Primary};
}

/// The desktop's windows, monitors, global hotkeys, overlays, and popup
/// menus on `window-manager/*` (ADR-053): compose
/// [`WindowManager`](window_manager::WindowManager) with `.module(...)`,
/// before any guest host whose guests query it during their `init`, with
/// [`native_backend`](window_manager::native_backend) for this desktop.
#[cfg(feature = "window-manager")]
pub mod window_manager {
    pub use crate::modules::window_manager::{
        capture_hotkey, model, native_backend, Backend, Capture, Hotkey, Key, MenuItem, Modifiers,
        RawEvent, Trace, Unsupported, WindowManager,
    };
}

/// Letting the user's AI agents work with the application, by installing the
/// instructions it ships (ADR-069, ADR-071): compose [`AiModule`](ai::AiModule)
/// with `.module(...)`, and ask over `ai/request`.
#[cfg(feature = "ai")]
pub mod ai {
    pub use crate::modules::bridge_ai::*;
}

/// The application's tray icon (ADR-052): compose
/// [`Tray`](tray::Tray) with `.module(...)` after `.window(...)`, set its menu
/// over `tray/menu`, and read picks from `tray/selected`.
#[cfg(feature = "tray")]
pub mod tray {
    pub use crate::modules::tray::Tray;
}

/// Application deployment (ADR-068, ADR-071): `bones-engine-lib-deployment`,
/// whose `Installation` a startup step uses without a kernel, and the bridge
/// module that serves it over `deployment/*`.
#[cfg(feature = "deployment")]
pub mod deployment {
    pub use crate::modules::bridge_deployment::*;
}

/// What a guest may do, asked of the user: the capabilities a guest manifest
/// requests become the permissions its host enforces, and the settings it
/// declares become values the host hands it (ADR-089). A plain library with
/// no bus module; the composition root asks and decides.
#[cfg(feature = "consent")]
pub mod consent {
    pub use crate::infra::permissions::Permissions;
    pub use crate::support::consent::{
        nest, values, Capability, Consent, Kind, Manifest, PromptAnswer, Setting, Status,
    };
}

/// Starting programs and terminals from an application's native code: a
/// plain library with no bus module, because a guest that could start any
/// program would reach past the sandbox.
#[cfg(feature = "launch")]
pub mod launch {
    pub use crate::support::launch::{launch, open_terminal, resolve, Launched, Program};
}

/// Watching folders from an application's native code, with bursts of
/// changes debounced into one report per watch. A plain library with no bus
/// module.
#[cfg(feature = "watch")]
pub mod watch {
    pub use crate::support::watch::{Change, ChangeKind, WatchId, Watcher, DEFAULT_QUIET};
}

/// Web panels on an engine that runs without a window: opens a
/// window with the `web` endpoint on the engine's bus, and closes it again.
/// An application with a window of its own uses [`Kernel::web`] instead.
#[cfg(feature = "web")]
pub mod web {
    pub use crate::modules::web::WryPresentation;
}

/// The `os` module with a backend of your own, for a host that must not open
/// dialogs or a desktop the engine does not cover; compose it with
/// `.module(...)`. [`Kernel::os`] uses [`SystemOsBackend`](os::SystemOsBackend).
#[cfg(feature = "os")]
pub mod os {
    pub use crate::modules::os::{OsBackend, OsModule, SystemOsBackend};
}

/// The loopback devtools channel and its log history, for a composition
/// that builds the module itself; [`Kernel::devtools_from_env`] with
/// [`Kernel::devtools_redacting`] covers the rest.
#[cfg(feature = "devtools")]
pub mod devtools {
    pub use crate::modules::devtools::{Devtools, LogHistory};
}

/// The `draw-target` service (ADR-031): what a module owning a drawing
/// surface offers to a module that has pixels but no surface.
///
/// Re-exported because it is a contract between two *replaceable* modules —
/// an embedder substituting either side implements or consumes these, and
/// could not name them otherwise.
#[cfg(feature = "presentation")]
pub mod draw_target {
    pub use crate::infra::draw_target::{DrawTarget, DrawTargetService, UiMesh, UiVertex};
}

/// Widget interfaces (ADR-048): the native door into the ui module, and
/// what a custom widget kind is written against.
///
/// - `UiView` + `ViewModule` describe a native screen from state; compose
///   the module with `.module(ViewModule::new(name, view))` after `.ui()`.
/// - `Kind` adds a widget kind, registered with `Kernel::ui_kind`; draw it
///   with the re-exported `egui`, the version the ui module embeds.
/// - The tree itself is `messages::ui`.
#[cfg(feature = "presentation")]
pub mod ui {
    pub use crate::infra::ui_port::{Frame, Theme, UiPort, UiService, UiView, ViewModule};
    pub use crate::modules::ui::{egui, DrawContext, Event, Kind};
}

/// Structured logging, including the sink trait the kernel infrastructure resolves against
/// (ADR-012).
pub mod logging {
    pub use crate::infra::logging::{
        JsonSink, Level, LevelFilter, LogSink, Logger, RecordingSink, StdoutSink,
    };
}

/// The typed core messages and their payload codecs.
///
/// This is the ABI version line, not the engine's: `bones-engine-messages` moves only
/// when the guest contract changes, so its version is deliberately not the one
/// this crate carries. It is re-exported because a native module speaks the
/// same vocabulary a WASM guest does.
pub use bones_engine_messages as messages;

/// Sound effects and music, backed by kira.
#[cfg(feature = "audio")]
pub mod audio {
    pub use crate::modules::audio::Audio;
}

/// The game engine as one composition (ADR-059): the simulation and the
/// game parts an application picks, registered together with
/// `Kernel::game_engine`. Each part has a module here with its public types.
#[cfg(feature = "game-core")]
pub mod game_engine {
    pub use crate::modules::game_engine::GameEngine;

    /// The 2D simulation module: ECS, collision, tilemaps, sprite animation
    /// (ADR-019, ADR-022), and the component store and world queries it shares
    /// with native modules (ADR-061).
    pub mod core {
        pub use crate::modules::game_engine::components::{
            ColliderSnapshot, ComponentService, ComponentStore, QueryHit, QueryService, QueryShape,
            WorldQuery,
        };
        pub use crate::modules::game_engine::core::{
            load_collision_rects, BodyHandle, BodyKind, Collider, ColliderHandle, CollisionFilter,
            CollisionRect, GameCore, ParentLink, PhysicsBackend, PhysicsWorldKind, Rapier2dBackend,
            RetroBackend, SpriteAnimation, SpriteTint, SquareColor, Transform, WorldBody,
        };
    }

    /// Reusable behaviours — health, rewards, chasing, and melee —
    /// attached to game-core entities by configuration (ADR-057).
    /// Add it with `GameEngine::behaviours`.
    #[cfg(feature = "game-behaviours")]
    pub mod behaviours {
        pub use crate::modules::game_engine::behaviours::{
            next_waypoint, select_target, ActorConfig, Actors, Behaviour, BehaviourCtx,
            BehaviourFactory, BehaviourValidator, Behaviours, Chase, Contacts, Event, Flee, Melee,
            Obstacle, Patrol, Ranged, Shot, Swing, Target, VelocityProposal,
        };
    }

    /// Areas written as data — a Tiled map, placed entities with
    /// behaviours, and an optional Lua script behind the versioned area API
    /// (ADR-075). Add it with `GameEngine::areas`, and with `game-area-scripts` give it the Lua host's control.
    #[cfg(feature = "game-area")]
    pub mod area {
        pub use crate::modules::game_engine::area::{
            schema_json, sheet, AreaFile, AreaInfo, Areas, Body, CameraDef, Loader, MapDef, Out,
            Paths, Placement, Prefab, Scripts, SpriteDef, TilesetDef,
        };
    }

    /// Game screens as data: menus, HUDs, and dialogs shown over `game-ui/*`,
    /// laid out with flexbox, and drawn above the gfx scene. Add it with
    /// `GameEngine::ui`.
    #[cfg(feature = "game-ui")]
    pub mod ui {
        pub use crate::modules::game_engine::ui::{
            parse_document, record, schema_json, Align, AtlasImage, BoolOrBinding, Canvas, Color,
            Direction, Document, DrawCommand, Edges, Error, Frame, GameUi, ImageInfo, Input,
            Justify, Key, Kind, Length, Node, NumberOrBinding, Position, Record, Rect,
            SpriteSource, StateStyle, Style, TextAlign, Theme, Transition, Ui, Value, Widget,
            Widgets,
        };
    }

    /// Input actions: keys, gamepad buttons, and stick directions bound to
    /// named actions, with rebinding. Add it with `GameEngine::actions`.
    #[cfg(feature = "game-input")]
    pub mod input {
        pub use crate::modules::game_engine::input::{
            Action, Binding, Bindings, Device, Event, Input, InputActions, Mapper, Modifier,
            AXIS_THRESHOLD, DEAD_ZONE,
        };
    }

    /// The game's state stack: menu, play, pause, and what each pauses. Add it
    /// with `GameEngine::states`.
    #[cfg(feature = "game-states")]
    pub mod states {
        pub use crate::modules::game_engine::states::{Change, Stack, States};
    }

    /// Screen fades and world-space particle bursts. Add it with
    /// `GameEngine::effects`.
    #[cfg(feature = "game-effects")]
    pub mod effects {
        pub use crate::modules::game_engine::effects::{
            DrawList, Effect, EffectFactory, Effects, EffectsState, Rect,
        };
    }

    /// Looking into a running game: its entities, recent events, and an overlay.
    /// Add it with `GameEngine::inspector`.
    #[cfg(feature = "game-inspector")]
    pub mod inspector {
        pub use crate::modules::game_engine::inspector::Inspector;
    }
}

/// The engine's crate version, matching `Cargo.toml`.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
