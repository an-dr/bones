use super::*;

const PAGES: [&str; 2] = ["messaging.md", "wire-format.md"];

#[test]
fn a_path_or_file_name_of_a_page_is_found() {
    let text = "//! See docs/developer-guide/design/other.md.\n\
                /// (messaging.md, ADR-010)\n\
                let page = \"`wit/docs/wire-format.md`\";\n";
    assert_eq!(
        document_paths(text, &PAGES),
        [
            (1, "docs/developer-guide/design/other.md"),
            (2, "messaging.md"),
            (3, "wit/docs/wire-format.md"),
        ]
    );
}

#[test]
fn names_and_other_markdown_files_pass() {
    let text = "/// (Docs: Messaging design, ADR-010)\n\
                /// The README.md beside this file and `.my-app/review.md`.\n";
    assert!(document_paths(text, &PAGES).is_empty());
}

#[test]
fn only_source_files_without_an_exception_are_checked() {
    assert!(is_checked("crates/bones-engine/src/lib.rs"));
    assert!(is_checked(".github/workflows/ci.yml"));
    assert!(!is_checked("crates/bones-engine/README.md"));
    assert!(!is_checked("docs/user-guide/index/plugin-topics.json"));
    assert!(!is_checked("xtask/src/guide/topics.rs"));
}

#[test]
fn the_repository_names_documents_only_by_id_or_title() {
    check(&crate::process::repo_root()).unwrap_or_else(|error| panic!("{error}"));
}
