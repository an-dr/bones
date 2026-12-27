use std::path::PathBuf;

use super::*;
use crate::Action;

struct Fixture {
    _folder: tempfile::TempDir,
    path: PathBuf,
}

fn file(text: &str) -> Fixture {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("AGENTS.md");
    if !text.is_empty() {
        std::fs::write(&path, text).unwrap();
    }
    Fixture {
        _folder: folder,
        path,
    }
}

fn section(id: &str, text: &str) -> Section {
    Section {
        id: id.to_string(),
        lifetime: Lifetime::Permanent,
        text: text.to_string(),
    }
}

#[test]
fn adding_then_removing_gives_back_the_same_bytes() {
    for before in ["# Mine\n", "# Mine\n\n", "# Mine\r\n\r\ntext\r\n"] {
        let file = file(before);
        let added = set_section(&file.path, &section("one", "## One\n\ntext")).unwrap();
        assert_eq!(added, Action::Installed);
        let text = std::fs::read_to_string(&file.path).unwrap();
        assert!(text.starts_with(before));
        if before.contains("\r\n") {
            assert!(!text.replace("\r\n", "").contains('\n'), "{text:?}");
        }
        let removed = remove_section(&file.path, "one").unwrap();
        assert_eq!(removed, Action::Removed);
        assert_eq!(std::fs::read_to_string(&file.path).unwrap(), before);
    }
}

#[test]
fn a_file_made_for_a_section_goes_with_it() {
    let file = file("");
    set_section(&file.path, &section("one", "1")).unwrap();
    assert!(file.path.exists());
    remove_section(&file.path, "one").unwrap();
    assert!(!file.path.exists());
    let again = remove_section(&file.path, "one").unwrap();
    assert_eq!(again, Action::Unchanged);
}

#[test]
fn a_section_is_replaced_where_it_stands() {
    let file = file("# Mine\n");
    set_section(&file.path, &section("one", "1")).unwrap();
    set_section(&file.path, &section("two", "2")).unwrap();
    let changed = set_section(&file.path, &section("one", "changed")).unwrap();
    assert_eq!(changed, Action::Updated);
    let again = set_section(&file.path, &section("one", "changed")).unwrap();
    assert_eq!(again, Action::Unchanged);
    let ids: Vec<_> = read_sections(&file.path)
        .unwrap()
        .into_iter()
        .map(|section| (section.id, section.line))
        .collect();
    assert_eq!(ids, [("one".to_string(), 3), ("two".to_string(), 7)]);
}

#[test]
fn unpaired_markers_stop_every_change() {
    let begin = "<!-- ai-section:begin id=one mode=permanent -->\n";
    let end = "<!-- ai-section:end id=one -->\n";
    for text in [
        format!("{begin}mine\n"),
        format!("mine\n{end}"),
        format!("{begin}{begin}{end}"),
        format!("{begin}{end}{begin}{end}"),
        "<!-- ai-section:begin id=one -->\n".to_string(),
    ] {
        let file = file(&text);
        assert!(set_section(&file.path, &section("two", "2")).is_err());
        assert!(remove_section(&file.path, "one").is_err());
        assert_eq!(std::fs::read_to_string(&file.path).unwrap(), text);
    }
}

#[test]
fn a_section_cannot_break_out_of_its_markers() {
    let file = file("");
    let inside = section("one", "<!-- ai-section:end id=one -->");
    assert!(set_section(&file.path, &inside).is_err());
    assert!(set_section(&file.path, &section("one mode=x", "1")).is_err());
    assert!(!file.path.exists());
}

#[test]
fn temporary_section_includes_removal_notice() {
    let file = file("");
    let temp = Section {
        id: "wip".to_string(),
        lifetime: Lifetime::Temporary,
        text: "## WIP".to_string(),
    };
    assert_eq!(set_section(&file.path, &temp).unwrap(), Action::Installed);
    let text = std::fs::read_to_string(&file.path).unwrap();
    assert!(
        text.contains("This section is temporary. Before the work is finished, remove it"),
        "expected temporary notice in: {text:?}"
    );
}
