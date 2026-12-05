use super::*;

#[test]
fn every_page_is_current() {
    let root = repo_root();
    let sources = Sources::load(&root).unwrap_or_else(|error| panic!("{error}"));
    for page in pages(&root).unwrap() {
        let text = read(&root.join(&page)).unwrap().replace("\r\n", "\n");
        let generated = blocks::regenerate(&text, |directive| render(&sources, &page, directive))
            .unwrap_or_else(|error| panic!("{page}: {error}"));
        assert!(
            generated == text,
            "{page} is stale; run `cargo xtask guide`"
        );
    }
}

#[test]
fn a_block_is_refilled_and_the_rest_kept() {
    let text = "before\n<!-- generated: x -->\nold\n<!-- /generated -->\nafter\n";
    let out = blocks::regenerate(text, |directive| Ok(format!("new {directive}"))).unwrap();
    assert_eq!(
        out,
        "before\n<!-- generated: x -->\n\nnew x\n\n<!-- /generated -->\nafter\n"
    );
}

#[test]
fn an_unclosed_block_is_an_error() {
    let error = blocks::regenerate("<!-- generated: x -->\n", |_| Ok(String::new())).unwrap_err();
    assert!(error.contains("no <!-- /generated -->"), "{error}");
}

#[test]
fn an_unknown_kind_is_an_error() {
    let sources = Sources::load(&repo_root()).unwrap();
    assert!(render(&sources, "docs/user-guide/a.md", "pictures x").is_err());
}

#[test]
fn topics_list_a_namespace_with_a_link_to_the_layouts() {
    let sources = Sources::load(&repo_root()).unwrap();
    let out = render(&sources, "docs/user-guide/app/audio.md", "topics audio/").unwrap();
    assert!(out.contains("`audio/play-sound`"), "{out}");
    assert!(out.contains("](../../../wit/wire-format.md)"), "{out}");
    assert!(!out.contains("`gfx/"), "{out}");
}

#[test]
fn a_snippet_is_its_region_without_markers_or_indentation() {
    let text = "fn main() {\n    // guide: a\n    let x = 1;\n    // guide: inner\n    let y = 2;\n    // guide: end\n    let z = 3;\n    // guide: end\n}\n";
    assert_eq!(
        snippet::extract(text, "a").unwrap(),
        ["let x = 1;", "let y = 2;", "let z = 3;"]
    );
    assert_eq!(snippet::extract(text, "inner").unwrap(), ["let y = 2;"]);
    assert!(snippet::extract(text, "missing").is_none());
    let padded = "// guide: b\n\nlet a = 1;\n\n// guide: end\n";
    assert_eq!(snippet::extract(padded, "b").unwrap(), ["let a = 1;"]);
}
