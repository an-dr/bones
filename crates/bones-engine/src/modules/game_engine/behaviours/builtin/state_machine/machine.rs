use bones_engine_messages::game::Event as GameEvent;
use serde_json::Value;

use super::config::MachineConfig;
use super::movement::Movement;
use super::state::State;
use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};

/// Above the built-in movement, below what a game proposes at `10` or more.
const MOVE_PRIORITY: i32 = 5;

/// Runs one entity's state machine. It waits while the entity is held in
/// `hurt`, `attack`, or `death`, though events still move it.
#[derive(Default)]
pub(crate) struct StateMachineBehaviour {
    config: Option<MachineConfig>,
    /// Empty until the first tick.
    current: String,
    elapsed: f32,
    /// The direction a charge set off in.
    heading: Option<(f32, f32)>,
    struck: bool,
    held: bool,
}

impl StateMachineBehaviour {
    fn state(&self) -> Option<&State> {
        self.config.as_ref()?.states.get(&self.current)
    }

    fn go(&mut self, to: &str, entity: u32, ctx: &mut BehaviourCtx<'_>) {
        if let Some(state) = self.state() {
            for action in &state.exit {
                action.run(entity, ctx);
            }
        }
        self.current = to.into();
        self.elapsed = 0.0;
        self.heading = None;
        self.struck = false;
        ctx.body.machine_state = Some(to.into());
        if let Some(state) = self.state() {
            if let Some(animation) = &state.animation {
                ctx.animate(animation);
            }
            for action in &state.enter {
                action.run(entity, ctx);
            }
        }
    }

    fn velocity(&mut self, movement: Movement, ctx: &BehaviourCtx<'_>) -> (f32, f32) {
        let toward = || {
            let (at, (_, goal)) = (ctx.position?, ctx.target?);
            let (dx, dy) = (goal.0 - at.0, goal.1 - at.1);
            let length = dx.hypot(dy);
            (length > f32::EPSILON).then(|| (dx / length, dy / length))
        };
        match movement {
            Movement::Stop => (0.0, 0.0),
            Movement::Toward(speed) => ctx
                .target
                .map_or((0.0, 0.0), |(_, goal)| ctx.steer(goal, speed)),
            Movement::Away(speed) => toward().map_or((0.0, 0.0), |(x, y)| (-x * speed, -y * speed)),
            Movement::Charge(speed) => {
                self.heading = self.heading.or_else(toward);
                self.heading
                    .map_or((0.0, 0.0), |(x, y)| (x * speed, y * speed))
            }
        }
    }

    /// What the current state does on a tick it stays in.
    fn act(&mut self, ctx: &mut BehaviourCtx<'_>) {
        let Some(state) = self.state() else { return };
        let (movement, strike) = (state.movement, state.strike);
        if let Some(movement) = movement {
            let (vx, vy) = self.velocity(movement, ctx);
            ctx.propose_velocity(VelocityProposal {
                priority: MOVE_PRIORITY,
                vx,
                vy,
            });
        }
        if let (Some(strike), false) = (strike, self.struck) {
            let near = ctx.target_distance().is_some_and(|d| d <= strike.range);
            if let (true, Some((target, _))) = (near, ctx.target) {
                self.struck = true;
                ctx.damage(target, strike.damage);
            }
        }
    }
}

impl Behaviour for StateMachineBehaviour {
    fn inspect(&self) -> Value {
        serde_json::json!({"state": self.current, "elapsed": self.elapsed})
    }

    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = Some(MachineConfig::parse(params)?);
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let Some(config) = &self.config else { return };
        if self.current.is_empty() {
            let initial = config.initial.clone();
            self.go(&initial, entity, ctx);
            self.act(ctx);
            return;
        }
        if ctx.is_busy() {
            self.held = true;
            return;
        }
        if std::mem::take(&mut self.held) {
            // The built-in state replaced the sprite; put this one's back.
            if let Some(animation) = self.state().and_then(|s| s.animation.clone()) {
                ctx.animate(&animation);
            }
        }
        self.elapsed += dt;
        let next = self.state().and_then(|state| {
            let met = state.when.iter().find(|condition| condition.holds(ctx));
            met.map(|condition| condition.to.clone()).or_else(|| {
                let (seconds, to) = state.after.as_ref()?;
                (self.elapsed >= *seconds).then(|| to.clone())
            })
        });
        if let Some(next) = next {
            self.go(&next, entity, ctx);
        }
        self.act(ctx);
    }

    fn on_event(&mut self, entity: u32, event: &GameEvent<'_>, ctx: &mut BehaviourCtx<'_>) {
        if event.entity != entity && event.entity != 0 {
            return;
        }
        let trigger = format!("event:{}", event.name);
        if let Some(next) = self.state().and_then(|state| state.on.get(&trigger)) {
            let next = next.clone();
            self.go(&next, entity, ctx);
        }
    }

    fn priority(&self) -> i32 {
        90
    }

    fn moves(&self) -> bool {
        self.config
            .as_ref()
            .is_some_and(|config| config.states.values().any(|s| s.movement.is_some()))
    }
}
