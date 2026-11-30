use super::*;

#[test]
fn the_abi_version_is_read_from_the_manifest() {
    assert_eq!(
        abi_from("[package]\nname = \"x\"\nversion = \"1.2.3\"\n"),
        Some("1.2.3")
    );
}

#[test]
fn the_built_in_abi_version_matches_the_messages_package() {
    let messages = include_str!("../../../../crates/bones-messages/Cargo.toml");
    assert_eq!(abi_from(messages), Some(abi()));
}
