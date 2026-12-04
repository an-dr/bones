use super::*;
use crate::{DecodeMessage, EncodeMessage};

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
    let show = Show {
        screen: "pause",
        document: r#"{"root":{"type":"column"}}"#,
    };
    assert_eq!(round_trip(&show, &mut buffer), show);
    let hide = Hide { screen: "pause" };
    assert_eq!(round_trip(&hide, &mut buffer), hide);
    let action = Action {
        owner: "menu",
        screen: "pause",
        action: "resume",
    };
    assert_eq!(round_trip(&action, &mut buffer), action);
    let frame = Frame {
        text: "button \"Resume\"",
    };
    assert_eq!(round_trip(&frame, &mut buffer), frame);
    for value in [
        Value::Bool(true),
        Value::Number(2.5),
        Value::Text("LIVES 3"),
        Value::List(r#"[{"label":"800 x 600"}]"#),
    ] {
        let set = Set {
            screen: "hud",
            name: "player.lives",
            value,
        };
        assert_eq!(round_trip(&set, &mut buffer), set);
    }
}

#[test]
fn set_rejects_an_unknown_value_tag_and_trailing_bytes() {
    let mut bytes = Set {
        screen: "s",
        name: "n",
        value: Value::Bool(true),
    }
    .encode();
    let tag = bytes.len() - 2;
    bytes[tag] = 9;
    assert!(Set::decode(&bytes).is_err());
    let mut bytes = Set {
        screen: "s",
        name: "n",
        value: Value::Number(1.0),
    }
    .encode();
    bytes.push(0);
    assert!(Set::decode(&bytes).is_err());
}

#[test]
fn image_round_trips() {
    let image = Image {
        name: "coin",
        png_bytes: &[1, 2, 3],
    };
    assert_eq!(Image::decode(&image.encode()), Ok(image));
}
