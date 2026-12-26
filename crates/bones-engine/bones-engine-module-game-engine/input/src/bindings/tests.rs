use super::*;

fn table() -> Bindings {
    let mut bindings = Bindings::default();
    bindings.bind(
        Bindings::parse(r#"{"attack":["Space","pad:a"],"move_left":["A","axis:leftx:-"]}"#)
            .unwrap(),
    );
    bindings
}

fn key(name: &str, down: bool) -> Input {
    Input::Key(name.to_string(), down)
}

#[test]
fn bindings_parse_keys_buttons_and_axis_directions() {
    assert_eq!(Binding::parse("Space"), Ok(Binding::Key("Space".into())));
    assert_eq!(Binding::parse("pad:a"), Ok(Binding::Pad("a".into())));
    assert_eq!(
        Binding::parse("axis:leftx:-"),
        Ok(Binding::Axis("leftx".into(), false))
    );
    assert!(Binding::parse("axis:leftx").is_err());
    assert!(Binding::parse("pad:").is_err());
    for text in ["Space", "pad:a", "axis:lefty:+"] {
        assert_eq!(Binding::parse(text).unwrap().text(), text);
    }
}

#[test]
fn an_action_is_pressed_once_while_any_binding_is_held() {
    let mut bindings = table();
    assert_eq!(
        bindings.input(key("Space", true)),
        [Event::Pressed("attack".into())]
    );
    assert_eq!(bindings.input(Input::Pad("a".into(), true)), []);
    assert_eq!(bindings.input(key("Space", false)), []);
    assert_eq!(
        bindings.input(Input::Pad("a".into(), false)),
        [Event::Released("attack".into())]
    );
}

#[test]
fn a_stick_direction_counts_past_the_threshold() {
    let mut bindings = table();
    assert_eq!(bindings.input(Input::Axis("leftx".into(), -0.3)), []);
    assert_eq!(
        bindings.input(Input::Axis("leftx".into(), -0.8)),
        [Event::Pressed("move_left".into())]
    );
    assert_eq!(
        bindings.input(Input::Axis("leftx".into(), 0.0)),
        [Event::Released("move_left".into())]
    );
}

#[test]
fn a_capture_rebinds_and_is_not_a_press() {
    let mut bindings = table();
    bindings.capture("attack");
    assert_eq!(
        bindings.input(key("J", true)),
        [Event::Bound("attack".into(), Binding::Key("J".into()))]
    );
    assert_eq!(bindings.input(key("J", false)), []);
    assert_eq!(bindings.input(key("Space", true)), []);
    assert_eq!(
        bindings.input(key("J", true)),
        [Event::Pressed("attack".into())]
    );
    assert!(bindings.to_json().contains(r#""attack":["J"]"#));
}

#[test]
fn rebinding_releases_what_is_no_longer_bound() {
    let mut bindings = table();
    bindings.input(key("A", true));
    assert!(bindings.is_active("move_left"));
    let events = bindings.bind(Bindings::parse(r#"{"move_left":["Left"]}"#).unwrap());
    assert_eq!(events, [Event::Released("move_left".into())]);
    assert_eq!(bindings.release_all(), []);
}

fn timed(table: &str) -> Bindings {
    let mut bindings = Bindings::default();
    bindings.bind(Bindings::parse(table).unwrap());
    bindings
}

#[test]
fn a_two_way_action_is_a_vector_no_longer_than_one() {
    let mut bindings = timed(r#"{"move":{"right":["D","axis:LeftX:+"],"down":["S"]}}"#);
    assert_eq!(
        bindings.input(key("D", true)),
        [Event::Axis("move".into(), 1.0, 0.0)]
    );
    bindings.input(key("S", true));
    assert_eq!(bindings.vector("move"), (0.71, 0.71));
    bindings.input(key("D", false));
    bindings.input(key("S", false));
    bindings.input(Input::Axis("LeftX".into(), 0.1));
    assert_eq!(bindings.vector("move"), (0.0, 0.0), "inside the dead zone");
    bindings.input(Input::Axis("LeftX".into(), 0.6));
    assert_eq!(bindings.vector("move"), (0.5, 0.0));
}

#[test]
fn a_hold_starts_late_and_a_tap_only_when_quick() {
    let mut bindings =
        timed(r#"{"charge":{"keys":["C"],"hold":0.5},"poke":{"keys":["C"],"tap":0.2}}"#);
    assert_eq!(bindings.input(key("C", true)), []);
    assert_eq!(bindings.tick(0.3), []);
    assert_eq!(bindings.tick(0.3), [Event::Pressed("charge".into())]);
    assert_eq!(
        bindings.input(key("C", false)),
        [Event::Released("charge".into())]
    );
    bindings.input(key("C", true));
    bindings.tick(0.1);
    assert_eq!(
        bindings.input(key("C", false)),
        [
            Event::Pressed("poke".into()),
            Event::Released("poke".into())
        ]
    );
}

#[test]
fn a_double_tap_needs_the_second_press_in_time() {
    let mut bindings = timed(r#"{"roll":{"keys":["A"],"double_tap":0.3}}"#);
    let tap = |bindings: &mut Bindings, wait: f32| {
        bindings.tick(wait);
        let events = bindings.input(key("A", true));
        bindings.input(key("A", false));
        events
    };
    assert_eq!(tap(&mut bindings, 0.0), []);
    assert_eq!(tap(&mut bindings, 1.0), [], "too late");
    assert_eq!(tap(&mut bindings, 0.1), [Event::Pressed("roll".into())]);
    assert_eq!(tap(&mut bindings, 0.1), [], "a third starts over");
}

#[test]
fn a_table_survives_its_own_text() {
    let table = r#"{"a":["Space"],"b":{"double_tap":0.25,"keys":["A"]},"c":{"down":[],"left":["A"],"right":[],"up":[]}}"#;
    assert_eq!(timed(table).to_json(), table);
    assert!(Bindings::parse(r#"{"a":{"keys":["A"],"hold":1,"tap":1}}"#).is_err());
    assert!(Bindings::parse(r#"{"a":{"sideways":["A"]}}"#).is_err());
}
