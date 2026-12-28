use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;

fn line(command: &str, args: &[&str]) -> Result<Value> {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    parse(command, &args)
}

#[test]
fn plain_values_and_options_become_the_arguments_of_the_tool() {
    let press = line("press", &["Left", "--frames", "30"]).unwrap();
    assert_eq!(press, json!({ "key": "Left", "frames": 30 }));

    let publish = line("publish", &["input/key-down", r#"{"key": "Left"}"#]).unwrap();
    assert_eq!(
        publish,
        json!({ "topic": "input/key-down", "fields": { "key": "Left" } })
    );
    let shot = line("screenshot", &["--window", "--out", "a.png"]).unwrap();
    assert_eq!(shot, json!({ "window": true, "out": "a.png" }));
}

#[test]
fn after_two_dashes_everything_is_a_plain_value() {
    let typed = line("type", &["--", "--frames"]).unwrap();
    assert_eq!(typed, json!({ "text": "--frames" }));
    let typed = line("type", &["--", "--"]).unwrap();
    assert_eq!(typed, json!({ "text": "--" }));
}

#[test]
fn publish_takes_fields_or_hex() {
    let publish = line("publish", &["my/topic", "--hex", "01ff"]).unwrap();
    assert_eq!(publish, json!({ "topic": "my/topic", "hex": "01ff" }));
    assert!(line("publish", &["my/topic", "{}", "--hex", "01ff"]).is_err());
}

#[test]
fn a_number_before_the_command_is_the_port() {
    let args = |list: &[&str]| -> Vec<String> { list.iter().map(|arg| arg.to_string()).collect() };
    let typed = args(&["9000", "step", "5"]);
    assert_eq!(split(&typed).unwrap(), (Some(9000), "step", &typed[2..]));
    let plain = args(&["step", "5"]);
    assert_eq!(split(&plain).unwrap(), (None, "step", &plain[1..]));

    let address = split(&args(&["127.0.0.1:9000", "step"])).unwrap_err();
    assert!(address.contains("port alone"), "{address}");
    for wrong in [&[][..], &["9000"], &["jump"]] {
        let error = split(&args(wrong)).unwrap_err();
        assert!(error.contains("app [<port>] <command>"), "{error}");
    }
}

#[test]
fn help_is_that_of_the_command_named() {
    let help = |list: &[&str]| {
        let args: Vec<String> = list.iter().map(|arg| arg.to_string()).collect();
        help_for(&args).unwrap()
    };
    assert!(help(&["--help"]).contains("app [<port>] <command>"));
    assert!(help(&["9000", "press", "--help"]).contains("app [<port>] press <key>"));
}

#[test]
fn a_line_that_does_not_fit_shows_the_help_of_that_command() {
    for (command, args) in [
        ("press", &[][..]),
        ("press", &["Left", "Right"]),
        ("pause", &["now"]),
        ("screenshot", &["--press", "Space"]),
        ("messages", &["--limit"]),
    ] {
        let error = line(command, args).unwrap_err();
        assert!(
            error.starts_with(&format!("usage: bones-develop app [<port>] {command}")),
            "{error}"
        );
    }
}

#[test]
fn a_wrong_value_says_what_is_expected() {
    assert!(line("step", &["0"]).unwrap_err().contains("above 0"));
    assert!(line("publish", &["a/b", "[1]"])
        .unwrap_err()
        .contains("JSON object"));
}

#[test]
fn lists_print_one_entry_per_line() {
    let list = r#"[{"topic":"a/b","sender":"x","fields":{"n":1},"hex":"01"},
                   {"topic":"c/d","sender":"y","hex":"02"}]"#;
    assert_eq!(lines("messages", list), "a/b  x  {\"n\":1}\nc/d  y  02\n");
    let list = r#"[{"name":"calc","state":"loaded"}]"#;
    assert_eq!(lines("extensions", list), "calc  loaded\n");
    let list = r#"[{"category":"engine","level":"warn","message":"slow"}]"#;
    assert_eq!(lines("logs", list), "warn  engine  slow\n");
}

/// Answers each request with the next of `answers`, and returns the request
/// lines it received.
fn channel(answers: &'static [&'static str]) -> (u16, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let thread = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for status in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            loop {
                let read = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                let Some((head, body)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                let length = head
                    .lines()
                    .find_map(|line| line.strip_prefix("Content-Length: "))
                    .map_or(0, |length| length.parse().unwrap());
                if body.len() >= length {
                    seen.push(head.lines().next().unwrap().to_string());
                    break;
                }
            }
            write!(stream, "HTTP/1.1 {status}\r\n\r\ndone").unwrap();
        }
        seen
    });
    (port, thread)
}

fn on(port: u16, command: &str, args: &[&str]) -> Result {
    let mut line = vec![port.to_string(), command.to_string()];
    line.extend(args.iter().map(|arg| arg.to_string()));
    run(&line)
}

#[test]
fn press_holds_the_key_for_its_frames_and_releases_it() {
    let (port, seen) = channel(&["200 OK", "200 OK", "200 OK"]);
    on(port, "press", &["Left", "--frames", "5"]).unwrap();
    let seen = seen.join().unwrap();
    assert!(seen[0].starts_with("POST /input "));
    assert!(seen[1].starts_with("POST /step?frames=5 "));
    assert!(seen[2].starts_with("POST /input "));
}

#[test]
fn a_long_step_goes_out_in_portions() {
    let (port, seen) = channel(&["200 OK", "200 OK", "200 OK"]);
    on(port, "step", &["130"]).unwrap();
    let seen = seen.join().unwrap();
    for (request, frames) in seen.iter().zip([60, 60, 10]) {
        assert!(request.starts_with(&format!("POST /step?frames={frames} ")));
    }
}

#[test]
fn a_step_that_stops_halfway_says_how_far_it_came() {
    let (port, _seen) = channel(&["200 OK", "504 Gateway Timeout"]);
    let error = on(port, "step", &["100"]).unwrap_err();
    assert!(error.starts_with("after 60 of 100 frames"), "{error}");
}

#[test]
fn press_waits_when_the_application_is_not_paused() {
    let (port, seen) = channel(&["200 OK", "409 Conflict", "200 OK"]);
    on(port, "press", &["Left"]).unwrap();
    assert!(seen.join().unwrap()[2].starts_with("POST /input "));
}

#[test]
fn press_releases_the_key_also_when_the_step_fails() {
    let (port, seen) = channel(&["200 OK", "504 Gateway Timeout", "200 OK"]);
    assert!(on(port, "press", &["Left"]).unwrap_err().contains("504"));
    assert!(seen.join().unwrap()[2].starts_with("POST /input "));
}

#[test]
fn step_on_a_running_application_says_to_pause_it() {
    let (port, _seen) = channel(&["409 Conflict"]);
    let error = on(port, "step", &[]).unwrap_err();
    assert!(error.contains("bones-develop app pause"), "{error}");
}

#[test]
fn a_click_presses_and_releases_the_button() {
    let (port, seen) = channel(&["200 OK", "200 OK"]);
    on(port, "click", &["120", "80.5", "--button", "right"]).unwrap();
    assert_eq!(seen.join().unwrap().len(), 2);
    assert!(line("click", &["left", "3"])
        .unwrap_err()
        .contains("x is a position"));
}

#[test]
fn stop_asks_the_application_to_close() {
    let (port, seen) = channel(&["200 OK"]);
    on(port, "stop", &[]).unwrap();
    assert!(seen.join().unwrap()[0].starts_with("POST /exit "));
}

#[test]
fn with_nothing_running_the_error_says_what_to_start() {
    let port = {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.local_addr().unwrap().port()
    };
    let error = on(port, "pause", &[]).unwrap_err();
    assert!(error.contains("bones-develop run"), "{error}");
    assert!(error.contains("app <port>"), "{error}");
}
