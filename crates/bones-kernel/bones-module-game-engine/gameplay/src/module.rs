//! The `gameplay` native module: runs [`Actors`] on the bus.

use bones_kernel_infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_kernel_infra::runner::read_tick_dt;
use bones_messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_messages::gameplay::{
    Actor, Attack, Damage, Defeated, Hit, Obstacles, Pause, Projectile, ProjectileEnd, Remove,
    State, Target, Untarget,
};
use bones_messages::{DecodeMessage, EncodeMessage, Message};

use crate::actors::{Actors, Event, Swing};
use crate::config::ActorConfig;
use crate::navigation::Obstacle;

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "gameplay";

/// The native module. Register it next to game-core:
///
/// ```ignore
/// Kernel::new().module(GameCore::new()).module(Gameplay::new())
/// ```
///
/// It moves actors by sending `game-core/entity-op` velocity commands, so an
/// actor's entity should be a game-core body.
#[derive(Default)]
pub struct Gameplay {
    actors: Actors,
    bus: Option<Bus>,
}

impl Gameplay {
    pub fn new() -> Self {
        Self::default()
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: NAME.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }

    fn publish_events(&self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Velocity { entity_id, vx, vy } => {
                    self.publish(&EntityOpMessage(EntityOp::SetVelocity {
                        entity_id,
                        vx,
                        vy,
                    }))
                }
                Event::State { entity_id, state } => self.publish(&State { entity_id, state }),
                Event::Damage {
                    target,
                    amount,
                    source,
                } => self.publish(&Damage {
                    target,
                    amount,
                    source_x: source.0,
                    source_y: source.1,
                }),
                Event::Hit {
                    sequence,
                    entity_id,
                    at,
                } => self.publish(&Hit {
                    sequence,
                    entity_id,
                    x: at.0,
                    y: at.1,
                }),
                Event::Projectile {
                    id,
                    owner,
                    at,
                    velocity,
                    kind,
                } => self.publish(&Projectile {
                    id,
                    owner,
                    x: at.0,
                    y: at.1,
                    vx: velocity.0,
                    vy: velocity.1,
                    kind: &kind,
                }),
                Event::ProjectileEnd { id, at } => self.publish(&ProjectileEnd {
                    id,
                    x: at.0,
                    y: at.1,
                }),
                Event::Defeated {
                    entity_id,
                    at,
                    rewards,
                } => self.publish(&Defeated {
                    entity_id,
                    x: at.0,
                    y: at.1,
                    rewards: &rewards,
                }),
            }
        }
    }
}

impl Module for Gameplay {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [
            Actor::TOPIC,
            Remove::TOPIC,
            Target::TOPIC,
            Untarget::TOPIC,
            Obstacles::TOPIC,
            Pause::TOPIC,
            Attack::TOPIC,
            EntityTransform::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Gameplay {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            let events = self.actors.tick(dt);
            self.publish_events(events);
            return;
        }
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Actor::TOPIC => {
                if let Ok(actor) = Actor::decode(payload) {
                    match ActorConfig::parse(actor.config) {
                        Ok(config) => self.actors.declare(actor.entity_id, config),
                        Err(err) => eprintln!(
                            "gameplay: actor {} from {}: {err}",
                            actor.entity_id, envelope.sender
                        ),
                    }
                }
            }
            Remove::TOPIC => {
                if let Ok(remove) = Remove::decode(payload) {
                    self.actors.remove(remove.entity_id);
                }
            }
            Target::TOPIC => {
                if let Ok(target) = Target::decode(payload) {
                    self.actors.set_target(target.entity_id);
                }
            }
            Untarget::TOPIC => {
                if let Ok(untarget) = Untarget::decode(payload) {
                    self.actors.untarget(untarget.entity_id);
                }
            }
            Obstacles::TOPIC => {
                if let Ok(obstacles) = Obstacles::decode(payload) {
                    match Obstacle::parse_list(obstacles.rects) {
                        Ok(list) => self.actors.set_obstacles(list),
                        Err(err) => {
                            eprintln!("gameplay: obstacles from {}: {err}", envelope.sender)
                        }
                    }
                }
            }
            Pause::TOPIC => {
                if let Ok(pause) = Pause::decode(payload) {
                    self.actors.set_paused(pause.paused);
                }
            }
            Attack::TOPIC => {
                if let Ok(attack) = Attack::decode(payload) {
                    let events = self.actors.attack(Swing {
                        sequence: attack.sequence,
                        origin: (attack.x, attack.y),
                        direction: attack.direction,
                        reach: attack.reach,
                        half_width: attack.half_width,
                        damage: attack.damage,
                    });
                    self.publish_events(events);
                }
            }
            EntityTransform::TOPIC if envelope.sender == "game-core" => {
                if let Ok(transform) = EntityTransform::decode(payload) {
                    self.actors
                        .update_position(transform.entity_id, transform.x, transform.y);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
