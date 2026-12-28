//! Projectiles in flight.

use std::collections::BTreeMap;

use crate::modules::game_engine::behaviours::actors::Event;
use crate::modules::game_engine::behaviours::navigation::{blocked, Obstacle};

/// What a behaviour fires with [`crate::modules::game_engine::behaviours::BehaviourCtx::shoot`].
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    /// World units per second.
    pub velocity: (f32, f32),
    /// What the owner shows for it.
    pub kind: String,
    /// Seconds it flies.
    pub life: f32,
    /// Distance from a target's centre that counts as a hit.
    pub radius: f32,
    /// Health the target loses.
    pub damage: u8,
}

#[derive(Debug)]
struct Flying {
    at: (f32, f32),
    shot: Shot,
}

#[derive(Debug, Default)]
pub(crate) struct Projectiles {
    flying: BTreeMap<u32, Flying>,
    next: u32,
}

impl Projectiles {
    /// Gives every newly fired projectile an id and starts tracking it.
    pub fn launch(&mut self, events: &mut [Event]) {
        for event in events {
            if let Event::Projectile {
                id,
                at,
                velocity,
                kind,
                life,
                radius,
                damage,
                ..
            } = event
            {
                if *id != 0 {
                    continue;
                }
                self.next = self.next.wrapping_add(1).max(1);
                *id = self.next;
                self.flying.insert(
                    *id,
                    Flying {
                        at: *at,
                        shot: Shot {
                            velocity: *velocity,
                            kind: kind.clone(),
                            life: *life,
                            radius: *radius,
                            damage: *damage,
                        },
                    },
                );
            }
        }
    }

    /// Moves projectiles; one ends on a target, a wall, or at the end of its life.
    pub fn fly(
        &mut self,
        targets: &[(u32, (f32, f32))],
        obstacles: &[Obstacle],
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        self.flying.retain(|&id, flying| {
            flying.at.0 += flying.shot.velocity.0 * dt;
            flying.at.1 += flying.shot.velocity.1 * dt;
            flying.shot.life -= dt;
            let struck = targets.iter().find(|(_, (x, y))| {
                (x - flying.at.0).powi(2) + (y - flying.at.1).powi(2) <= flying.shot.radius.powi(2)
            });
            if let Some(&(target, _)) = struck {
                events.push(Event::Damage {
                    target,
                    amount: flying.shot.damage,
                    source: flying.at,
                });
            }
            let ends =
                struck.is_some() || flying.shot.life <= 0.0 || blocked(obstacles, flying.at, 0.0);
            if ends {
                events.push(Event::ProjectileEnd { id, at: flying.at });
            }
            !ends
        });
    }
}
