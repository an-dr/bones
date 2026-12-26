use super::*;

#[test]
fn tagged_dependencies_pin_the_abi_line_for_the_guest_and_the_engine_line_for_the_rest() {
    let dependencies = Dependencies::tagged("v3.1.0", "1.3.0");
    assert!(dependencies.guest.contains("tag = \"abi-v1.3.0\""));
    assert!(dependencies.test.contains("tag = \"v3.1.0\""));
    assert!(dependencies.kernel.contains("tag = \"v3.1.0\""));
    assert!(dependencies.kernel.contains("\"wasm\""));
    assert!(dependencies.kernel.contains("\"install\""));
    assert!(dependencies.launcher.contains("tag = \"v3.1.0\""));
}

#[test]
fn local_dependencies_use_forward_slashes() {
    let dependencies = Dependencies::local(Path::new(r"C:\code\bones"));
    assert_eq!(
        dependencies.guest,
        r#"bones-engine-messages = { path = "C:/code/bones/crates/bones-engine-messages", features = ["guest"] }"#
    );
}
