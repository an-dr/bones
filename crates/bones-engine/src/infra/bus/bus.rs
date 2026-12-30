use pubsub_bus::Subscriber;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use crate::infra::bus::adapter::{topic_matches, Adapter, Patterns};
use crate::infra::bus::{Endpoint, EndpointBudget, Envelope, Handler};
use bones_engine_messages::EncodeMessage;

type BudgetRegistrations = Arc<Mutex<Vec<(Weak<Mutex<Adapter>>, EndpointBudget)>>>;
/// Each endpoint's name and what it subscribes to.
type PatternRegistrations = Arc<Mutex<Vec<(String, Weak<Mutex<Vec<String>>>)>>>;

/// Cheap to clone: an extension's `publish` import needs to hold a handle
/// to the same bus it's registered on. `pubsub_bus::EventBus` is `Clone`
/// (3.2.0) and already `Arc`-backed internally, so no wrapping `Arc` of
/// bones' own is needed here.
#[derive(Clone)]
pub struct Bus {
    inner: pubsub_bus::EventBus<Envelope, ()>,
    budgets: BudgetRegistrations,
    patterns: PatternRegistrations,
    pending: Arc<AtomicUsize>,
}

impl Bus {
    /// A bus with no endpoints. Clones share it.
    pub fn new() -> Self {
        Self {
            inner: pubsub_bus::EventBus::new(),
            budgets: Arc::new(Mutex::new(Vec::new())),
            patterns: Arc::new(Mutex::new(Vec::new())),
            pending: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Adds an endpoint whose subscribed messages go to `handler`.
    pub fn register(&self, name: impl Into<String>, handler: impl Handler + 'static) -> Endpoint {
        self.register_adapter(name, handler, None)
    }

    /// Registers an endpoint whose matching deliveries consume `budget`.
    pub fn register_with_budget(
        &self,
        name: impl Into<String>,
        handler: impl Handler + 'static,
        budget: EndpointBudget,
    ) -> Endpoint {
        self.register_adapter(name, handler, Some(budget))
    }

    fn register_adapter(
        &self,
        name: impl Into<String>,
        handler: impl Handler + 'static,
        budget: Option<EndpointBudget>,
    ) -> Endpoint {
        let name = name.into();
        let patterns = Patterns::default();
        self.patterns
            .lock()
            .unwrap()
            .push((name.clone(), Arc::downgrade(&patterns)));
        let adapter = Arc::new(Mutex::new(Adapter {
            patterns: patterns.clone(),
            handler: Box::new(handler),
            budget,
        }));
        if let Some(budget) = adapter.lock().unwrap().budget.clone() {
            self.budgets
                .lock()
                .unwrap()
                .push((Arc::downgrade(&adapter), budget));
        }
        self.inner.add_subscriber_shared(adapter.clone());
        Endpoint {
            name,
            adapter,
            patterns,
        }
    }

    /// Fully removes an endpoint (unlike `Endpoint::release_all`, which
    /// only stops it matching — this drops the pubsub-bus registration
    /// itself). Idempotent; safe to call more than once.
    pub fn unregister(&self, endpoint: &Endpoint) {
        endpoint.release_all();
        let erased: Arc<Mutex<dyn Subscriber<Envelope, ()>>> = endpoint.adapter.clone();
        self.inner.remove_subscriber_shared(&erased);
    }

    /// Whether any registered endpoint's subscriptions match `topic` now.
    ///
    /// Safe to call from inside a handler: it reads only the pattern lists,
    /// never an adapter, which is locked for the length of a delivery.
    pub fn has_subscriber(&self, topic: &str) -> bool {
        self.any_pattern(|_, pattern| topic_matches(pattern, topic))
    }

    /// Whether an endpoint not named in `except` asks for `topic` itself.
    /// The pattern `*` observes everything and asks for nothing.
    #[cfg(feature = "presentation")]
    pub(crate) fn is_requested(&self, topic: &str, except: &[String]) -> bool {
        self.any_pattern(|name, pattern| {
            pattern != "*"
                && topic_matches(pattern, topic)
                && !except.iter().any(|excepted| excepted == name)
        })
    }

    fn any_pattern(&self, accepts: impl Fn(&str, &str) -> bool) -> bool {
        let mut registrations = self.patterns.lock().unwrap();
        registrations.retain(|(_, patterns)| patterns.strong_count() > 0);
        registrations.iter().any(|(name, patterns)| {
            patterns.upgrade().is_some_and(|patterns| {
                patterns
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|pattern| accepts(name, pattern))
            })
        })
    }

    /// Enqueues only — safe to call from inside a Handler; delivery waits
    /// for `dispatch()` (ADR-015).
    pub fn publish(&self, envelope: Envelope) {
        self.inner.enqueue(envelope, None, 0);
        self.pending.fetch_add(1, Ordering::Release);
    }

    /// As [`Bus::publish`], for a typed message: its topic and encoding come
    /// from the type. `sender` is the publishing module's own name.
    pub fn publish_message<M: EncodeMessage>(&self, sender: &str, message: &M) {
        self.publish(Envelope {
            topic: M::TOPIC.to_string(),
            sender: sender.to_string(),
            payload: message.encode(),
        });
    }

    /// Delivers everything enqueued since the last call, in order (ADR-009).
    pub fn dispatch(&self) {
        self.pending.swap(0, Ordering::AcqRel);
        self.inner.dispatch();
    }

    /// Delivers deferred reactions until the queue settles, with a bound on
    /// feedback loops. Concurrent publications may be delivered next time.
    pub fn dispatch_until_idle(&self) -> Result<(), &'static str> {
        for _ in 0..256 {
            if self.pending.load(Ordering::Acquire) == 0 {
                return Ok(());
            }
            self.dispatch();
        }
        if self.pending.load(Ordering::Acquire) == 0 {
            Ok(())
        } else {
            Err("bus did not settle after 256 dispatches")
        }
    }

    /// Restores every currently registered endpoint's per-frame allowances.
    pub fn begin_frame(&self) {
        self.budgets.lock().unwrap().retain(|(adapter, budget)| {
            if adapter.upgrade().is_none() {
                return false;
            }
            budget.begin_frame();
            true
        });
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}
