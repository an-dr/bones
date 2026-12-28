use super::*;

#[test]
fn one_name_drives_both_executables_and_the_install_identity() {
    let files = files("cozy-tools", "kernel", "launcher", None, String::new());
    let file = |path| &files.iter().find(|file| file.0 == path).unwrap().1;
    assert!(file("app/Cargo.toml").contains("name = \"cozy-tools-app\""));
    assert!(file("launcher/Cargo.toml").contains("name = \"cozy-tools-launcher\""));
    assert!(file("app/src/main.rs").contains("COZY_TOOLS_INSTALL_DIR"));
    assert!(file("app/src/main.rs").contains("launcher_stem: \"cozy-tools\""));
    assert!(file("launcher/src/main.rs").contains("cozy-tools-app"));
}

#[test]
fn main_declares_the_starter() {
    let main = |starter| {
        let files = files("pong", "kernel", "launcher", starter, String::new());
        files[1].1.clone()
    };
    assert!(main(Some("game")).contains("mod game;"));
    assert!(!main(None).contains("{{starter}}"));
}

#[test]
fn rejects_names_that_cannot_be_executable_stems() {
    for name in ["", "My App", "-app", "app-", "con", "com1"] {
        assert!(!is_valid_name(name), "{name}");
    }
}
