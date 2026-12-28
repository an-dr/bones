use super::*;

#[test]
fn the_typed_port_wins_then_the_variable() {
    assert_eq!(first(Some(1), Some("2")), 1);
    assert_eq!(first(None, Some("2")), 2);
    assert_eq!(first(None, Some("off")), 8642);
    assert_eq!(first(None, None), 8642);
}

#[test]
fn a_port_is_a_number_above_zero() {
    assert_eq!(parse("9000\n"), Ok(9000));
    for text in ["0", "70000", "here", "127.0.0.1:9000"] {
        assert!(parse(text).is_err(), "{text}");
    }
}
