//! An effect another endpoint implements, normally a Lua script: effects
//! calls the owner directly and draws what it replies.

use crate::infra::bus::Registry;
use bones_engine_messages::gfx::DrawRect;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::modules::game_engine::effects::{DrawList, Effect};

#[derive(Deserialize)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: [u8; 4],
    #[serde(default)]
    layer: u8,
    #[serde(default)]
    screen: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Reply {
    error: Option<String>,
    alive: bool,
    draw: Vec<Rect>,
}

/// One running instance of an effect its owner implements.
pub(crate) struct ScriptEffect {
    name: String,
    owner: String,
    instance: u32,
    registry: Registry,
    drawn: Vec<Rect>,
}

impl ScriptEffect {
    pub fn new(name: &str, owner: &str, instance: u32, registry: Registry) -> Self {
        Self {
            name: name.into(),
            owner: owner.into(),
            instance,
            registry,
            drawn: Vec::new(),
        }
    }

    fn call(&self, method: &str, key: &str, value: Value) -> Result<Reply, String> {
        let mut request = json!({
            "extension": "effect",
            "name": self.name,
            "method": method,
            "instance": self.instance,
        });
        request[key] = value;
        let bytes = self
            .registry
            .call("game-effects", &self.owner, request.to_string().as_bytes())
            .map_err(|error| format!("{error:?}"))?;
        if bytes.is_empty() || bytes == b"[]" {
            return Ok(Reply::default());
        }
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())
    }
}

impl Effect for ScriptEffect {
    fn start(&mut self, params: &Value) -> Result<(), String> {
        match self.call("start", "params", params.clone())?.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn tick(&mut self, dt: f32) -> bool {
        match self.call("tick", "dt", dt.into()) {
            Ok(reply) => {
                self.drawn = reply.draw;
                reply.alive
            }
            Err(error) => {
                eprintln!("effects: `{}` of {}: {error}", self.name, self.owner);
                false
            }
        }
    }

    fn draw(&self, out: &mut DrawList) {
        out.rectangles
            .extend(self.drawn.iter().map(|rect| DrawRect {
                x: rect.x as i32,
                y: rect.y as i32,
                w: rect.w.max(0.0) as u32,
                h: rect.h.max(0.0) as u32,
                filled: true,
                color: (rect.color[0], rect.color[1], rect.color[2], rect.color[3]),
                layer: rect.layer,
                screen_space: rect.screen,
            }));
    }
}

impl Drop for ScriptEffect {
    fn drop(&mut self) {
        // Lets the owner forget the instance; it may already be gone.
        let _ = self.call("stop", "dt", 0.into());
    }
}
