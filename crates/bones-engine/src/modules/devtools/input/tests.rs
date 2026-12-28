use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::infra::window_input::WindowInput;
use crate::modules::devtools::server::route;
use crate::modules::devtools::tests::{request, state};

/// Posts `body` to an application whose frame loop runs; the status and how
/// many events reached the window.
fn post(body: &str) -> (String, usize) {
    let window = WindowInput::default();
    let mut state = state();
    state.window_input = Some(window.clone());
    let running = Arc::new(AtomicBool::new(true));
    let frame_loop = std::thread::spawn({
        let running = Arc::clone(&running);
        move || {
            let mut taken = 0;
            while running.load(Ordering::Relaxed) {
                taken += window.take().len();
                std::thread::yield_now();
            }
            taken
        }
    });
    let response = route(&request("POST /input HTTP/1.1", body), &state);
    running.store(false, Ordering::Relaxed);
    (response.status.to_string(), frame_loop.join().unwrap())
}

#[test]
fn keys_text_and_the_mouse_reach_the_window() {
    let ok = |events| ("200 OK".to_string(), events);
    assert_eq!(post(r#"{"key": "Left", "down": true}"#), ok(1));
    assert_eq!(post(r#"{"text": "Hello"}"#), ok(1));
    assert_eq!(
        post(r#"{"button": "left", "down": true, "x": 12, "y": 8.5}"#),
        ok(2)
    );
}

#[test]
fn a_body_of_another_shape_is_refused_and_does_nothing() {
    for body in [
        "",
        "Left",
        r#"{"key": "Left"}"#,
        r#"{"key": "Nope", "down": true}"#,
        r#"{"button": "left", "down": true, "x": 12}"#,
        r#"{"key": "A", "text": "a", "down": true}"#,
    ] {
        assert_eq!(post(body), ("400 Bad Request".to_string(), 0), "{body}");
    }
}

#[test]
fn an_application_without_a_window_says_so() {
    let request = request("POST /input HTTP/1.1", r#"{"text": "a"}"#);
    assert_eq!(route(&request, &state()).status, "404 Not Found");
}
