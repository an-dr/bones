use serde::Deserialize;
use serde_json::{json, Value};

use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};
use crate::modules::game_engine::behaviours::character::{resolve, Contacts, Mover, Terrain};

/// `{"gravity_scale": 1, "max_fall": 600, "max_slope": 46, "step": 8,
/// "snap": 8}`, every field optional.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Params {
    gravity_scale: f32,
    max_fall: f32,
    max_slope: f32,
    step: f32,
    snap: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            gravity_scale: 1.0,
            max_fall: 600.0,
            max_slope: 46.0,
            step: 8.0,
            snap: 8.0,
        }
    }
}

/// Turns what the entity's other behaviours want into motion that respects
/// walls, floors, slopes, and the world's gravity. Wants a kinematic body.
#[derive(Default)]
pub(crate) struct CharacterBehaviour {
    params: Params,
    fall: f32,
    contacts: Contacts,
}

impl CharacterBehaviour {
    /// Tells the entity and everyone else what changed about its contacts.
    fn report(&mut self, entity: u32, contacts: Contacts, ctx: &mut BehaviourCtx<'_>) {
        let before = std::mem::replace(&mut self.contacts, contacts);
        if before == contacts {
            return;
        }
        let changes = [
            (before.floor, contacts.floor, "character.landed"),
            (!before.floor, !contacts.floor, "character.left_floor"),
            (before.ceiling, contacts.ceiling, "character.hit_ceiling"),
            (
                before.left || before.right,
                contacts.left || contacts.right,
                "character.hit_wall",
            ),
        ];
        for (was, is, name) in changes {
            if is && !was {
                ctx.emit(name, entity, json!({}));
            }
        }
        ctx.set_component(
            "contacts",
            &json!({
                "floor": contacts.floor,
                "ceiling": contacts.ceiling,
                "left": contacts.left,
                "right": contacts.right,
            }),
        );
    }
}

impl Behaviour for CharacterBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        let params: Params =
            serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        let usable = [params.max_fall, params.step, params.snap]
            .iter()
            .all(|n| n.is_finite() && *n >= 0.0);
        if !usable || !(0.0..90.0).contains(&params.max_slope) || !params.gravity_scale.is_finite()
        {
            return Err("a character needs sizes of 0 or more and a slope under 90".into());
        }
        self.params = params;
        Ok(())
    }

    fn attach(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>) {
        ctx.body.is_character = true;
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        ctx.body.is_character = true;
        let launch = ctx.body.launch.take();
        let cut = ctx.body.cut.take();
        let (Some(at), true) = (ctx.position, dt > 0.0) else {
            return;
        };
        let wanted = if ctx.is_busy() {
            (0.0, 0.0)
        } else {
            ctx.proposed().unwrap_or_default()
        };
        let gravity = ctx.gravity() * self.params.gravity_scale;
        let vy = if gravity == 0.0 {
            wanted.1
        } else {
            if let Some(speed) = launch {
                self.fall = speed;
            }
            if let (Some(factor), true) = (cut, self.fall < 0.0) {
                self.fall *= factor;
            }
            self.fall = (self.fall + gravity * dt).min(self.params.max_fall);
            self.fall
        };
        let (half, solids) = ctx.solids();
        let mover = Mover {
            at,
            half,
            velocity: (wanted.0, vy),
            grounded: gravity > 0.0 && self.contacts.floor && vy >= 0.0,
        };
        let terrain = Terrain {
            solids: &solids,
            max_slope: self.params.max_slope,
            step: self.params.step,
            snap: self.params.snap,
        };
        let (next, contacts) = resolve(mover, terrain, dt);
        if contacts.floor && self.fall > 0.0 || contacts.ceiling && self.fall < 0.0 {
            self.fall = 0.0;
        }
        ctx.body.contacts = contacts;
        self.report(entity, contacts, ctx);
        ctx.override_velocity((next.0 - at.0) / dt, (next.1 - at.1) / dt);
    }

    // Last before physics: it has the final word on what the others want.
    fn priority(&self) -> i32 {
        -100
    }

    fn moves(&self) -> bool {
        true
    }
}
