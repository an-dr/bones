use bones_engine_messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_engine_messages::{EncodeMessage, Message};

use crate::infra::bus::{Bus, Envelope, Handler, Registry};

use super::{Module, ModuleContext};

/// Publishes envelopes locked to a bridge module's [`BridgeModule::CAPABILITY`]
/// sender and [`BridgeModule::RESULT_TOPIC`] topic.
#[derive(Clone)]
pub struct BridgePublisher {
    bus: Bus,
    capability: &'static str,
    result_topic: &'static str,
}

impl BridgePublisher {
    /// Publishes one result payload on the bridge's declared result topic.
    pub fn publish(&self, correlation: Option<u64>, payload: Vec<u8>) {
        self.bus.publish(Envelope {
            topic: self.result_topic.into(),
            sender: self.capability.into(),
            correlation,
            payload,
        });
    }
}

/// Narrow persistence handle for a [`BridgeModule`], scoped to its own
/// [`BridgeModule::CAPABILITY`] endpoint (with optional read-only fallback to
/// former endpoint names for state migration).
#[derive(Clone)]
pub struct BridgePersistence {
    bus: Bus,
    registry: Option<Registry>,
    capability: &'static str,
}

impl BridgePersistence {
    /// Reads the saved bytes for this bridge's capability, falling back to
    /// `legacy_endpoints` in order when no state exists under the current name.
    pub fn load(&self, legacy_endpoints: &[&str]) -> Option<Vec<u8>> {
        let registry = self.registry.as_ref()?;
        std::iter::once(self.capability)
            .chain(legacy_endpoints.iter().copied())
            .find_map(|endpoint| {
                registry
                    .call(endpoint, PERSISTENCE, &[])
                    .ok()
                    .filter(|bytes| !bytes.is_empty())
            })
    }

    /// Saves `bytes` under this bridge's capability endpoint.
    pub fn save(&self, bytes: &[u8]) {
        self.bus.publish(Envelope {
            topic: Save::TOPIC.into(),
            sender: self.capability.into(),
            correlation: None,
            payload: Save { bytes }.encode(),
        });
    }
}

/// Initialization context for a [`BridgeModule`]: exposes only a fixed-topic
/// [`BridgePublisher`] and capability-scoped [`BridgePersistence`].
///
/// Unlike [`ModuleContext`], it offers no raw [`Bus`], no [`Registry`], no
/// subscription API, and no service registration, so a bridge module can only
/// serve its own capability topic.
pub struct BridgeContext {
    publisher: BridgePublisher,
    persistence: BridgePersistence,
}

impl BridgeContext {
    /// Cloneable publisher locked to [`BridgeModule::CAPABILITY`] and
    /// [`BridgeModule::RESULT_TOPIC`].
    pub fn publisher(&self) -> &BridgePublisher {
        &self.publisher
    }

    /// Capability-scoped persistence handle for loading and saving state.
    pub fn persistence(&self) -> &BridgePersistence {
        &self.persistence
    }
}

/// A thin connector bridging an optional `bones-engine-lib-*` library onto the
/// kernel bus (ADR-071).
///
/// - **No extra domain logic**: all domain behaviour lives in the library; a
///   bridge module owns only message translation, off-thread execution and
///   queueing, and the guest trust boundary.
/// - **1:1 capability naming**: [`Self::CAPABILITY`] is the bus endpoint name,
///   and [`Self::REQUEST_TOPIC`] / [`Self::RESULT_TOPIC`] live under
///   `<capability>/*`.
/// - **Sealed engine hooks**: wrapped in [`Bridge`], a bridge module cannot
///   intercept platform input, draw, hook frame ticks, register services,
///   subscribe to arbitrary topics, or answer direct sends.
pub trait BridgeModule: Send {
    /// The 1:1 capability and bus endpoint name (for example `"ai"` or
    /// `"deployment"`).
    const CAPABILITY: &'static str;

    /// The core request topic this bridge handles (for example `"ai/request"`).
    const REQUEST_TOPIC: &'static str;

    /// The core result topic this bridge publishes on (for example
    /// `"ai/result"`).
    const RESULT_TOPIC: &'static str;

    /// Called once at kernel build time with the scoped [`BridgeContext`].
    fn init(&mut self, ctx: BridgeContext) -> Result<(), String>;

    /// Handles one message arriving on [`Self::REQUEST_TOPIC`].
    fn handle_request(&mut self, sender: &str, payload: &[u8]);

    /// Optional one-time hook called on the first frame after all kernel
    /// infrastructure (including `persistence`) is registered.
    fn on_first_frame(&mut self) {}

    /// Called once during orderly shutdown.
    fn shutdown(&mut self) {}
}

/// Adapts a [`BridgeModule`] into a kernel [`Module`] while sealing all
/// non-bridge hooks (`filter_event`, `before_tick`, `after_tick`, `present`,
/// `begin_shutdown`, `respond`).
pub struct Bridge<B: BridgeModule> {
    inner: B,
    started: bool,
}

impl<B: BridgeModule> Bridge<B> {
    /// Wraps `inner` as a kernel [`Module`].
    pub fn wrap(inner: B) -> Self {
        Self {
            inner,
            started: false,
        }
    }

    /// Accesses the underlying [`BridgeModule`] within `bones-engine`.
    #[cfg(any(feature = "ai", test))]
    pub(crate) fn inner(&self) -> &B {
        &self.inner
    }
}

impl<B: BridgeModule> Handler for Bridge<B> {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic != B::REQUEST_TOPIC {
            return;
        }
        self.inner
            .handle_request(&envelope.sender, &envelope.payload);
    }
}

impl<B: BridgeModule> Module for Bridge<B> {
    fn name(&self) -> &str {
        B::CAPABILITY
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        let prefix = format!("{}/", B::CAPABILITY);
        if !B::REQUEST_TOPIC.starts_with(&prefix) || !B::RESULT_TOPIC.starts_with(&prefix) {
            return Err(format!(
                "bridge module '{}' topics ('{}', '{}') must live under '{prefix}' (ADR-071)",
                B::CAPABILITY,
                B::REQUEST_TOPIC,
                B::RESULT_TOPIC
            ));
        }
        ctx.subscribe(B::REQUEST_TOPIC);
        let bus = ctx
            .get_service::<Bus>()
            .cloned()
            .ok_or("no Bus service available")?;
        let registry = ctx.get_service::<Registry>().cloned();
        let publisher = BridgePublisher {
            bus: bus.clone(),
            capability: B::CAPABILITY,
            result_topic: B::RESULT_TOPIC,
        };
        let persistence = BridgePersistence {
            bus,
            registry,
            capability: B::CAPABILITY,
        };
        self.inner.init(BridgeContext {
            publisher,
            persistence,
        })
    }

    fn render(&mut self) {
        if !self.started {
            self.started = true;
            self.inner.on_first_frame();
        }
    }

    fn shutdown(&mut self) {
        self.inner.shutdown();
    }
}
