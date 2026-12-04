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
