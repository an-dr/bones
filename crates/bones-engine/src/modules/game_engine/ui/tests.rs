use crate::modules::game_engine::ui::{
    record, DrawCommand, ImageInfo, Input, Key, Node, SpriteSource, Style, Ui,
};

const PAUSE: &str = r##"{
  "back": "resume",
  "root": {
    "type": "column", "align_items": "center", "justify": "center",
    "width": "100%", "height": "100%", "gap": 12,
    "children": [
      { "type": "label", "text": "PAUSED", "size": 40 },
      { "type": "button", "text": "Resume", "action": "resume", "width": 200, "height": 44 },
      { "type": "button", "text": "Quit", "action": "quit", "width": 200, "height": 44 }
    ]
  }
}"##;

fn line<'a>(dump: &'a str, needle: &str) -> &'a str {
    dump.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle:?} in\n{dump}"))
}

/// `(x, y, w, h)` from a dump line's `@x,y wxh` suffix.
fn rect_of(dump_line: &str) -> (i32, i32, u32, u32) {
    let at = dump_line.rsplit_once('@').expect("rect suffix").1;
    let (pos, size) = at.split_once(' ').unwrap();
    let (x, y) = pos.split_once(',').unwrap();
    let (w, h) = size.split_once('x').unwrap();
    (
        x.parse().unwrap(),
        y.parse().unwrap(),
        w.parse().unwrap(),
        h.parse().unwrap(),
    )
}

#[test]
fn readme_quick_start_works() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    ui.input(Input::Key(Key::Down));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["quit"]);
    let frame = ui.paint(800, 600);
    assert_eq!(frame.layer, 200);
    assert!(!frame.commands.is_empty());
}

#[test]
fn first_button_is_focused_and_centered_layout_holds() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    let dump = ui.layout_dump(800, 600);
    assert!(
        dump.contains(r#"button "Resume" [action=resume] focused"#),
        "{dump}"
    );
    let (x, _, w, h) = rect_of(line(&dump, "Resume"));
    assert_eq!((w, h), (200, 44));
    assert_eq!(x, 300, "centred horizontally on an 800-wide canvas");
    let (_, resume_y, _, _) = rect_of(line(&dump, "Resume"));
    let (_, quit_y, _, _) = rect_of(line(&dump, "Quit"));
    assert_eq!(quit_y - resume_y, 44 + 12, "height plus gap");
}

#[test]
fn up_and_down_wrap_around() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    ui.input(Input::Key(Key::Up));
    assert_eq!(ui.focused().as_deref(), Some("quit"));
    ui.input(Input::Key(Key::Down));
    assert_eq!(ui.focused().as_deref(), Some("resume"));
}

#[test]
fn back_sends_the_document_back_action() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    ui.input(Input::Key(Key::Back));
    assert_eq!(ui.take_actions(), ["resume"]);
}

#[test]
fn click_needs_press_and_release_on_the_same_button() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    let dump = ui.layout_dump(800, 600);
    let (qx, qy, _, _) = rect_of(line(&dump, "Quit"));
    let (rx, ry, _, _) = rect_of(line(&dump, "Resume"));

    ui.input(Input::PointerDown {
        x: rx + 5,
        y: ry + 5,
    });
    ui.input(Input::PointerUp {
        x: qx + 5,
        y: qy + 5,
    });
    assert!(
        ui.take_actions().is_empty(),
        "press and release on different buttons"
    );

    ui.input(Input::PointerDown {
        x: qx + 5,
        y: qy + 5,
    });
    ui.input(Input::PointerUp {
        x: qx + 5,
        y: qy + 5,
    });
    assert_eq!(ui.take_actions(), ["quit"]);
}

#[test]
fn hover_moves_focus() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    let dump = ui.layout_dump(800, 600);
    let (qx, qy, _, _) = rect_of(line(&dump, "Quit"));
    ui.input(Input::PointerMove {
        x: qx + 1,
        y: qy + 1,
    });
    assert_eq!(ui.focused().as_deref(), Some("quit"));
}

#[test]
fn text_bindings_numbers_and_escaped_braces() {
    let mut ui = Ui::from_json(
        r#"{ "root": { "type": "label", "text": "LIVES {player.lives} XP {player.xp} {{x}}" } }"#,
    )
    .unwrap();
    ui.set("player.lives", 3);
    ui.set("player.xp", 40.5);
    let dump = ui.layout_dump(800, 600);
    assert!(dump.contains(r#""LIVES 3 XP 40.5 {x}""#), "{dump}");
}

#[test]
fn unset_binding_is_empty_and_diagnosed() {
    let mut ui =
        Ui::from_json(r#"{ "root": { "type": "label", "text": "HP {player.hp}" } }"#).unwrap();
    assert!(ui.layout_dump(800, 600).contains(r#""HP ""#));
    assert!(ui
        .diagnostics()
        .contains(&"binding `player.hp` is not set".to_owned()));
}

#[test]
fn visible_and_disabled_follow_bool_bindings() {
    let json = r#"{ "root": { "type": "column", "children": [
        { "type": "button", "text": "Resume", "action": "resume", "visible": "menu.can_resume" },
        { "type": "button", "text": "Load", "action": "load", "disabled": "menu.no_save" },
        { "type": "button", "text": "Quit", "action": "quit" }
    ] } }"#;
    let mut ui = Ui::from_json(json).unwrap();
    ui.set("menu.can_resume", false);
    ui.set("menu.no_save", true);
    let dump = ui.layout_dump(800, 600);
    assert!(!dump.contains("Resume"), "{dump}");
    assert!(line(&dump, "Load").contains("disabled"));
    assert_eq!(
        ui.focused().as_deref(),
        Some("quit"),
        "disabled buttons are skipped"
    );

    ui.set("menu.can_resume", true);
    assert!(ui.layout_dump(800, 600).contains("Resume"));
}

#[test]
fn focus_survives_value_changes() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    ui.input(Input::Key(Key::Down));
    ui.set("anything", 1);
    assert_eq!(ui.focused().as_deref(), Some("quit"));
}

#[test]
fn list_repeats_its_template_with_item_fields_and_index() {
    let json = r#"{ "root": { "type": "list", "items": "settings.resolutions", "gap": 4,
        "template": { "type": "button", "text": "{item.label}", "action": "resolution:{index}" } } }"#;
    let mut ui = Ui::from_json(json).unwrap();
    ui.set_list(
        "settings.resolutions",
        vec![
            record([("label", "1280 x 720".into())]),
            record([("label", "1920 x 1080".into())]),
        ],
    );
    let dump = ui.layout_dump(800, 600);
    assert!(
        dump.contains(r#"button "1280 x 720" [action=resolution:0] focused"#),
        "{dump}"
    );
    assert!(
        dump.contains(r#"button "1920 x 1080" [action=resolution:1]"#),
        "{dump}"
    );
    ui.input(Input::Key(Key::Down));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["resolution:1"]);
}

#[test]
fn bar_ratio_comes_from_value_and_max() {
    let json = r##"{ "root": { "type": "bar", "value": "player.xp", "max": 100, "width": 58, "fill": "#7bd67e" } }"##;
    let mut ui = Ui::from_json(json).unwrap();
    ui.set("player.xp", 25);
    let dump = ui.layout_dump(800, 600);
    assert!(dump.contains("bar [25%]"), "{dump}");
    let frame = ui.paint(800, 600);
    let fill = frame.commands.iter().find_map(|c| match c {
        DrawCommand::Rect { rect, color } if *color == [0x7b, 0xd6, 0x7e, 255] => Some(*rect),
        _ => None,
    });
    assert_eq!(
        fill.map(|r| (r.w, r.h)),
        Some((15, 8)),
        "a quarter of 58, default height 8"
    );
}

#[test]
fn absolute_position_anchors_to_the_right_edge() {
    let json = r#"{ "root": { "type": "stack", "width": "100%", "height": "100%", "children": [
        { "type": "label", "id": "coins", "text": "x", "position": "absolute", "right": 10, "top": 10 }
    ] } }"#;
    let mut ui = Ui::from_json(json).unwrap();
    let dump = ui.layout_dump(800, 600);
    let (x, y, w, _) = rect_of(line(&dump, "#coins"));
    assert_eq!(y, 10);
    assert_eq!(x + w as i32, 790);
}

#[test]
fn stack_children_fill_the_stack() {
    let json = r##"{ "root": { "type": "stack", "width": 300, "height": 100, "children": [
        { "type": "spacer", "id": "bg", "background": "#000000" },
        { "type": "label", "id": "fg", "text": "hi", "align_self": "center" }
    ] } }"##;
    let mut ui = Ui::from_json(json).unwrap();
    let dump = ui.layout_dump(800, 600);
    assert_eq!(rect_of(line(&dump, "#bg")), (0, 0, 300, 100));
}

#[test]
fn theme_colors_classes_and_focused_state_paint() {
    let json = r##"{
      "theme": { "colors": { "panel": "#102030", "accent": "#68dae8" },
                 "button": { "background": "panel", "focused": { "background": "accent" } } },
      "styles": { "wide": { "width": 300 } },
      "root": { "type": "column", "children": [
        { "type": "button", "class": "wide", "text": "A", "action": "a" },
        { "type": "button", "text": "B", "action": "b" }
      ] } }"##;
    let mut ui = Ui::from_json(json).unwrap();
    let frame = ui.paint(800, 600);
    let backgrounds: Vec<_> = frame
        .commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Rect { rect, color } => Some((rect.w, *color)),
            _ => None,
        })
        .collect();
    assert!(
        backgrounds.contains(&(300, [0x68, 0xda, 0xe8, 255])),
        "focused A uses accent"
    );
    assert!(
        backgrounds
            .iter()
            .any(|(_, c)| *c == [0x10, 0x20, 0x30, 255]),
        "B uses panel"
    );
    assert!(ui.diagnostics().is_empty(), "{:?}", ui.diagnostics());
}

#[test]
fn text_paints_as_tinted_atlas_glyphs_after_an_atlas_upload() {
    let mut ui =
        Ui::from_json(r##"{ "root": { "type": "label", "text": "Hi!", "color": "#ff0000" } }"##)
            .unwrap();
    let frame = ui.paint(800, 600);
    let glyphs: Vec<_> = frame
        .commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Sprite {
                source: SpriteSource::Atlas(a),
                tint,
                ..
            } => Some((*a, *tint)),
            _ => None,
        })
        .collect();
    assert_eq!(glyphs.len(), 3);
    assert!(glyphs.iter().all(|(_, tint)| *tint == [255, 0, 0, 255]));

    let updates = ui.take_atlas_updates();
    assert_eq!(updates.len(), 1);
    let atlas = &updates[0];
    assert_eq!(atlas.rgba.len() as u32, atlas.width * atlas.height * 4);
    assert!(
        atlas.rgba.iter().skip(3).step_by(4).any(|&a| a > 0),
        "glyph coverage was written"
    );

    ui.paint(800, 600);
    assert!(
        ui.take_atlas_updates().is_empty(),
        "no new glyphs, no re-upload"
    );
}

#[test]
fn label_box_fits_its_measured_text() {
    let mut ui = Ui::from_json(
        r#"{ "root": { "type": "row", "children": [
        { "type": "label", "id": "short", "text": "ab" },
        { "type": "label", "id": "long", "text": "abcdef" }
    ] } }"#,
    )
    .unwrap();
    let dump = ui.layout_dump(800, 600);
    let short = rect_of(line(&dump, "#short"));
    let long = rect_of(line(&dump, "#long"));
    assert!(long.2 > short.2 * 2, "{dump}");
    assert_eq!(long.0, short.0 + short.2 as i32, "laid out side by side");
}

#[test]
fn a_label_wraps_inside_its_column_and_a_button_does_not() {
    let words = "a line of words long enough to need several lines in a narrow column";
    let mut ui = Ui::from_json(&format!(
        r#"{{ "root": {{ "type": "column", "width": 160, "children": [
        {{ "type": "label", "id": "one", "text": "one" }},
        {{ "type": "label", "id": "many", "text": "{words}" }},
        {{ "type": "button", "id": "button", "text": "{words}", "action": "go" }}
    ] }} }}"#
    ))
    .unwrap();
    let dump = ui.layout_dump(800, 600);
    let one = rect_of(line(&dump, "#one"));
    let many = rect_of(line(&dump, "#many"));
    assert!(many.2 <= 160, "the label keeps to the column: {dump}");
    assert!(
        many.3 >= one.3 * 3,
        "the label grows a line at a time: {dump}"
    );
    assert_eq!(
        rect_of(line(&dump, "#button")).3,
        one.3,
        "a button stays one line"
    );
}

#[test]
fn a_line_break_starts_a_new_line_of_a_label() {
    let mut ui = Ui::from_json(
        r#"{ "root": { "type": "column", "children": [
        { "type": "label", "id": "one", "text": "first" },
        { "type": "label", "id": "two", "text": "first\nsecond" }
    ] } }"#,
    )
    .unwrap();
    let dump = ui.layout_dump(800, 600);
    let (one, two) = (rect_of(line(&dump, "#one")), rect_of(line(&dump, "#two")));
    assert_eq!(two.3, one.3 * 2, "{dump}");
    let glyph_rows: std::collections::BTreeSet<i32> = ui
        .paint(800, 600)
        .commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Sprite {
                source: SpriteSource::Atlas(_),
                dst,
                ..
            } if dst.y >= two.1 => Some(dst.y / one.3 as i32),
            _ => None,
        })
        .collect();
    assert!(glyph_rows.len() >= 2, "drawn on two rows: {glyph_rows:?}");
}

#[test]
fn images_draw_their_registered_sprite() {
    let mut ui = Ui::from_json(r#"{ "root": { "type": "image", "image": "coin" } }"#).unwrap();
    ui.register_image(
        "coin",
        ImageInfo {
            sprite: 42,
            width: 16,
            height: 16,
        },
    );
    let frame = ui.paint(800, 600);
    assert!(frame.commands.iter().any(|c| matches!(
        c,
        DrawCommand::Sprite { source: SpriteSource::Sprite(42), dst, .. } if dst.w == 16 && dst.h == 16
    )));
}

#[test]
fn unknown_field_names_its_path_and_suggests_a_fix() {
    let err = Ui::from_json(
        r#"{ "root": { "type": "column", "children": [ { "type": "label", "colour": "red" } ] } }"#,
    )
    .err()
    .expect("rejected");
    let message = err.to_string();
    assert!(message.contains("root.children[0]"), "{message}");
    assert!(message.contains("did you mean `color`"), "{message}");
}

#[test]
fn unknown_class_font_and_image_are_diagnosed() {
    let mut ui = Ui::from_json(
        r#"{ "root": { "type": "column", "children": [
            { "type": "label", "text": "x", "class": "nope", "font": "title" },
            { "type": "image", "image": "ghost" }
        ] } }"#,
    )
    .unwrap();
    let problems = ui.diagnostics();
    for expected in [
        "unknown class `nope`",
        "unknown font `title`",
        "unknown image `ghost`",
    ] {
        assert!(problems.contains(&expected.to_owned()), "{problems:?}");
    }
}

#[test]
fn rust_builder_produces_the_same_model() {
    let doc = crate::modules::game_engine::ui::Document {
        root: Node::column(vec![
            Node::label("PAUSED"),
            Node::button("Resume", "resume").with_id("resume-button"),
        ])
        .with_style(Style {
            gap: Some(12.0),
            ..Style::default()
        }),
        ..crate::modules::game_engine::ui::Document::default()
    };
    let mut ui = Ui::new(doc);
    assert!(ui.focus("resume-button"));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["resume"]);
}

#[test]
fn schema_describes_documents() {
    let schema = crate::modules::game_engine::ui::schema_json();
    let parsed: serde_json::Value = serde_json::from_str(&schema).unwrap();
    assert!(parsed["properties"]["root"].is_object(), "{schema}");
    assert!(schema.contains("\"button\""));
}

#[test]
fn theme_text_size_is_the_default_size() {
    let small = r#"{ "root": { "type": "label", "id": "t", "text": "abc" } }"#;
    let large = r#"{ "theme": { "text_size": 36 }, "root": { "type": "label", "id": "t", "text": "abc" } }"#;
    let h = |json| {
        rect_of(line(
            &Ui::from_json(json).unwrap().layout_dump(800, 600),
            "#t",
        ))
        .3
    };
    assert!(h(large) > h(small) * 3 / 2, "{} vs {}", h(large), h(small));
}

#[test]
fn documents_inherit_a_shared_theme_without_overriding_their_own() {
    let base = crate::modules::game_engine::ui::parse_document(
        r##"{ "theme": { "colors": { "panel": "#111111", "accent": "#222222" } },
             "styles": { "title": { "size": 30 } } }"##,
    )
    .unwrap();
    let mut doc = crate::modules::game_engine::ui::parse_document(
        r##"{ "theme": { "colors": { "accent": "#333333" } },
             "root": { "type": "label", "text": "x", "class": "title" } }"##,
    )
    .unwrap();
    doc.inherit(&base);
    assert_eq!(doc.theme.colors["panel"], "#111111");
    assert_eq!(doc.theme.colors["accent"], "#333333", "own colour wins");
    let mut ui = Ui::new(doc);
    assert!(ui.diagnostics().is_empty(), "{:?}", ui.diagnostics());
}

#[test]
fn swapping_documents_resets_focus_to_the_first_button() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    ui.input(Input::Key(Key::Down));
    assert_eq!(ui.focused().as_deref(), Some("quit"));
    ui.set_document(crate::modules::game_engine::ui::parse_document(PAUSE).unwrap());
    assert_eq!(ui.focused().as_deref(), Some("resume"));
}

#[test]
fn a_slider_moves_by_keys_and_the_pointer_and_reports_it() {
    let mut ui = Ui::from_json(
        r#"{"root": {"type": "column", "width": 200, "children": [
            {"type": "slider", "id": "music", "value": "music", "max": 1, "action": "volume:music"},
            {"type": "button", "text": "Done", "action": "done"}
        ]}}"#,
    )
    .unwrap();
    ui.set("music", 0.5);
    ui.input(Input::Key(Key::Right));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["volume:music:0.6"]);
    assert!(ui
        .layout_dump(200, 100)
        .contains("slider #music [action=volume:music] [60%] focused"));
    ui.input(Input::PointerDown { x: 40, y: 2 });
    ui.input(Input::PointerUp { x: 40, y: 2 });
    assert_eq!(ui.take_actions(), ["volume:music:0.2"]);
    ui.input(Input::Key(Key::Down));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["done"]);
}

mod interaction;

/// `cargo xtask schemas` runs this with `BONES_WRITE_SCHEMAS` set to rewrite
/// the committed file; otherwise it fails while the file is stale.
#[test]
fn the_committed_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas/game-engine-ui.schema.json");
    let schema = crate::modules::game_engine::ui::schema_json();
    if std::env::var_os("BONES_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &schema).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed.replace("\r\n", "\n") == schema,
        "schemas/game-engine-ui.schema.json is stale: run cargo xtask schemas"
    );
}

#[test]
fn a_label_wraps_beside_others_in_a_row() {
    let mut ui = Ui::from_json(
        r#"{ "root": { "type": "row", "width": 160, "children": [
        { "type": "label", "id": "one", "text": "one" },
        { "type": "label", "id": "many", "text": "a line of words long enough to need several lines" }
    ] } }"#,
    )
    .unwrap();
    let dump = ui.layout_dump(800, 600);
    let one = rect_of(line(&dump, "#one"));
    let many = rect_of(line(&dump, "#many"));
    assert!(
        many.0 + many.2 as i32 <= one.0 + 160,
        "it stays in the row: {dump}"
    );
    assert!(many.3 >= 60, "it takes several lines: {dump}");
}

#[test]
fn a_windows_line_ending_breaks_a_text_as_a_plain_one_does() {
    let fonts = super::fonts::Fonts::new();
    for width in [None, Some(500.0)] {
        assert_eq!(
            fonts.wrap("", 16.0, "first\r\nsecond", width),
            ["first", "second"]
        );
    }
}
