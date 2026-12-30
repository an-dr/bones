use super::*;

// Built by `cargo xtask test`, or alone by `cargo xtask example hello-demo`.
const HELLO_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/extensions/hello-demo/target/wasm32-wasip2/release"
);

#[test]
fn find_wasm_files_finds_only_wasm_extensions_sorted() {
    let files = find_wasm_files(Path::new(HELLO_DIR));
    assert!(
        files.iter().all(|f| f.extension().unwrap() == "wasm"),
        "expected only .wasm files, got {files:?}"
    );
    assert!(
        files.iter().any(|f| f.file_stem().unwrap() == "hello_demo"),
        "expected hello_demo.wasm in {files:?} — run cargo xtask example hello-demo first"
    );
    let mut sorted = files.clone();
    sorted.sort();
    assert_eq!(files, sorted);
}

#[test]
fn find_wasm_files_on_a_missing_directory_is_empty_not_an_error() {
    assert_eq!(
        find_wasm_files(Path::new("no/such/directory")),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn find_wasm_files_recurses_into_group_directories() {
    let root = std::env::temp_dir().join("bones-recursive-extension-catalog");
    let nested = root.join("levels");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(root.join("menu.wasm"), []).unwrap();
    std::fs::write(nested.join("level_one.wasm"), []).unwrap();

    let files = find_wasm_files(&root);

    std::fs::remove_dir_all(root).ok();
    assert_eq!(files.len(), 2);
    assert!(files.iter().any(|path| path.ends_with("menu.wasm")));
    assert!(files.iter().any(|path| path.ends_with("level_one.wasm")));
}

#[cfg(unix)]
#[test]
fn find_wasm_files_does_not_follow_directory_symlinks() {
    use std::os::unix::fs::symlink;

    let root = std::env::temp_dir().join("bones-symlink-extension-catalog");
    std::fs::create_dir_all(root.join("nested")).unwrap();
    std::fs::write(root.join("nested/level.wasm"), []).unwrap();
    symlink(&root, root.join("nested/cycle")).unwrap();

    let files = find_wasm_files(&root);

    std::fs::remove_dir_all(root).ok();
    assert_eq!(files.len(), 1);
    assert!(files[0].ends_with("level.wasm"));
}

#[test]
fn derive_extension_name_is_the_file_stem() {
    assert_eq!(derive_extension_name(Path::new("/a/b/hello.wasm")), "hello");
}

/// The logger's sink is held by the extension's state, so its count shows
/// whether the instance still exists.
#[test]
fn a_released_extension_is_freed() {
    let sink = Arc::new(crate::infra::logging::RecordingSink::new());
    let logger = Logger::new(sink.clone());
    let (bus, registry) = (Bus::new(), Registry::new());
    let engine = crate::modules::wasm::host::new_engine().unwrap();
    let before = Arc::strong_count(&sink);

    let (endpoint, shared, _budget, _topics) = attach_extension(
        &engine,
        &bus,
        &registry,
        &logger,
        &Path::new(HELLO_DIR).join("hello_demo.wasm"),
        "hello_demo",
        &ExitRequest::default(),
        &DisplayInfo::default(),
        BudgetLimits::default(),
        ExtensionTimeouts::default(),
        &Permissions::default(),
        false,
    )
    .unwrap();
    assert!(Arc::strong_count(&sink) > before);

    bus.unregister(&endpoint);
    registry.remove("hello_demo");
    drop((endpoint, shared));

    assert_eq!(Arc::strong_count(&sink), before);
}
