use super::*;

/// Events as short words: `+A` pressed, `-A` released, `"a"` typed.
fn words(events: &[Event]) -> Vec<String> {
    let word = |event: &Event| match event {
        Event::KeyDown {
            keycode: Some(key), ..
        } => format!("+{key}"),
        Event::KeyUp {
            keycode: Some(key), ..
        } => format!("-{key}"),
        Event::TextInput { text, .. } => format!("{text:?}"),
        Event::MouseMotion { x, y, .. } => format!("move {x} {y}"),
        Event::MouseButtonDown { mouse_btn, .. } => format!("+{mouse_btn:?}"),
        Event::MouseButtonUp { mouse_btn, .. } => format!("-{mouse_btn:?}"),
        other => format!("{other:?}"),
    };
    events.iter().map(word).collect()
}

fn pressed(combination: &str) -> Vec<String> {
    words(&key_events(combination, true).unwrap())
}

#[test]
fn a_key_types_its_character_as_a_keyboard_does() {
    assert_eq!(pressed("A"), ["+A", "\"a\""]);
    assert_eq!(pressed("Shift+a"), ["+Left Shift", "+A", "\"A\""]);
    assert_eq!(pressed("Space"), ["+Space", "\" \""]);
    assert_eq!(pressed("Left"), ["+Left"]);
}

#[test]
fn held_keys_go_down_first_and_up_last_and_type_nothing() {
    assert_eq!(pressed("Ctrl+S"), ["+Left Ctrl", "+S"]);
    let released = key_events("Ctrl+Shift+S", false).unwrap();
    assert_eq!(words(&released), ["-S", "-Left Shift", "-Left Ctrl"]);
    // The last event leaves nothing held.
    let Some(Event::KeyUp { keymod, .. }) = released.last() else {
        panic!("a key goes up last");
    };
    assert!(keymod.is_empty());
}

#[test]
fn the_plus_key_can_be_named() {
    // SDL knows it by the character it has without Shift.
    assert_eq!(pressed("+"), ["+="]);
    assert_eq!(pressed("Ctrl++"), ["+Left Ctrl", "+="]);
}

#[test]
fn an_unknown_key_is_refused_by_name() {
    assert!(key_events("Nope", true).unwrap_err().contains("'Nope'"));
    assert!(key_events("Hyper+A", true).unwrap_err().contains("'Hyper'"));
}

#[test]
fn a_line_break_in_a_text_is_the_return_key() {
    let input = WindowInput::default();
    input.text("one\r\ntwo");
    assert_eq!(
        words(&input.take()),
        ["\"one\"", "+Return", "-Return", "\"two\""]
    );
}

#[test]
fn a_mouse_button_acts_where_the_mouse_moved() {
    let input = WindowInput::default();
    input.mouse("left", true, 3.0, 4.0).unwrap();
    input.mouse("left", false, 3.0, 4.0).unwrap();
    assert_eq!(
        words(&input.take()),
        ["move 3 4", "+Left", "move 3 4", "-Left"]
    );
    assert!(input.mouse("side", true, 0.0, 0.0).is_err());
}

#[test]
fn input_settles_after_the_frames_that_show_its_effect() {
    let input = WindowInput::default();
    input.take();
    let ticket = input.text("a");
    assert_eq!(input.take().len(), 1);
    input.take();
    assert!(!input.settled(ticket));
    assert!(input.take().is_empty());
    assert!(input.settled(ticket));
}
