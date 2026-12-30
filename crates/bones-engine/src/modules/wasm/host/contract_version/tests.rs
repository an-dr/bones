use super::*;
use crate::modules::wasm::host::new_engine;

/// A component that only exports an empty contract interface of `version`.
fn component(engine: &Engine, version: &str) -> Component {
    let text = format!(
        "(component (instance $api) (export \"bones:extension/extension-api@{version}\" (instance $api)))"
    );
    Component::new(engine, text).unwrap()
}

#[test]
fn the_host_has_the_version_of_the_messages_crate() {
    assert!(host_version().starts_with("4."), "{}", host_version());
}

#[test]
fn an_extension_for_bones_6_is_refused_with_both_versions_and_the_fix() {
    let engine = new_engine().unwrap();
    let error = check(&engine, &component(&engine, "1.0.0")).unwrap_err();
    let text = error.to_string();
    assert!(text.contains("built for bones:extension@1.0.0"), "{text}");
    assert!(text.contains(host_version()), "{text}");
    assert!(text.contains("rebuild the extension"), "{text}");
}

#[test]
fn an_extension_for_this_version_is_accepted() {
    let engine = new_engine().unwrap();
    assert!(check(&engine, &component(&engine, host_version())).is_ok());
}

#[test]
fn a_release_fits_its_own_and_newer_minor_versions_and_a_pre_release_only_itself() {
    assert!(fits("4.0.0", "4.1.0"));
    assert!(fits("4.0.1", "4.0.0"));
    assert!(fits("4.9.0", "4.10.0"));
    assert!(!fits("4.1.0", "4.0.0"));
    assert!(!fits("4.0.0", "5.0.0"));
    assert!(!fits("3.9.0", "4.0.0"));
    assert!(fits("4.0.0-pre.2", "4.0.0-pre.2"));
    assert!(!fits("4.0.0-pre.1", "4.0.0-pre.2"));
    assert!(!fits("4.0.0-pre.2", "4.0.0"));
}
