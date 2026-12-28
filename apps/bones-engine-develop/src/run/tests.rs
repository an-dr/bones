use super::*;

#[test]
fn a_window_and_the_usual_port_are_the_default() {
    let options = parse(&[]).unwrap();
    assert_eq!(options.port, None);
    assert_eq!(options.window, Window::Visible);
}

#[test]
fn options_are_read_by_name() {
    let args = ["--offscreen", "--devtools", "9000"].map(String::from);
    let options = parse(&args).unwrap();
    assert_eq!(options.port, Some(9000));
    assert_eq!(options.window, Window::Offscreen);
    assert!(parse(&["--devtools".into(), "x".into()]).is_err());
    assert!(parse(&["--engine".into(), "x/bones".into()]).is_err());
}

#[test]
fn a_taken_port_is_refused_with_the_fix() {
    let holder = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = holder.local_addr().unwrap().port();
    let error = ensure_port_free(port).unwrap_err();
    assert!(error.contains("--devtools"), "{error}");
}
