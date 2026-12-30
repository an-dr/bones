//! One Lua instance: its host API, its time budget, and calls into its
//! callbacks. Luau has no file, process, or network library, so the `bones`
//! table is the guest's only way out.
use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::infra::bus::{Bus, EndpointBudget, Envelope, Registry, SendError, Subscriptions};
use crate::infra::logging::Logger;
use bones_engine_messages::persistence::ENDPOINT as PERSISTENCE;
use bones_engine_messages::{DecodeMessage, Message};
use mlua::{Function, Lua, LuaSerdeExt, MultiValue, SerializeOptions, Value, VmState};

use crate::infra::permissions::{Call, Permissions};
use crate::modules::lua::control::LuaControl;

/// A guest may not allocate more than this.
const MEMORY_LIMIT: usize = 64 * 1024 * 1024;

/// Everything the `bones` table needs to reach the engine.
#[derive(Clone)]
pub(crate) struct HostApi {
    pub name: String,
    pub bus: Bus,
    pub registry: Registry,
    pub subscriptions: Subscriptions,
    pub budget: EndpointBudget,
    pub permissions: Permissions,
    pub logger: Logger,
    pub control: LuaControl,
}

impl HostApi {
    fn log(&self, level: &str, text: &str) {
        match level {
            "error" => self.logger.error(&self.name, text),
            "warn" => self.logger.warn(&self.name, text),
            "debug" => self.logger.debug(&self.name, text),
            _ => self.logger.info(&self.name, text),
        }
        self.control.log(&self.name, level, text);
    }
}

/// Writes the entries of the JSON object `over` into `table`, going into
/// tables on both sides instead of replacing them.
fn overlay(lua: &Lua, table: &mlua::Table, over: &serde_json::Value) -> mlua::Result<()> {
    let Some(entries) = over.as_object() else {
        return Ok(());
    };
    for (key, value) in entries {
        if value.is_object() {
            if let Value::Table(inner) = table.get::<Value>(key.as_str())? {
                overlay(lua, &inner, value)?;
                continue;
            }
        }
        table.set(key.as_str(), lua.to_value(value)?)?;
    }
    Ok(())
}

/// When the current call must end; `None` while the guest is idle.
type Deadline = Arc<Mutex<Option<Instant>>>;

pub(crate) struct Guest {
    lua: Lua,
    deadline: Deadline,
    call_budget: Duration,
}

impl Guest {
    /// Reads `dir/config.lua` and `dir/init.lua`, then runs `init()` within
    /// `init_budget`. Errors name the file and line.
    pub fn load(
        dir: &Path,
        api: HostApi,
        settings: Option<serde_json::Value>,
        init_budget: Duration,
        call_budget: Duration,
    ) -> Result<Self, String> {
        let lua = Lua::new();
        lua.set_memory_limit(MEMORY_LIMIT)
            .map_err(|err| err.to_string())?;
        let deadline: Deadline = Arc::default();
        let watched = deadline.clone();
        lua.set_interrupt(move |_| match *watched.lock().unwrap() {
            Some(end) if Instant::now() > end => Err(mlua::Error::runtime("time budget exceeded")),
            _ => Ok(VmState::Continue),
        });
        install_api(&lua, api.clone()).map_err(|err| err.to_string())?;
        install_confined_require(&lua, dir, &api.name).map_err(|err| err.to_string())?;
        lua.load(include_str!("extensions.lua"))
            .set_name("@bones/extensions")
            .exec()
            .map_err(|err| err.to_string())?;

        let guest = Self {
            lua,
            deadline,
            call_budget,
        };
        let name = &api.name;
        let config = guest.run_file(dir, name, "config.lua", init_budget, true)?;
        let config = match config {
            Value::Nil => Value::Table(guest.lua.create_table().map_err(|e| e.to_string())?),
            value => value,
        };
        if let (Value::Table(table), Some(settings)) = (&config, &settings) {
            overlay(&guest.lua, table, settings)
                .map_err(|err| format!("{name}/settings: {err}"))?;
        }
        guest
            .lua
            .globals()
            .set("config", config)
            .map_err(|err| err.to_string())?;
        guest.run_file(dir, name, "init.lua", init_budget, false)?;
        guest.call_with("init", (), init_budget)?;
        Ok(guest)
    }

    fn run_file(
        &self,
        dir: &Path,
        name: &str,
        file: &str,
        budget: Duration,
        optional: bool,
    ) -> Result<Value, String> {
        let path = dir.join(file);
        let source = match std::fs::read_to_string(&path) {
            Ok(source) => source,
            Err(_) if optional && !path.exists() => return Ok(Value::Nil),
            Err(err) => return Err(format!("{name}/{file}: {err}")),
        };
        self.within(budget, || {
            self.lua
                .load(source)
                .set_name(format!("@{name}/{file}"))
                .eval::<Value>()
        })
    }

    /// Calls the global `function` if the guest defines it.
    pub fn call<A: mlua::IntoLuaMulti>(
        &self,
        function: &str,
        args: A,
    ) -> Result<Option<Vec<u8>>, String> {
        self.call_with(function, args, self.call_budget)
    }

    fn call_with<A: mlua::IntoLuaMulti>(
        &self,
        function: &str,
        args: A,
        budget: Duration,
    ) -> Result<Option<Vec<u8>>, String> {
        let Some(callback) = self
            .lua
            .globals()
            .get::<Option<Function>>(function)
            .map_err(|err| err.to_string())?
        else {
            return Ok(None);
        };
        let result: MultiValue = self.within(budget, || callback.call(args))?;
        match result.into_iter().next() {
            None | Some(Value::Nil) => Ok(None),
            Some(value) => payload_bytes(&self.lua, value)
                .map(Some)
                .map_err(|e| e.to_string()),
        }
    }

    /// Delivers one bus message: `on_tick(dt)` for ticks, `on_message`
    /// otherwise. Returns `on_message`'s reply.
    pub fn deliver(&self, envelope: &Envelope) -> Result<Option<Vec<u8>>, String> {
        if let Some(dt) = crate::infra::runner::read_tick_dt(envelope) {
            return self.call("on_tick", dt);
        }
        if envelope.topic == bones_engine_messages::game::Event::TOPIC {
            if let Ok(event) = bones_engine_messages::game::Event::decode(&envelope.payload) {
                if let Ok(data) = serde_json::from_str::<serde_json::Value>(event.data) {
                    self.within(self.call_budget, || {
                        let bones: mlua::Table = self.lua.globals().get("bones")?;
                        let listeners: mlua::Table = bones.get("_event_listeners")?;
                        for entry in listeners.sequence_values::<mlua::Table>() {
                            let entry = entry?;
                            let pattern: String = entry.get(1)?;
                            if event.matches(&pattern) {
                                let callback: Function = entry.get(2)?;
                                let fields = self.lua.create_table()?;
                                fields.set("name", event.name)?;
                                fields.set("entity", event.entity)?;
                                fields.set("data", self.lua.to_value(&data)?)?;
                                callback.call::<()>(fields)?;
                            }
                        }
                        Ok(())
                    })?;
                }
            }
        }
        let payload = self
            .lua
            .create_string(&envelope.payload)
            .map_err(|err| err.to_string())?;
        self.call(
            "on_message",
            (envelope.topic.as_str(), envelope.sender.as_str(), payload),
        )
    }

    pub fn respond(&self, sender: &str, payload: &[u8]) -> Result<Option<Vec<u8>>, String> {
        if let Some(request) = extension_request(sender, payload) {
            return self.extension(&request);
        }
        let payload = self
            .lua
            .create_string(payload)
            .map_err(|err| err.to_string())?;
        self.call("on_message", ("", sender, payload))
    }

    /// Runs a behaviour or effect the script registered.
    fn extension(&self, request: &serde_json::Value) -> Result<Option<Vec<u8>>, String> {
        let options = SerializeOptions::new()
            .serialize_none_to_null(false)
            .serialize_unit_to_null(false);
        let reply: Value = self.within(self.call_budget, || {
            let bones: mlua::Table = self.lua.globals().get("bones")?;
            let handler: Function = bones.get("_extension")?;
            handler.call(self.lua.to_value_with(request, options)?)
        })?;
        payload_bytes(&self.lua, reply)
            .map(Some)
            .map_err(|err| err.to_string())
    }

    fn within<T>(
        &self,
        budget: Duration,
        run: impl FnOnce() -> mlua::Result<T>,
    ) -> Result<T, String> {
        let previous = self
            .deadline
            .lock()
            .unwrap()
            .replace(Instant::now() + budget);
        let result = run();
        *self.deadline.lock().unwrap() = previous;
        result.map_err(|err| describe(&err))
    }
}

/// A direct call asking for a registered behaviour or effect. Only the
/// modules that run them are answered this way; the registry stamps the
/// sender, so a guest cannot pose as one.
fn extension_request(sender: &str, payload: &[u8]) -> Option<serde_json::Value> {
    if sender != "game-behaviours" && sender != "game-effects" {
        return None;
    }
    let request: serde_json::Value = serde_json::from_slice(payload).ok()?;
    request.get("extension").is_some().then_some(request)
}

/// The message without mlua's wrapping, keeping the `file:line:` prefix.
fn describe(err: &mlua::Error) -> String {
    match err {
        mlua::Error::CallbackError { cause, .. } => describe(cause),
        mlua::Error::RuntimeError(text) | mlua::Error::SyntaxError { message: text, .. } => {
            text.clone()
        }
        other => other.to_string(),
    }
}

/// A payload as bytes: strings as they are, tables as JSON, nil as empty.
fn payload_bytes(lua: &Lua, value: Value) -> mlua::Result<Vec<u8>> {
    Ok(match value {
        Value::Nil => Vec::new(),
        Value::String(text) => text.as_bytes().to_vec(),
        Value::Table(_) => {
            serde_json::to_vec(&to_json(lua, value)?).map_err(mlua::Error::external)?
        }
        other => other.to_string()?.into_bytes(),
    })
}

/// A Lua value as JSON. Luau numbers are all floats, so whole numbers are
/// written as integers, which is what receivers parsing integers expect.
fn to_json(lua: &Lua, value: Value) -> mlua::Result<serde_json::Value> {
    fn integral(value: serde_json::Value) -> serde_json::Value {
        use serde_json::Value as J;
        match value {
            J::Number(n) => match n.as_f64() {
                Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => J::from(f as i64),
                _ => J::Number(n),
            },
            J::Array(items) => J::Array(items.into_iter().map(integral).collect()),
            J::Object(map) => J::Object(map.into_iter().map(|(k, v)| (k, integral(v))).collect()),
            other => other,
        }
    }
    Ok(integral(lua.from_value(value)?))
}

/// A core topic's payload from a table of its named fields, as
/// `bones.messages.encode` gives it to a guest.
pub(crate) fn encode_payload(lua: &Lua, topic: &str, fields: Value) -> mlua::Result<Vec<u8>> {
    let fields = to_json(lua, fields)?;
    let empty = serde_json::Map::new();
    CATALOGUE
        .encode(topic, fields.as_object().unwrap_or(&empty))
        .map_err(mlua::Error::external)
}

/// A core topic's payload as a table of its named fields, or `None` when the
/// bytes do not match its layout, as `bones.messages.decode` gives it.
pub(crate) fn decode_payload(lua: &Lua, topic: &str, payload: &[u8]) -> Option<Value> {
    let fields = CATALOGUE.decode(topic, payload)?;
    lua.to_value_with(
        &fields,
        SerializeOptions::new()
            .serialize_none_to_null(false)
            .serialize_unit_to_null(false),
    )
    .ok()
}

/// The wire format, parsed once for every guest.
static CATALOGUE: std::sync::LazyLock<bones_engine_messages::json::Catalogue> =
    std::sync::LazyLock::new(bones_engine_messages::json::Catalogue::load);

fn install_api(lua: &Lua, api: HostApi) -> mlua::Result<()> {
    let bones = lua.create_table()?;
    bones.set("name", api.name.clone())?;
    let warned: Arc<Mutex<HashSet<String>>> = Arc::default();

    // Whether the application granted a call; each refusal is logged once.
    let granted = {
        let api = api.clone();
        move |call: Call<'_>| match api.permissions.check(&api.name, call) {
            Ok(()) => true,
            Err(refusal) => {
                if warned.lock().unwrap().insert(refusal.clone()) {
                    api.log("warn", &refusal);
                }
                false
            }
        }
    };

    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "subscribe",
        lua.create_function(move |_, pattern: String| {
            if may(Call::Subscribe(&pattern)) {
                a.subscriptions.add(pattern);
            }
            Ok(())
        })?,
    )?;

    bones.set("_event_listeners", lua.create_table()?)?;
    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "on_event",
        lua.create_function(move |lua, (pattern, callback): (String, Function)| {
            if !may(Call::Subscribe("game/event")) {
                return Ok(());
            }
            let bones: mlua::Table = lua.globals().get("bones")?;
            let listeners: mlua::Table = bones.get("_event_listeners")?;
            if listeners.raw_len() == 0 {
                a.subscriptions.add("game/event");
            }
            let entry = lua.create_table()?;
            entry.set(1, pattern)?;
            entry.set(2, callback)?;
            listeners.raw_set(listeners.raw_len() + 1, entry)?;
            Ok(())
        })?,
    )?;

    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "publish",
        lua.create_function(move |lua, (topic, payload): (String, Value)| {
            if !may(Call::Publish(&topic)) {
                return Ok(());
            }
            if a.budget.accept_publish() {
                a.bus.publish(Envelope {
                    topic,
                    sender: a.name.clone(),
                    payload: payload_bytes(lua, payload)?,
                });
            }
            Ok(())
        })?,
    )?;

    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "query",
        lua.create_function(move |lua, request: Value| {
            if !may(Call::Send("game-core")) {
                // As an absent game-core answers: the log tells the
                // developer, and the guest learns nothing.
                return Err(mlua::Error::runtime(format!(
                    "game-core query failed: {:?}",
                    SendError::UnknownEndpoint
                )));
            }
            let payload = payload_bytes(lua, request)?;
            let reply = a
                .registry
                .call(&a.name, "game-core", &payload)
                .map_err(|error| {
                    mlua::Error::runtime(format!("game-core query failed: {error:?}"))
                })?;
            let result: serde_json::Value =
                serde_json::from_slice(&reply).map_err(mlua::Error::external)?;
            if let Some(error) = result.get("error").and_then(|v| v.as_str()) {
                return Err(mlua::Error::runtime(error));
            }
            lua.to_value(&result)
        })?,
    )?;

    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "load_state",
        lua.create_function(move |lua, ()| {
            if !may(Call::Send(PERSISTENCE)) {
                return state_failure(lua, "unknown-endpoint");
            }
            match a.registry.load_state(&a.name) {
                Ok(state) => Ok((Value::String(lua.create_string(&state)?), Value::Nil)),
                Err(error) => state_failure(lua, &error.to_string()),
            }
        })?,
    )?;

    let (a, may) = (api.clone(), granted.clone());
    bones.set(
        "save_state",
        lua.create_function(move |lua, state: Value| {
            if !may(Call::Send(PERSISTENCE)) {
                return state_failure(lua, "unknown-endpoint");
            }
            let bytes = payload_bytes(lua, state)?;
            match a.registry.save_state(&a.name, &bytes) {
                Ok(()) => Ok((Value::Boolean(true), Value::Nil)),
                Err(error) => state_failure(lua, &error.to_string()),
            }
        })?,
    )?;

    let (a, may) = (api.clone(), granted);
    bones.set(
        "send",
        lua.create_function(move |lua, (endpoint, payload): (String, Value)| {
            if !may(Call::Send(&endpoint)) {
                return Ok((Value::Nil, Some("unknown-endpoint".to_string())));
            }
            let bytes = payload_bytes(lua, payload)?;
            match a.registry.call(&a.name, &endpoint, &bytes) {
                Ok(reply) => Ok((Value::String(lua.create_string(&reply)?), None)),
                Err(SendError::UnknownEndpoint) => {
                    Ok((Value::Nil, Some("unknown-endpoint".into())))
                }
                Err(SendError::Cycle) => Ok((Value::Nil, Some("cycle".into()))),
            }
        })?,
    )?;

    for level in ["debug", "info", "warn", "error"] {
        let a = api.clone();
        bones.set(
            level,
            lua.create_function(move |_, text: String| {
                a.log(level, &text);
                Ok(())
            })?,
        )?;
    }
    let a = api;
    bones.set(
        "log",
        lua.create_function(move |_, (level, text): (String, String)| {
            a.log(&level, &text);
            Ok(())
        })?,
    )?;

    let json = lua.create_table()?;
    json.set(
        "encode",
        lua.create_function(|lua, value: Value| {
            serde_json::to_string(&to_json(lua, value)?).map_err(mlua::Error::external)
        })?,
    )?;
    json.set(
        "decode",
        lua.create_function(|lua, text: mlua::String| {
            let json: serde_json::Value =
                serde_json::from_slice(&text.as_bytes()).map_err(mlua::Error::external)?;
            let options = SerializeOptions::new()
                .serialize_none_to_null(false)
                .serialize_unit_to_null(false);
            lua.to_value_with(&json, options)
        })?,
    )?;
    bones.set("json", json)?;

    // `bones.messages`: core topics travel in the binary wire format, and
    // these turn a payload into a table of its named fields and back with
    // the `bones-engine-messages` codec the host links, the one every extension
    // shares.
    let messages = lua.create_table()?;
    messages.set(
        "encode",
        lua.create_function(|lua, (topic, fields): (String, Value)| {
            lua.create_string(encode_payload(lua, &topic, fields)?)
        })?,
    )?;
    messages.set(
        "decode",
        lua.create_function(|lua, (topic, payload): (String, mlua::String)| {
            Ok(decode_payload(lua, &topic, &payload.as_bytes()).unwrap_or(Value::Nil))
        })?,
    )?;
    bones.set("messages", messages)?;
    lua.globals().set("bones", bones)
}

/// What `load_state` and `save_state` return on a failure: `nil`, reason.
fn state_failure(lua: &Lua, reason: &str) -> mlua::Result<(Value, Value)> {
    Ok((Value::Nil, Value::String(lua.create_string(reason)?)))
}

/// Removes `package` and replaces `require` with a loader confined strictly to
/// canonicalized `.lua` files inside `dir` (blocking `..`, absolute paths,
/// backslashes, and symlinks escaping `dir`).
fn install_confined_require(lua: &Lua, dir: &Path, guest_name: &str) -> mlua::Result<()> {
    let globals = lua.globals();
    globals.set("package", Value::Nil)?;

    let root = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let guest_label = guest_name.to_string();
    let loaded = lua.create_table()?;
    let loading = std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashSet::<
        std::path::PathBuf,
    >::new()));

    globals.set(
        "require",
        lua.create_function(move |lua, module_name: String| {
            let trimmed = module_name.trim();
            if trimmed.is_empty()
                || trimmed.starts_with('/')
                || trimmed.starts_with('\\')
                || trimmed.contains('\\')
                || trimmed.contains(':')
            {
                return Err(mlua::Error::runtime(format!(
                    "require '{module_name}' is outside the guest folder"
                )));
            }
            let normalized = trimmed.strip_suffix(".lua").unwrap_or(trimmed);
            let mut rel = std::path::PathBuf::new();
            for segment in normalized.split(['/', '.']) {
                if segment.is_empty() || segment == "." || segment == ".." {
                    return Err(mlua::Error::runtime(format!(
                        "require '{module_name}' is outside the guest folder"
                    )));
                }
                rel.push(segment);
            }

            let file_candidate = root.join(&rel).with_extension("lua");
            let init_candidate = root.join(&rel).join("init.lua");
            let candidate = if file_candidate.is_file() {
                file_candidate
            } else if init_candidate.is_file() {
                init_candidate
            } else {
                return Err(mlua::Error::runtime(format!(
                    "module '{module_name}' not found inside guest folder"
                )));
            };

            let canonical = std::fs::canonicalize(&candidate)
                .map_err(|err| mlua::Error::runtime(format!("require '{module_name}': {err}")))?;
            if !canonical.starts_with(&root) {
                return Err(mlua::Error::runtime(format!(
                    "require '{module_name}' resolves outside the guest folder"
                )));
            }

            let cache_key = canonical.to_string_lossy().into_owned();
            let existing: Value = loaded.get(cache_key.as_str())?;
            if !existing.is_nil() {
                return Ok(existing);
            }

            {
                let mut active = loading.lock().unwrap();
                if !active.insert(canonical.clone()) {
                    return Err(mlua::Error::runtime(format!(
                        "cyclic require of '{module_name}'"
                    )));
                }
            }

            let source = std::fs::read_to_string(&canonical).map_err(|err| {
                loading.lock().unwrap().remove(&canonical);
                mlua::Error::runtime(format!("require '{module_name}': {err}"))
            })?;
            let chunk_name = format!(
                "@{guest_label}/{}",
                canonical.strip_prefix(&root).unwrap_or(&rel).display()
            );
            let result = lua.load(&source).set_name(chunk_name).eval::<Value>();
            loading.lock().unwrap().remove(&canonical);
            let value = result?;
            let stored = if value.is_nil() {
                Value::Boolean(true)
            } else {
                value
            };
            loaded.set(cache_key.as_str(), stored.clone())?;
            Ok(stored)
        })?,
    )
}
