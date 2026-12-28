//! Snippets of Docs: Behaviours, and the inspector page's
//! `inspect`.

use bones_engine::game_engine::GameEngine;

// guide: dash
use bones_engine::game_engine::behaviours::{Behaviour, BehaviourCtx, VelocityProposal};

#[derive(Default)]
pub struct Dash {
    speed: f32,
    cooldown: f32,
    wait: f32,
    remaining: f32,
    direction: (f32, f32),
}

impl Behaviour for Dash {
    // The component's value; an error fails the area check.
    fn configure(&mut self, params: &serde_json::Value) -> Result<(), String> {
        self.speed = params["speed"].as_f64().ok_or("lunge requires speed")? as f32;
        self.cooldown = params["cooldown"].as_f64().unwrap_or(1.0) as f32;
        Ok(())
    }

    // Every frame, in the pre-physics phase unless `phase` says otherwise.
    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        self.wait = (self.wait - dt).max(0.0);
        if self.remaining <= 0.0 && self.wait <= 0.0 {
            if let (Some((x, y)), Some((_, (tx, ty)))) = (ctx.position, ctx.target) {
                let length = (tx - x).hypot(ty - y).max(1.0);
                self.direction = ((tx - x) / length, (ty - y) / length);
                self.remaining = 0.2;
                self.wait = self.cooldown;
            }
        }
        if self.remaining > 0.0 {
            self.remaining -= dt;
            ctx.propose_velocity(VelocityProposal {
                priority: 10,
                vx: self.direction.0 * self.speed,
                vy: self.direction.1 * self.speed,
            });
        }
    }

    // guide: inspect
    // What the inspector shows for this entity.
    fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"cooldown": self.wait, "dashing": self.remaining > 0.0})
    }
    // guide: end
}
// guide: end

fn register() -> Result<GameEngine, String> {
    // guide: register
    let engine = GameEngine::new().behaviour("lunge", || Box::new(Dash::default()))?;
    // guide: end
    Ok(engine)
}
