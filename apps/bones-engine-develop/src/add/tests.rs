use super::*;

#[test]
fn an_older_tag_is_refused() {
    let error = run(&["--tag".to_string(), "v6.3.0".to_string()]).unwrap_err();
    assert!(error.contains("older than 7.0"), "{error}");
}

#[test]
fn options_come_in_any_order_and_the_submodule_path_is_optional() {
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(parse_options(&args(&[])).unwrap(), (None, None));
    assert_eq!(
        parse_options(&args(&["--submodule", "--tag", "v7.0.0"])).unwrap(),
        (Some("v7.0.0".into()), Some("bones".into()))
    );
    assert_eq!(
        parse_options(&args(&["--tag", "v7.0.0", "--submodule", "vendor/bones"])).unwrap(),
        (Some("v7.0.0".into()), Some("vendor/bones".into()))
    );
    assert!(parse_options(&args(&["--tag"])).is_err());
}

#[test]
fn a_submodule_pin_is_a_path_into_it_and_a_git_pin_names_the_tag() {
    assert_eq!(
        Pin::Path("bones".into()).args("bones-engine", "v7.0.0"),
        ["bones-engine", "--path", "bones/crates/bones-engine"]
    );
    assert_eq!(
        Pin::Git("https://x".into()).args("bones-engine-messages", "abi-v1.3.0"),
        [
            "bones-engine-messages",
            "--git",
            "https://x",
            "--tag",
            "abi-v1.3.0"
        ]
    );
}
