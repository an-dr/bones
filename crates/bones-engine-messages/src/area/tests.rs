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
    let load = Load { area: "harbour" };
    assert_eq!(round_trip(&load, &mut buffer), load);
    assert_eq!(round_trip(&Unload, &mut buffer), Unload);
    let loaded = Loaded {
        api: API_VERSION,
        spawn_x: 1.0,
        spawn_y: 2.0,
        area: "harbour",
    };
    assert_eq!(round_trip(&loaded, &mut buffer), loaded);
    let unloaded = Unloaded { area: "harbour" };
    assert_eq!(round_trip(&unloaded, &mut buffer), unloaded);
    let spawn = Spawn {
        x: 1.0,
        y: 2.0,
        name: "chest-1",
        prefab: "chest",
    };
    assert_eq!(round_trip(&spawn, &mut buffer), spawn);
    let despawn = Despawn { name: "chest-1" };
    assert_eq!(round_trip(&despawn, &mut buffer), despawn);
    let reward = Reward {
        amount: 5,
        kind: "coins",
    };
    assert_eq!(round_trip(&reward, &mut buffer), reward);
    let transition = Transition { area: "ruins" };
    assert_eq!(round_trip(&transition, &mut buffer), transition);
    let interact = Interact {
        x: 1.0,
        y: 2.0,
        reach: 40.0,
    };
    assert_eq!(round_trip(&interact, &mut buffer), interact);
    let interacted = Interacted { name: "merchant" };
    assert_eq!(round_trip(&interacted, &mut buffer), interacted);
    let defeated = Defeated {
        name: "slime-1",
        prefab: "slime",
    };
    assert_eq!(round_trip(&defeated, &mut buffer), defeated);
}

#[test]
fn fixed_size_messages_reject_trailing_bytes() {
    assert!(Unload::decode(&[0]).is_err());
    let mut bytes = Interact {
        x: 0.0,
        y: 0.0,
        reach: 1.0,
    }
    .encode();
    bytes.push(0);
    assert!(Interact::decode(&bytes).is_err());
}
