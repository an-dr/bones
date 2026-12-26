use super::*;

#[test]
fn one_name_drives_both_executables_and_the_install_identity() {
    let compiled = |_: &str, compiled: &str| compiled.to_string();
    let files = files("cozy-tools", "kernel", "launcher", String::new(), compiled);
    let file = |path| &files.iter().find(|file| file.0 == path).unwrap().1;
    assert!(file("app/Cargo.toml").contains("name = \"cozy-tools-app\""));
    assert!(file("launcher/Cargo.toml").contains("name = \"cozy-tools-launcher\""));
    assert!(file("app/src/main.rs").contains("COZY_TOOLS_INSTALL_DIR"));
    assert!(file("app/src/main.rs").contains("launcher_stem: \"cozy-tools\""));
    assert!(file("launcher/src/main.rs").contains("cozy-tools-app"));
}

#[test]
fn every_template_can_come_from_the_engines_source() {
    let source = |path: &str, _: &str| format!("{path} for {{{{name}}}}");
    let files = files("pong", "kernel", "launcher", "app".to_string(), source);
    let texts: Vec<&str> = files.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "scaffold/app.Cargo.toml for pong",
            "scaffold/main.rs for pong",
            "app",
            "scaffold/launcher.Cargo.toml for pong",
            "scaffold/launcher.rs for pong",
        ]
    );
}

#[test]
fn rejects_names_that_cannot_be_executable_stems() {
    for name in ["", "My App", "-app", "app-", "con", "com1"] {
        assert!(!is_valid_name(name), "{name}");
    }
}
