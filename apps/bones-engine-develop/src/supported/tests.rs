use super::*;

fn newest_of(tags: &[&str]) -> Option<String> {
    let tags: Vec<String> = tags.iter().map(|tag| tag.to_string()).collect();
    newest(&tags).cloned()
}

#[test]
fn an_older_engine_is_refused_with_the_repository() {
    for tag in ["v6.3.0", "v3.1.0", "v6.99.0-rc.1"] {
        let error = check_tag(tag).unwrap_err();
        assert!(error.contains(&repository::url()), "{error}");
    }
}

#[test]
fn engine_7_its_pre_releases_and_other_names_pass() {
    for tag in ["v7.0.0-pre.1", "v7.0.0", "v8.1.0", "main", "vci"] {
        assert_eq!(check_tag(tag), Ok(()), "{tag}");
    }
}

#[test]
fn the_newest_release_wins_over_a_newer_pre_release() {
    let tags = ["v7.9.0", "v7.10.0", "v8.0.0-pre.1", "v6.3.0", "vci"];
    assert_eq!(newest_of(&tags).as_deref(), Some("v7.10.0"));
}

#[test]
fn a_pre_release_is_the_default_until_a_supported_release_exists() {
    let tags = ["v6.3.0", "v7.0.0-pre.10", "v7.0.0-pre.9"];
    assert_eq!(newest_of(&tags).as_deref(), Some("v7.0.0-pre.10"));
    assert_eq!(newest_of(&["v6.3.0", "vci"]), None);
}
