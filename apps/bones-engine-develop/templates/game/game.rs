//! The game: a square that the arrow keys or a gamepad move.

use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::messages::game_core::{
    BodyKind, EntityOp, EntityOpMessage, PhysicsWorlds, Shape,
};
use bones_engine::messages::game_input::Axis;
use bones_engine::messages::tick::Tick;
use bones_engine::messages::{DecodeMessage, Message};

/// The keys, by what they do. The rest of the game hears only `move`.
pub const BINDINGS: &str = r#"{
    "move": {
        "left": ["Left", "A", "axis:LeftX:-"],
        "right": ["Right", "D", "axis:LeftX:+"],
        "up": ["Up", "W", "axis:LeftY:-"],
        "down": ["Down", "S", "axis:LeftY:+"]
    }
}"#;

const NAME: &str = "game";
const SQUARE: u32 = 1;
/// Where the square starts: the middle of the window, whose top left is (0, 0).
const START: (f32, f32) = (400.0, 300.0);
const SIZE: f32 = 40.0;
/// Pixels per second.
const SPEED: f32 = 240.0;

#[derive(Default)]
pub struct Game {
    bus: Option<Bus>,
    direction: (f32, f32),
}

impl Game {
    fn send(&self, operation: EntityOp) {
        if let Some(bus) = &self.bus {
            bus.publish_message(NAME, &EntityOpMessage(operation));
        }
    }
}

impl Module for Game {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned();
        ctx.subscribe(Axis::TOPIC);
        ctx.subscribe(Tick::TOPIC);
        self.send(EntityOp::Spawn {
            entity_id: SQUARE,
            x: START.0,
            y: START.1,
            sprite: None,
            square_color: (80, 200, 255, 255),
            shape: Shape::Rect,
            collider_half_w: SIZE / 2.0,
            collider_half_h: SIZE / 2.0,
            body_kind: BodyKind::Kinematic,
            worlds: PhysicsWorlds::RAPIER2D,
        });
        Ok(())
    }
}

impl Handler for Game {
    fn handle(&mut self, envelope: &Envelope) {
        match envelope.topic.as_str() {
            Axis::TOPIC => {
                if let Ok(axis) = Axis::decode(&envelope.payload) {
                    if axis.action == "move" {
                        self.direction = (axis.x, axis.y);
                    }
                }
            }
            Tick::TOPIC => self.send(EntityOp::SetVelocity {
                entity_id: SQUARE,
                vx: self.direction.0 * SPEED,
                vy: self.direction.1 * SPEED,
            }),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bones_engine::game_engine::input::InputActions;
    use bones_engine::game_engine::GameEngine;
    use bones_engine::messages::input::KeyDown;
    use bones_engine::{BuiltKernel, Kernel};

    use super::*;

    /// The game without a window.
    fn game() -> BuiltKernel {
        let engine = GameEngine::new().actions(InputActions::new(BINDINGS).unwrap());
        Kernel::new()
            .game_engine(engine)
            .module(Game::default())
            .build()
            .unwrap()
    }

    /// Whether the square is near `(x, y)`, as game-core answers it.
    fn square_is_near(game: &BuiltKernel, x: f32, y: f32) -> bool {
        let query = format!(r#"{{"entities_in_radius": {{"center": [{x}, {y}], "radius": 20}}}}"#);
        let answer = game.registry.call("test", "game-core", query.as_bytes());
        answer.unwrap() == b"[1]"
    }

    fn step(game: &mut BuiltKernel, frames: u32) {
        for _ in 0..frames {
            game.step(1.0 / 60.0);
        }
    }

    #[test]
    fn the_square_waits_for_a_key() {
        let mut game = game();
        step(&mut game, 60);
        assert!(square_is_near(&game, START.0, START.1));
    }

    #[test]
    fn the_right_arrow_moves_the_square_right() {
        let mut game = game();
        step(&mut game, 1);
        let bus = game.runner.bus();
        bus.publish_message("test", &KeyDown { key: "Right" });
        step(&mut game, 60); // one second
        assert!(square_is_near(&game, START.0 + SPEED, START.1));
    }
}
