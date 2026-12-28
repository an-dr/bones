use std::borrow::Cow;

use crate::modules::game_engine::components::{ComponentService, QueryService, QueryShape};
use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use bones_engine_messages::{EncodeMessage, Message};
use serde_json::Value;

use super::VelocityProposal;
use crate::modules::game_engine::behaviours::actions::Actions;
use crate::modules::game_engine::behaviours::actors::Event;
use crate::modules::game_engine::behaviours::body::{Body, Mode};
use crate::modules::game_engine::behaviours::character::{Contacts, Solid};
use crate::modules::game_engine::behaviours::navigation::{self, Obstacle};

/// What one behaviour invocation sees and may do. Effects are collected and
/// published after the invocation.
pub struct BehaviourCtx<'a> {
    /// Entity that owns the behaviour.
    pub entity: u32,
    /// Latest position game-core reported.
    pub position: Option<(f32, f32)>,
    /// Nearest target with a known position.
    pub target: Option<(u32, (f32, f32))>,
    /// Latest velocity in the world snapshot.
    pub velocity: Option<(f32, f32)>,
    /// Shared named components, when game-core is present.
    pub components: Option<&'a ComponentService>,
    /// World geometry and physics queries, when game-core is present.
    pub queries: Option<&'a QueryService>,
    pub(crate) body: &'a mut Body,
    pub(crate) actions: &'a Actions,
    pub(crate) gravity: f32,
    pub(crate) obstacles: &'a [Obstacle],
    pub(crate) moves: bool,
    pub(crate) best: &'a mut Option<VelocityProposal>,
    pub(crate) out: &'a mut Vec<Event>,
}

impl BehaviourCtx<'_> {
    /// Offers a velocity for this tick.
    pub fn propose_velocity(&mut self, proposal: VelocityProposal) {
        if self
            .best
            .is_none_or(|best| proposal.priority > best.priority)
        {
            *self.best = Some(proposal);
        }
    }

    /// Whether movement of at least this priority is already proposed.
    pub fn movement_claimed(&self, priority: i32) -> bool {
        self.best.is_some_and(|best| best.priority >= priority)
    }

    /// The velocity proposed so far this tick.
    pub fn proposed(&self) -> Option<(f32, f32)> {
        self.best.map(|best| (best.vx, best.vy))
    }

    /// Replaces every proposal: the final word of a movement resolver.
    pub(crate) fn override_velocity(&mut self, vx: f32, vy: f32) {
        *self.best = Some(VelocityProposal {
            priority: i32::MAX,
            vx,
            vy,
        });
    }

    /// An action's name as this entity hears it: one with the `controls`
    /// component hears that local player's, `p<number>:<name>`.
    fn own_action<'n>(&self, name: &'n str) -> Cow<'n, str> {
        match self
            .component(self.entity, "controls")
            .and_then(|player| player.as_u64())
        {
            Some(player) => format!("p{player}:{name}").into(),
            None => name.into(),
        }
    }

    /// A two-way input action's vector, y down the screen.
    pub fn action_axis(&self, name: &str) -> (f32, f32) {
        self.actions.axis(&self.own_action(name))
    }

    /// Whether an input action is held.
    pub fn action_held(&self, name: &str) -> bool {
        self.actions.held(&self.own_action(name))
    }

    /// Whether an input action went down since the last tick.
    pub fn action_pressed(&self, name: &str) -> bool {
        self.actions.pressed(&self.own_action(name))
    }

    /// Whether an input action was let go since the last tick.
    pub fn action_released(&self, name: &str) -> bool {
        self.actions.released(&self.own_action(name))
    }

    /// The world's gravity, down the screen.
    pub fn gravity(&self) -> f32 {
        self.gravity
    }

    /// What the entity's character touched when it last moved.
    pub fn contacts(&self) -> Contacts {
        self.body.contacts
    }

    /// Gives the entity's character a vertical speed; negative is up.
    pub fn launch(&mut self, speed: f32) {
        self.body.launch = Some(speed);
    }

    /// Keeps only this fraction of the character's upward speed.
    pub fn cut_rise(&mut self, keep: f32) {
        self.body.cut = Some(keep.clamp(0.0, 1.0));
    }

    /// The entity's half extents and the solid colliders it collides with.
    pub(crate) fn solids(&self) -> ((f32, f32), Vec<Solid>) {
        let mut half = (self.body.half[0], self.body.half[1]);
        let mask = self
            .component(self.entity, "collision")
            .and_then(|filter| filter.get("mask")?.as_u64())
            .map_or(u32::MAX, |mask| mask as u32);
        let Some(world) = self.queries.and_then(|world| world.read().ok()) else {
            return (half, Vec::new());
        };
        let mut solids = Vec::new();
        for body in world.colliders() {
            if body.entity == Some(self.entity) {
                half = body.half;
            } else if body.solid && body.layer & mask != 0 {
                solids.push(Solid {
                    centre: body.position,
                    half: body.half,
                    triangle: body.shape == QueryShape::Triangle,
                });
            }
        }
        (half, solids)
    }

    /// Publishes a named event after this invocation; entity `0` is none.
    pub fn emit(&mut self, name: impl Into<String>, entity: u32, data: Value) {
        self.out.push(Event::Named {
            name: name.into(),
            entity,
            data,
        });
    }

    /// Publishes any message after this invocation.
    pub fn send<M: EncodeMessage + Message>(&mut self, message: &M) {
        self.out.push(Event::Command {
            topic: M::TOPIC,
            payload: message.encode(),
        });
    }

    /// Sets one of this entity's named components.
    pub fn set_component(&mut self, name: &str, value: &Value) {
        self.set_component_of(self.entity, name, value);
    }

    /// Sets a named component of any entity.
    pub fn set_component_of(&mut self, entity: u32, name: &str, value: &Value) {
        self.send(&EntityOpMessage(EntityOp::SetComponent {
            entity_id: entity,
            name: name.into(),
            json: value.to_string(),
        }));
    }

    /// A copy of a component's JSON, of this or any entity.
    pub fn component(&self, entity: u32, name: &str) -> Option<Value> {
        let store = self.components?.read().ok()?;
        store.get(entity, name).cloned()
    }

    /// Plays a registered effect.
    pub fn play_effect(&mut self, name: &str, id: u32, params: &Value) {
        let params = params.to_string();
        self.send(&bones_engine_messages::game_effects::Play {
            name,
            id,
            params: &params,
        });
    }

    /// Plays a loaded sound by id.
    pub fn play_sound(&mut self, id: u32, volume: f32) {
        self.send(&bones_engine_messages::audio::PlaySound { id, volume });
    }

    /// Health left, for an entity that takes hits.
    pub fn health(&self) -> Option<u8> {
        self.body.declared.then_some(self.body.health)
    }

    /// Whether a timed state (`attack`, `hurt`, or `death`) holds the entity.
    pub fn is_busy(&self) -> bool {
        self.body.locked()
    }

    /// The state the entity's state machine is in.
    pub fn machine_state(&self) -> Option<&str> {
        self.body.machine_state.as_deref()
    }

    /// Distance to the nearest target.
    pub fn target_distance(&self) -> Option<f32> {
        let (at, (_, goal)) = (self.position?, self.target?);
        Some((goal.0 - at.0).hypot(goal.1 - at.1))
    }

    /// The velocity that walks toward `goal` at `speed`, around obstacles.
    pub fn steer(&self, goal: (f32, f32), speed: f32) -> (f32, f32) {
        let Some(at) = self.position else {
            return (0.0, 0.0);
        };
        navigation::steer(self.obstacles, at, goal, speed, self.margin())
    }

    /// Whether a walker of this size would stand inside an obstacle at `at`.
    pub fn blocked(&self, at: (f32, f32)) -> bool {
        navigation::blocked(self.obstacles, at, self.margin())
    }

    /// Whether nothing stands between the entity and `to`.
    pub fn clear_shot(&self, to: (f32, f32)) -> bool {
        self.position
            .is_some_and(|at| navigation::clear_shot(self.obstacles, at, to))
    }

    /// How far from obstacles a walker of this size keeps.
    pub fn margin(&self) -> f32 {
        self.body.half[0]
            .min(self.body.half[1])
            .min(navigation::CELL)
    }

    /// Hurts an entity, from this entity's position.
    pub fn damage(&mut self, target: u32, amount: u8) {
        let source = self.position.unwrap_or_default();
        self.out.push(Event::Damage {
            target,
            amount,
            source,
        });
    }

    /// Fires a projectile from this entity.
    pub fn shoot(&mut self, shot: crate::modules::game_engine::behaviours::actors::Shot) {
        let Some(at) = self.position else {
            return;
        };
        self.out.push(Event::Projectile {
            id: 0,
            owner: self.entity,
            at,
            velocity: shot.velocity,
            kind: shot.kind,
            life: shot.life,
            radius: shot.radius,
            damage: shot.damage,
        });
    }

    /// Holds the entity in `attack` for `seconds`.
    pub fn begin_attack(&mut self, seconds: f32) {
        self.body
            .enter(self.entity, Mode::Attack, seconds, self.moves, self.out);
    }

    /// Keeps chasing behaviours from closing in beyond this distance.
    pub fn hold_within(&mut self, distance: f32) {
        self.body.hold_range = Some(distance);
    }

    /// The distance [`BehaviourCtx::hold_within`] set.
    pub fn held_range(&self) -> Option<f32> {
        self.body.hold_range
    }

    /// Shows the sprite the entity's owner gives a state of this name.
    pub fn animate(&mut self, state: &str) {
        self.out.push(Event::Animation {
            entity_id: self.entity,
            state: state.into(),
        });
    }

    /// Stops the named behaviour of this entity from ticking.
    pub fn disable(&mut self, behaviour: &str) {
        self.body.disabled.insert(behaviour.into());
    }

    /// Lets a disabled behaviour tick again.
    pub fn enable(&mut self, behaviour: &str) {
        self.body.disabled.remove(behaviour);
    }
}
