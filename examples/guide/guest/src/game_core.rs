//! Snippets of Docs: Game core

use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use bones_engine_messages::guest::bus;

fn spawn() {
    // guide: spawn
    use bones_engine_messages::game_core::{
        BodyKind, EntityOp, EntityOpMessage, PhysicsWorlds, Shape,
    };
    use bones_engine_messages::guest::bus;

    // A 32 x 32 red box that physics pushes around.
    bus::publish(&EntityOpMessage(EntityOp::Spawn {
        entity_id: 1,
        x: 100.0,
        y: 100.0,
        sprite: None,
        square_color: (220, 60, 60, 255),
        shape: Shape::Rect,
        collider_half_w: 16.0,
        collider_half_h: 16.0,
        body_kind: BodyKind::Dynamic,
        worlds: PhysicsWorlds::RAPIER2D,
    }));

    // Each tick: move it right at 80 pixels per second.
    bus::publish(&EntityOpMessage(EntityOp::SetVelocity {
        entity_id: 1,
        vx: 80.0,
        vy: 0.0,
    }));
    // guide: end
}

fn component() {
    // guide: component
    bus::publish(&EntityOpMessage(EntityOp::SetComponent {
        entity_id: 7,
        name: "stamina".into(),
        json: r#"{"max": 100}"#.into(),
    }));
    // guide: end
}
