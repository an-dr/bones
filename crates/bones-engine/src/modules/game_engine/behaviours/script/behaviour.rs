use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use crate::infra::bus::{Registry, SendError};
use bones_engine_messages::game::Event as GameEvent;
use bones_engine_messages::tick::PhaseKind;
use serde_json::{json, Map, Value};

use super::reply::Reply;
use super::ScriptSpec;
use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};

/// One entity's instance of a behaviour its owner implements.
pub(crate) struct ScriptBehaviour {
    name: String,
    spec: ScriptSpec,
    registry: Registry,
    params: Value,
    /// Names whose owner no longer answers for them.
    gone: Arc<Mutex<BTreeSet<String>>>,
}

impl ScriptBehaviour {
    pub fn new(
        name: &str,
        spec: ScriptSpec,
        registry: Registry,
        gone: Arc<Mutex<BTreeSet<String>>>,
    ) -> Self {
        Self {
            name: name.into(),
            spec,
            registry,
            params: Value::Null,
            gone,
        }
    }

    fn request(&self, method: &str) -> Map<String, Value> {
        let mut request = Map::new();
        request.insert("extension".into(), "behaviour".into());
        request.insert("name".into(), self.name.as_str().into());
        request.insert("method".into(), method.into());
        request.insert("params".into(), self.params.clone());
        request
    }

    /// The request for a method acting on an entity, with what it may see.
    fn about(&self, method: &str, ctx: &BehaviourCtx<'_>) -> Map<String, Value> {
        let mut request = self.request(method);
        let point = |(x, y): (f32, f32)| json!({"x": x, "y": y});
        request.insert("entity".into(), ctx.entity.into());
        if let Some(at) = ctx.position {
            request.insert("position".into(), point(at));
        }
        if let Some(velocity) = ctx.velocity {
            request.insert("velocity".into(), point(velocity));
        }
        if let Some((entity, (x, y))) = ctx.target {
            request.insert("target".into(), json!({"entity": entity, "x": x, "y": y}));
        }
        if let Some(health) = ctx.health() {
            request.insert("health".into(), health.into());
        }
        if let Some(state) = ctx.machine_state() {
            request.insert("machine_state".into(), state.into());
        }
        request.insert("busy".into(), ctx.is_busy().into());
        if let Some(store) = ctx.components.and_then(|store| store.read().ok()) {
            let components: Map<String, Value> = store
                .components(ctx.entity)
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect();
            request.insert("components".into(), components.into());
        }
        request
    }

    fn call(&self, request: Map<String, Value>) -> Result<Reply, String> {
        let payload = Value::Object(request).to_string().into_bytes();
        let reply = match self
            .registry
            .call("game-behaviours", &self.spec.owner, &payload)
        {
            Ok(bytes) => Reply::parse(&bytes)?,
            Err(SendError::UnknownEndpoint) => Reply::from_nobody(),
            Err(error) => return Err(format!("{error:?}")),
        };
        if reply.gone {
            if let Ok(mut gone) = self.gone.lock() {
                gone.insert(self.name.clone());
            }
        }
        Ok(reply)
    }

    fn act(&self, request: Map<String, Value>, ctx: &mut BehaviourCtx<'_>) {
        match self.call(request) {
            Ok(reply) => reply.apply(ctx),
            Err(error) => eprintln!(
                "game-behaviours: behaviour `{}` of {} on entity {}: {error}",
                self.name, self.spec.owner, ctx.entity
            ),
        }
    }
}

impl Behaviour for ScriptBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.params = params.clone();
        match self.call(self.request("configure"))?.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn attach(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>) {
        let request = self.about("attach", ctx);
        self.act(request, ctx);
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let mut request = self.about("tick", ctx);
        request.insert("dt".into(), dt.into());
        self.act(request, ctx);
    }

    fn on_event(&mut self, _entity: u32, event: &GameEvent<'_>, ctx: &mut BehaviourCtx<'_>) {
        let mut request = self.about("event", ctx);
        let data: Value = serde_json::from_str(event.data).unwrap_or(Value::Null);
        request.insert(
            "event".into(),
            json!({"name": event.name, "entity": event.entity, "data": data}),
        );
        self.act(request, ctx);
    }

    fn on_hit(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>) {
        let request = self.about("hit", ctx);
        self.act(request, ctx);
    }

    fn phase(&self) -> PhaseKind {
        self.spec.phase
    }

    fn priority(&self) -> i32 {
        self.spec.priority
    }

    fn moves(&self) -> bool {
        self.spec.moves
    }
}
