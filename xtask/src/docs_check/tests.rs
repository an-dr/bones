use super::*;

#[test]
fn kernel_code_without_a_guide_page_is_reported() {
    let changed = [
        "crates/bones-engine/src/modules/audio/audio_module.rs",
        "CHANGELOG.md",
    ];
    assert_eq!(
        unexplained_changes(&changed),
        ["crates/bones-engine/src/modules/audio/audio_module.rs"]
    );
}

#[test]
fn a_guide_page_in_the_same_range_explains_it() {
    let page = format!("{GUIDE}/any-page.md");
    let changed = [
        "crates/bones-engine/src/modules/audio/audio_module.rs",
        page.as_str(),
    ];
    assert!(unexplained_changes(&changed).is_empty());
}

#[test]
fn tests_readmes_examples_and_tools_are_not_user_facing() {
    let changed = [
        "crates/bones-engine/src/modules/audio/tests.rs",
        "crates/bones-engine/tests/game_extensions.rs",
        "crates/bones-engine/src/modules/audio/README.md",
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

#[test]
fn the_libraries_and_the_tool_are_user_facing() {
    let changed = [
        "apps/bones-engine-develop/src/upgrade.rs",
        "crates/bones-engine-lib-ai/src/lib.rs",
        "crates/bones-engine-lib-deployment/src/launcher.rs",
    ];
    assert_eq!(unexplained_changes(&changed), changed);
}
