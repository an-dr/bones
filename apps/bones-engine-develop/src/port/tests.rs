use super::*;

#[test]
fn the_typed_port_wins_then_the_variable_then_the_remembered_one() {
    assert_eq!(first(Some(1), Some("2"), Some(3)), 1);
    assert_eq!(first(None, Some("2"), Some(3)), 2);
    assert_eq!(first(None, Some("off"), Some(3)), 3);
    assert_eq!(first(None, None, None), 8642);
}

#[test]
fn a_project_remembers_the_last_port_given() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(remembered(dir.path()), None);
    remember(dir.path(), 9000).unwrap();
    remember(dir.path(), 9001).unwrap();
    assert_eq!(remembered(dir.path()), Some(9001));
}

#[test]
fn a_port_is_a_number_above_zero() {
    assert_eq!(parse("9000\n"), Ok(9000));
    for text in ["0", "70000", "here", "127.0.0.1:9000"] {
        assert!(parse(text).is_err(), "{text}");
    }
}
