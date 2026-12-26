use super::*;

#[test]
fn kernel_code_without_a_guide_page_is_reported() {
    let changed = [
        "crates/bones-engine/bones-engine-module-audio/src/audio.rs",
        "CHANGELOG.md",
    ];
    assert_eq!(
        unexplained_changes(&changed),
        ["crates/bones-engine/bones-engine-module-audio/src/audio.rs"]
    );
}

#[test]
fn a_guide_page_in_the_same_range_explains_it() {
    let changed = [
        "crates/bones-engine/bones-engine-module-audio/src/audio.rs",
        "docs/user-guide/app/audio.md",
    ];
    assert!(unexplained_changes(&changed).is_empty());
}

#[test]
fn tests_readmes_examples_and_tools_are_not_user_facing() {
    let changed = [
        "crates/bones-engine/bones-engine-module-audio/src/tests.rs",
        "crates/bones-engine/tests/game_extensions.rs",
        "crates/bones-engine/bones-engine-module-audio/README.md",
        "crates/bones-engine/examples/settings.rs",
        "xtask/src/main.rs",
    ];
    assert!(unexplained_changes(&changed).is_empty());
}

#[test]
fn the_wire_format_is_user_facing() {
    assert_eq!(
        unexplained_changes(&[
            "crates/bones-engine-messages/wit/wire-format.json",
            "crates/bones-engine-messages/wit/wire-format.json"
        ]),
        ["crates/bones-engine-messages/wit/wire-format.json"]
    );
}
