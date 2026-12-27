use super::*;

#[test]
fn an_older_engine_is_refused_with_the_repository() {
    for spec in ["6.3.0", "=6.3.0", "6", "v6.3.0", "3.1.0", "6.99.0-rc.1"] {
        let error = check_spec(spec).unwrap_err();
        assert!(error.contains(REPOSITORY_URL), "{spec}: {error}");
    }
}

#[test]
fn engine_7_and_newer_pass() {
    for spec in [
        "=7.0.0-pre.1",
        "7.0.0",
        "7",
        "7.1",
        "^7.2.0",
        "v7.0.0-pre.1",
        "8.1.0",
    ] {
        assert_eq!(check_spec(spec), Ok(()), "{spec}");
    }
}
