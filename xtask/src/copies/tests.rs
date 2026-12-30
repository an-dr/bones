use super::*;

#[test]
fn the_contract_has_the_version_of_the_messages_crate() {
    let stale: Vec<_> = stale_versions(&repo_root())
        .unwrap_or_else(|error| panic!("{error}"))
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    assert!(
        stale.is_empty(),
        "{stale:?} have another version than bones-engine-messages; run `cargo xtask copies`"
    );
}

#[test]
fn a_version_is_replaced_between_its_marks_only() {
    assert_eq!(
        with_version("package a@1.0.0; // 1.0.0;", "a@", ';', "2.0.0-pre.1").as_deref(),
        Some("package a@2.0.0-pre.1; // 1.0.0;")
    );
    assert_eq!(with_version("package b;", "a@", ';', "2.0.0"), None);
}

#[test]
fn every_copy_matches_its_original() {
    let stale = stale(&repo_root()).unwrap_or_else(|error| panic!("{error}"));
    assert!(
        stale.is_empty(),
        "stale copies, as original and copy: {stale:?}; edit the original, then run \
         `cargo xtask copies`"
    );
}
