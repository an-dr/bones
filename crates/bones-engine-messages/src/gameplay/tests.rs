use super::*;

fn round_trip<'a, M: EncodeMessage + DecodeMessage<'a> + PartialEq + core::fmt::Debug>(
    message: &M,
    buffer: &'a mut Vec<u8>,
) -> M {
    *buffer = message.encode();
    M::decode(buffer).expect("decodes")
}

#[test]
fn every_message_round_trips() {
    let mut buffer = Vec::new();
    let actor = Actor {
        entity_id: 7,
        config: r#"{"health":2}"#,
    };
    assert_eq!(round_trip(&actor, &mut buffer), actor);
    let remove = Remove { entity_id: 7 };
    assert_eq!(round_trip(&remove, &mut buffer), remove);
    let target = Target { entity_id: 1 };
    assert_eq!(round_trip(&target, &mut buffer), target);
    let pause = Pause { paused: true };
    assert_eq!(round_trip(&pause, &mut buffer), pause);
    for direction in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        let attack = Attack {
            sequence: 3,
            x: 1.0,
            y: 2.0,
            direction,
            reach: 56.0,
            half_width: 24.0,
            damage: 1,
        };
        assert_eq!(round_trip(&attack, &mut buffer), attack);
    }
    let hit = Hit {
        sequence: 3,
        entity_id: 7,
        x: 1.0,
        y: 2.0,
    };
    assert_eq!(round_trip(&hit, &mut buffer), hit);
    let damage = Damage {
        target: 1,
        amount: 1,
        source_x: 4.0,
        source_y: 5.0,
    };
    assert_eq!(round_trip(&damage, &mut buffer), damage);
    let state = State {
        entity_id: 7,
        state: "walk",
    };
    assert_eq!(round_trip(&state, &mut buffer), state);
    let defeated = Defeated {
        entity_id: 7,
        x: 1.0,
        y: 2.0,
        rewards: r#"{"coins":2}"#,
    };
    assert_eq!(round_trip(&defeated, &mut buffer), defeated);
}

#[test]
fn unknown_tags_and_trailing_bytes_are_rejected() {
    assert!(Pause::decode(&[2]).is_err());
    let mut bytes = Attack {
        sequence: 1,
        x: 0.0,
        y: 0.0,
        direction: Direction::Up,
        reach: 1.0,
        half_width: 1.0,
        damage: 1,
    }
    .encode();
    bytes[12] = 9;
    assert!(Attack::decode(&bytes).is_err());
    let mut bytes = Target { entity_id: 1 }.encode();
    bytes.push(0);
    assert!(Target::decode(&bytes).is_err());
}
