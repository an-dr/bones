//! Wrapped game-UI labels drawn by the real renderer in an offscreen window.
//! One test in a process of its own, because SDL runs one window per process.

#![cfg(all(feature = "game-ui", feature = "test-render"))]

use std::path::PathBuf;

use bones_engine::game_engine::GameEngine;
use bones_engine::messages::game_ui::Show;
use bones_engine::test::{App, Screenshot};
use bones_engine::Kernel;

const SIZE: (u32, u32) = (480, 300);

/// Each label has a colour of its own, so its text can be found on screen.
const WRAPPED: [u8; 3] = [0xf4, 0xf6, 0xfa];
const EXPLICIT: [u8; 3] = [0x40, 0xff, 0x40];
const SINGLE: [u8; 3] = [0xff, 0x40, 0x40];

#[test]
fn wrapped_labels_render_across_multiple_lines() {
    let extension = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/extensions/hello-demo/target/wasm32-wasip2/release/hello_demo.wasm");
    let kernel = Kernel::new()
        .window("bones-label-wrap-test", SIZE.0, SIZE.1)
        .offscreen()
        .game_engine(GameEngine::new().ui());
    let mut app = App::with_kernel(kernel, extension).unwrap();

    let document = r##"{
        "root": {
            "type": "column",
            "width": 240,
            "padding": 16,
            "gap": 12,
            "background": "#1e2430",
            "children": [
                {
                    "type": "label",
                    "id": "single",
                    "text": "Aligned",
                    "color": "#ff4040",
                    "size": 16
                },
                {
                    "type": "label",
                    "id": "wrapped",
                    "text": "A long dialogue sentence that wraps cleanly across several lines inside its panel.",
                    "color": "#f4f6fa",
                    "size": 16
                },
                {
                    "type": "label",
                    "id": "explicit",
                    "text": "Line one\nLine two",
                    "color": "#40ff40",
                    "size": 16
                },
                {
                    "type": "label",
                    "id": "centered",
                    "text": "Centered wrapped label text across two lines",
                    "text_align": "center",
                    "color": "#ffd580",
                    "size": 16
                },
                {
                    "type": "button",
                    "id": "btn",
                    "text": "Single line button stays unwrapped",
                    "action": "ok",
                    "background": "#3b4c6b",
                    "color": "#ffd580",
                    "padding": [6, 10],
                    "size": 14
                }
            ]
        }
    }"##;

    app.send(&Show {
        screen: "demo",
        document,
    })
    .step(2);

    let shot = app.screenshot().unwrap();
    if let Ok(path) = std::env::var("BONES_SAVE_SHOT") {
        std::fs::write(&path, &shot.png).unwrap();
    }

    // The same font and size, so one line tells how high the others are.
    let one_line = height_of(&shot, SINGLE);
    let long_text = height_of(&shot, WRAPPED);
    let line_break = height_of(&shot, EXPLICIT);
    assert!(one_line > 0, "the single line is not drawn");
    assert!(
        long_text >= 2 * one_line,
        "the long text is {long_text} px high, and one line {one_line} px"
    );
    assert!(
        line_break >= 2 * one_line,
        "the text with a line break is {line_break} px high, and one line {one_line} px"
    );
}

/// From the first to the last row with a pixel close to `color`.
fn height_of(shot: &Screenshot, color: [u8; 3]) -> u32 {
    let is_text = |x, y| {
        let pixel = shot.pixel(x, y).unwrap();
        (0..3).all(|channel| pixel[channel].abs_diff(color[channel]) < 24)
    };
    let rows: Vec<u32> = (0..SIZE.1)
        .filter(|&y| (0..SIZE.0).any(|x| is_text(x, y)))
        .collect();
    match (rows.first(), rows.last()) {
        (Some(first), Some(last)) => last - first + 1,
        _ => 0,
    }
}
