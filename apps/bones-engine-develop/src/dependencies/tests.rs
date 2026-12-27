use super::*;

#[test]
fn crates_io_dependencies_pin_stable_versions_compatibly() {
    let dependencies = Dependencies::crates_io("7.0.0", "3.1.0", "1.0.0");
    assert_eq!(
        dependencies.guest,
        "bones-engine-messages = { version = \"3.1.0\", features = [\"guest\"] }"
    );
    assert_eq!(
        dependencies.test,
        "bones-engine = { version = \"7.0.0\", default-features = false, features = [\"test\"] }"
    );
    assert_eq!(
        dependencies.kernel,
        "bones-engine = { version = \"7.0.0\", features = [\"wasm\", \"devtools\", \"deployment\"] }"
    );
    assert_eq!(
        dependencies.launcher,
        "bones-engine-lib-deployment = \"1.0.0\""
    );
}

#[test]
fn crates_io_dependencies_pin_pre_releases_exactly() {
    let dependencies = Dependencies::crates_io("7.0.0-pre.1", "3.1.0-pre.2", "1.0.0-pre.1");
    assert!(dependencies.guest.contains("version = \"=3.1.0-pre.2\""));
    assert!(dependencies.test.contains("version = \"=7.0.0-pre.1\""));
    assert!(dependencies.kernel.contains("version = \"=7.0.0-pre.1\""));
    assert_eq!(
        dependencies.launcher,
        "bones-engine-lib-deployment = \"=1.0.0-pre.1\""
    );
}

#[test]
fn local_dependencies_use_forward_slashes() {
    let dependencies = Dependencies::local(Path::new(r"C:\code\bones"));
    assert_eq!(
        dependencies.guest,
        r#"bones-engine-messages = { path = "C:/code/bones/crates/bones-engine-messages", features = ["guest"] }"#
    );
}
