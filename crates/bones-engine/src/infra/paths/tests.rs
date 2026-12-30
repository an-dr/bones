use super::*;

#[test]
fn relative_paths_anchor_to_exe_dir_and_absolute_paths_stay_unchanged() {
    let abs = std::env::temp_dir().join("bones-abs-check");
    assert_eq!(resolve_relative_to_exe(abs.clone()), abs);

    let expected = exe_dir().unwrap().join("areas");
    assert_eq!(resolve_relative_to_exe(PathBuf::from("areas")), expected);
}
