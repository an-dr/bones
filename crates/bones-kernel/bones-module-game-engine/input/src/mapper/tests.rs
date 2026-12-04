use super::*;

fn mapper() -> Mapper {
    let mut mapper = Mapper::default();
    mapper.bind(
        Bindings::parse(r#"{"jump":["Space","pad:South"],"move":{"right":["D","axis:LeftX:+"]}}"#)
            .unwrap(),
    );
    mapper.player(1, r#"{"device":"pad:1"}"#).unwrap();
    mapper.player(2, r#"{"device":"pad:2"}"#).unwrap();
    mapper
}

fn jump(down: bool) -> Input {
    Input::Pad("South".into(), down)
}

#[test]
fn each_pad_drives_its_own_player_and_the_shared_map() {
    let mut mapper = mapper();
    mapper.connect(40);
    mapper.connect(17);
    assert_eq!(
        mapper.input(Some(17), jump(true)),
        [
            Event::Pressed("p2:jump".into()),
            Event::Pressed("jump".into())
        ]
    );
    assert_eq!(
        mapper.input(Some(40), Input::Axis("LeftX".into(), 1.0))[0],
        Event::Axis("p1:move".into(), 1.0, 0.0)
    );
    assert_eq!(mapper.disconnect(17), [Event::Released("p2:jump".into())]);
    // The next pad takes the free slot.
    assert_eq!(mapper.connect(99), 2);
}

#[test]
fn a_player_may_rebind_without_changing_the_others() {
    let mut mapper = mapper();
    mapper.capture("p1:jump");
    let events = mapper.input(Some(1), Input::Pad("East".into(), true));
    assert!(matches!(&events[..], [Event::Bound(action, _)] if action == "p1:jump"));
    mapper.input(Some(1), Input::Pad("East".into(), false));
    assert_eq!(
        mapper.input(Some(1), Input::Pad("East".into(), true)),
        [Event::Pressed("p1:jump".into())]
    );
    assert!(mapper.player(3, r#"{"device":"wheel"}"#).is_err());
    assert!(mapper.player(0, "").is_err());
}
