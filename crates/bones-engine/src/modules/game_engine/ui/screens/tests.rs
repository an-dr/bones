use super::*;

const MENU: &str = r#"{ "back": "close", "layer": 250, "root": { "type": "column", "children": [
    { "type": "button", "text": "Start", "action": "start", "width": 200, "height": 40 },
    { "type": "button", "text": "Quit", "action": "quit", "width": 200, "height": 40 }
] } }"#;

const HUD: &str = r#"{ "layer": 235, "root": { "type": "label", "text": "LIVES {lives}" } }"#;

#[test]
fn input_goes_to_the_top_screen_that_takes_it() {
    let mut s = Screens::new();
    s.show("menu", "start", MENU).unwrap();
    s.show("will", "hud", HUD).unwrap();
    // The HUD has no buttons and is below the menu: the menu gets the keys.
    assert!(s.input(Input::Key(Key::Down)).is_empty());
    assert_eq!(
        s.input(Input::Key(Key::Confirm)),
        [("menu".into(), "start".into(), "quit".into())]
    );
    assert_eq!(
        s.input(Input::Key(Key::Back)),
        [("menu".into(), "start".into(), "close".into())]
    );
}

#[test]
fn screens_stack_by_layer_then_by_when_they_were_shown() {
    let mut s = Screens::new();
    s.show("menu", "start", MENU).unwrap();
    s.show("will", "hud", HUD).unwrap();
    let frame = s.take_frame().unwrap();
    let hud = frame.find("screen will/hud").unwrap();
    let menu = frame.find("screen menu/start").unwrap();
    assert!(hud < menu, "{frame}");
}

#[test]
fn values_set_before_showing_apply_and_survive_a_hide() {
    let mut s = Screens::new();
    s.set("will", "hud", "lives", Value::Number(3.0));
    s.show("will", "hud", HUD).unwrap();
    assert!(s.take_frame().unwrap().contains("LIVES 3"));
    s.hide("will", "hud").unwrap();
    assert!(!s.take_frame().unwrap().contains("LIVES"));
    s.show("will", "hud", HUD).unwrap();
    assert!(s.take_frame().unwrap().contains("LIVES 3"));
}

#[test]
fn screens_are_per_owner_and_dropped_with_it() {
    let mut s = Screens::new();
    s.show("menu", "start", MENU).unwrap();
    s.show("level", "start", HUD).unwrap();
    assert!(s.hide("will", "start").is_none());
    assert_eq!(s.drop_owner("menu").len(), 1);
    let frame = s.take_frame().unwrap();
    assert!(
        !frame.contains("menu/start") && frame.contains("level/start"),
        "{frame}"
    );
}

#[test]
fn frame_is_reported_only_when_it_changes() {
    let mut s = Screens::new();
    s.show("will", "hud", HUD).unwrap();
    assert!(s.take_frame().is_some());
    assert!(s.take_frame().is_none());
    s.set("will", "hud", "lives", Value::Number(2.0));
    assert!(s.take_frame().unwrap().contains("LIVES 2"));
}

#[test]
fn an_invalid_document_is_refused_with_its_screen_named() {
    let mut s = Screens::new();
    let err = s
        .show("menu", "broken", r#"{ "root": { "type": "dial" } }"#)
        .unwrap_err();
    assert!(err.starts_with("menu/broken"), "{err}");
}

#[test]
fn the_view_keeps_proportions_and_fills_the_window() {
    // Twice as wide as the canvas's aspect: scaled by height, laid out wider.
    let view = View::new((800, 600), (2400, 1200));
    assert_eq!(view.scale, 2.0);
    assert_eq!((view.width, view.height), (1200, 600));
    assert_eq!(view.to_ui(1000.0, 500.0), (500, 250));
}

#[test]
fn the_stick_moves_once_per_crossing() {
    let mut s = Screens::new();
    assert_eq!(s.stick("LeftY", 0.9), Some(Key::Down));
    assert_eq!(s.stick("LeftY", 1.0), None);
    assert_eq!(s.stick("LeftY", 0.0), None);
    assert_eq!(s.stick("LeftY", -0.8), Some(Key::Up));
}

#[test]
fn a_screen_extends_its_owners_theme_and_follows_its_changes() {
    let mut s = Screens::new();
    let screen =
        r#"{ "extends": "theme", "root": { "type": "label", "text": "Hi", "color": "accent" } }"#;
    s.show(
        "menu",
        "theme",
        r##"{ "theme": { "colors": { "accent": "#ff0000" } } }"##,
    )
    .unwrap();
    s.show("menu", "start", screen).unwrap();
    let frame = s.take_frame().unwrap();
    assert!(
        !frame.contains("menu/theme"),
        "a theme is not drawn: {frame}"
    );
    assert!(s.entries_mut()[0].ui.diagnostics().is_empty());

    // Another owner's theme of the same name is not used.
    s.show("will", "start", screen).unwrap();
    assert!(!s.entries_mut()[1].ui.diagnostics().is_empty());
}

#[test]
fn headless_the_layout_follows_the_logical_canvas() {
    let mut s = Screens::new();
    s.set_canvas(960, 540);
    let view = s.view();
    assert_eq!((view.scale, view.width, view.height), (1.0, 960, 540));
}

#[test]
fn a_registered_image_reaches_only_its_owners_screens() {
    const ICON: &str = r#"{ "root": { "type": "image", "image": "coin" } }"#;
    let mut s = Screens::new();
    s.show("will", "hud", ICON).unwrap();
    s.show("menu", "icon", ICON).unwrap();
    let info = crate::modules::game_engine::ui::ImageInfo {
        sprite: 1,
        width: 16,
        height: 16,
    };
    s.register_image("will", "coin", info);
    let problems = |s: &mut Screens, owner: &str, name: &str| {
        s.find_mut(owner, name).unwrap().ui.diagnostics()
    };
    assert!(problems(&mut s, "will", "hud").is_empty());
    assert!(problems(&mut s, "menu", "icon")
        .iter()
        .any(|p| p.contains("unknown image")));
}
