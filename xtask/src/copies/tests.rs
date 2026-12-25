use super::*;

#[test]
fn every_copy_matches_its_original() {
    let stale = stale(&repo_root()).unwrap_or_else(|error| panic!("{error}"));
    assert!(
        stale.is_empty(),
        "stale copies, as original and copy: {stale:?}; edit the original, then run \
         `cargo xtask copies`"
    );
}
