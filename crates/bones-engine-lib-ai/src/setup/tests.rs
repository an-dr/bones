use std::path::{Path, PathBuf};

use super::*;
use crate::{directory_link, Plugin, SkillsFolder, Tool};

/// A product's plugin and a user's home folder, both temporary.
struct Fixture {
    root: tempfile::TempDir,
    folder: SkillsFolder,
}

impl Fixture {
    /// A plugin with the skills `one` and `two`.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = SkillsFolder::of_tool_in(Tool::ClaudeCode, &root.path().join("home"));
        let fixture = Self { root, folder };
        fixture.write_skill("one", "");
        fixture.write_skill("two", "");
        let manifest = r#"{"name": "demo", "version": "1.0.0"}"#;
        std::fs::write(fixture.root.path().join("plugin/plugin.json"), manifest).unwrap();
        fixture
    }

    fn source(&self, skill: &str) -> PathBuf {
        self.root.path().join("plugin/skills").join(skill)
    }

    fn write_skill(&self, name: &str, metadata: &str) {
        let path = self.source(name);
        std::fs::create_dir_all(path.join("references")).unwrap();
        let text = format!("---\nname: {name}\ndescription: Use {name}.\n{metadata}---\n");
        std::fs::write(path.join("SKILL.md"), text).unwrap();
        std::fs::write(path.join("references/more.md"), name).unwrap();
    }

    fn plugin(&self) -> Plugin {
        Plugin::read(&self.root.path().join("plugin")).unwrap()
    }

    fn installed(&self, skill: &str) -> PathBuf {
        self.folder.path().join(skill)
    }

    fn install(&self, options: Options) -> Vec<(String, Action)> {
        pairs(install(&self.plugin(), &self.folder, options).unwrap())
    }

    fn uninstall(&self) -> Vec<(String, Action)> {
        pairs(uninstall(&self.plugin(), &self.folder, false).unwrap())
    }

    fn states(&self) -> Vec<(String, State)> {
        inspect(&self.plugin(), &self.folder)
            .unwrap()
            .into_iter()
            .map(|skill| (skill.name, skill.state))
            .collect()
    }
}

const COPY: Options = Options {
    method: Method::Copy,
    overwrite_edited: false,
};
const LINK: Options = Options {
    method: Method::Link,
    overwrite_edited: false,
};
const OVERWRITE: Options = Options {
    method: Method::Copy,
    overwrite_edited: true,
};

fn pairs(changes: Vec<Change>) -> Vec<(String, Action)> {
    changes
        .into_iter()
        .map(|change| (change.name, change.action))
        .collect()
}

fn named<T>(pairs: impl IntoIterator<Item = (&'static str, T)>) -> Vec<(String, T)> {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

fn entries(path: &Path) -> usize {
    std::fs::read_dir(path).map_or(0, Iterator::count)
}

#[test]
fn a_copy_is_complete_and_installing_again_changes_nothing() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.states(),
        named([("one", State::Missing), ("two", State::Missing)])
    );
    assert_eq!(
        fixture.install(COPY),
        named([("one", Action::Installed), ("two", Action::Installed)])
    );
    let more = fixture.installed("one").join("references/more.md");
    assert_eq!(std::fs::read_to_string(more).unwrap(), "one");
    assert_eq!(
        fixture.install(COPY),
        named([("one", Action::Unchanged), ("two", Action::Unchanged)])
    );
    assert_eq!(entries(fixture.folder.path()), 2, "no staging folder stays");
}

#[test]
fn an_outdated_copy_is_updated_and_drops_files_the_source_dropped() {
    let fixture = Fixture::new();
    fixture.install(COPY);
    std::fs::remove_file(fixture.source("one").join("references/more.md")).unwrap();
    assert_eq!(fixture.states()[0].1, State::Outdated);
    assert_eq!(fixture.install(COPY)[0].1, Action::Updated);
    assert!(!fixture.installed("one").join("references/more.md").exists());
    assert_eq!(fixture.states()[0].1, State::Current);
}

#[test]
fn an_edited_copy_is_kept_until_overwriting_is_asked_for() {
    let fixture = Fixture::new();
    fixture.install(COPY);
    let edited = fixture.installed("one").join("references/more.md");
    std::fs::write(&edited, "mine").unwrap();
    // Also when the source moved on, which must not pass for "outdated".
    std::fs::write(fixture.source("one").join("new.md"), "new").unwrap();

    assert_eq!(fixture.states()[0].1, State::Edited);
    assert_eq!(fixture.install(COPY)[0].1, Action::KeptEdited);
    assert_eq!(fixture.install(LINK)[0].1, Action::KeptEdited);
    assert_eq!(fixture.uninstall()[0].1, Action::KeptEdited);
    assert_eq!(std::fs::read_to_string(&edited).unwrap(), "mine");

    assert_eq!(fixture.install(OVERWRITE)[0].1, Action::Updated);
    assert_eq!(std::fs::read_to_string(&edited).unwrap(), "one");
}

#[test]
fn an_edit_the_source_caught_up_with_stops_counting_as_one() {
    let fixture = Fixture::new();
    fixture.install(COPY);
    for folder in [fixture.installed("one"), fixture.source("one")] {
        std::fs::write(folder.join("new.md"), "new").unwrap();
    }
    assert_eq!(fixture.install(COPY)[0].1, Action::Updated);
    std::fs::write(fixture.source("one").join("new.md"), "newer").unwrap();
    assert_eq!(fixture.states()[0].1, State::Outdated);
}

#[test]
fn a_renamed_skill_stays_only_under_its_new_name() {
    for options in [COPY, LINK] {
        let fixture = Fixture::new();
        fixture.install(options);
        std::fs::remove_dir_all(fixture.source("two")).unwrap();
        fixture.write_skill("three", "metadata:\n  previous-names: two\n");
        let renamed = State::Renamed {
            to: "three".to_string(),
        };
        assert_eq!(fixture.states()[2], ("two".to_string(), renamed));
        assert_eq!(
            fixture.install(options),
            named([
                ("one", Action::Unchanged),
                ("three", Action::Installed),
                ("two", Action::Removed)
            ])
        );
        assert!(std::fs::symlink_metadata(fixture.installed("two")).is_err());
    }
}

#[test]
fn a_withdrawn_skill_is_removed_unless_edited() {
    let fixture = Fixture::new();
    fixture.install(COPY);
    std::fs::remove_dir_all(fixture.source("one")).unwrap();
    std::fs::remove_dir_all(fixture.source("two")).unwrap();
    std::fs::write(fixture.installed("two").join("SKILL.md"), "mine").unwrap();
    assert_eq!(
        fixture.states(),
        named([("one", State::Withdrawn), ("two", State::Edited)])
    );
    assert_eq!(
        fixture.install(COPY),
        named([("one", Action::Removed), ("two", Action::KeptEdited)])
    );
}

#[test]
fn what_someone_else_placed_is_never_touched() {
    let fixture = Fixture::new();
    // The user's own skill, and another plugin's copy, under our names.
    let own = fixture.installed("one");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("SKILL.md"), "mine").unwrap();
    fixture.install(COPY);
    let receipt = fixture.installed("two").join(receipt::Receipt::FILE);
    let text = std::fs::read_to_string(&receipt).unwrap();
    std::fs::write(&receipt, text.replace("\"demo\"", "\"other\"")).unwrap();

    // The other one still holds what we would install.
    let kept = named([("one", Action::KeptForeign), ("two", Action::Unchanged)]);
    assert_eq!(fixture.install(OVERWRITE), kept);
    let kept = named([("one", Action::KeptForeign), ("two", Action::KeptForeign)]);
    assert_eq!(fixture.uninstall(), kept);
    let text = std::fs::read_to_string(own.join("SKILL.md")).unwrap();
    assert_eq!(text, "mine");
}

#[test]
fn the_same_skill_from_elsewhere_is_told_from_a_stranger() {
    let fixture = Fixture::new();
    let checkout = fixture.root.path().join("checkout");
    let skill = checkout.join("skills/one");
    std::fs::create_dir_all(skill.join("references")).unwrap();
    let text = std::fs::read_to_string(fixture.source("one").join("SKILL.md")).unwrap();
    std::fs::write(skill.join("SKILL.md"), text.replace('\n', "\r\n")).unwrap();
    std::fs::write(skill.join("references/more.md"), "one").unwrap();
    let manifest = r#"{"name": "demo", "version": "0.9.0"}"#;
    std::fs::write(checkout.join("plugin.json"), manifest).unwrap();
    std::fs::create_dir_all(fixture.folder.path()).unwrap();
    directory_link::create(&crate::NativeHost, &skill, &fixture.installed("one")).unwrap();

    assert_eq!(fixture.states()[0].1, State::Provided);
    assert_eq!(fixture.install(OVERWRITE)[0].1, Action::Unchanged);
    assert_eq!(fixture.uninstall()[0].1, Action::KeptForeign);

    std::fs::write(skill.join("references/more.md"), "older").unwrap();
    let version = Some("0.9.0".to_string());
    assert_eq!(fixture.states()[0].1, State::OtherVersion { version });
    assert_eq!(fixture.install(OVERWRITE)[0].1, Action::KeptForeign);

    std::fs::write(checkout.join("plugin.json"), r#"{"name": "other"}"#).unwrap();
    assert_eq!(fixture.states()[0].1, State::Foreign);
    assert!(directory_link::is_link(
        &crate::NativeHost,
        &fixture.installed("one")
    ));
}

#[test]
fn a_link_to_another_place_is_not_ours() {
    let fixture = Fixture::new();
    let checkout = fixture.root.path().join("checkout/one");
    std::fs::create_dir_all(&checkout).unwrap();
    std::fs::create_dir_all(fixture.folder.path()).unwrap();
    directory_link::create(&crate::NativeHost, &checkout, &fixture.installed("one")).unwrap();
    assert_eq!(fixture.install(OVERWRITE)[0].1, Action::KeptForeign);
    assert!(directory_link::is_link(
        &crate::NativeHost,
        &fixture.installed("one")
    ));
}

#[test]
fn a_link_follows_the_source_and_uninstalling_leaves_the_source() {
    let fixture = Fixture::new();
    fixture.install(LINK);
    std::fs::write(fixture.source("one").join("new.md"), "new").unwrap();
    assert!(fixture.installed("one").join("new.md").exists());
    assert_eq!(fixture.states()[0].1, State::Current);
    assert_eq!(
        fixture.uninstall(),
        named([("one", Action::Removed), ("two", Action::Removed)])
    );
    assert!(fixture.source("one").join("SKILL.md").exists());
    assert_eq!(entries(fixture.folder.path()), 0);
}

#[test]
fn a_skill_changes_between_copy_and_link() {
    let fixture = Fixture::new();
    fixture.install(COPY);
    assert_eq!(fixture.install(LINK)[0].1, Action::Updated);
    assert!(directory_link::is_link(
        &crate::NativeHost,
        &fixture.installed("one")
    ));
    assert_eq!(fixture.install(COPY)[0].1, Action::Updated);
    assert!(!directory_link::is_link(
        &crate::NativeHost,
        &fixture.installed("one")
    ));
    assert!(fixture.source("one").join("SKILL.md").exists());
}

#[test]
fn a_skill_holding_a_link_is_refused_and_the_installed_one_stays() {
    let fixture = Fixture::new();
    let outward = fixture.source("one").join("out");
    directory_link::create(&crate::NativeHost, fixture.root.path(), &outward).unwrap();
    assert!(install(&fixture.plugin(), &fixture.folder, COPY).is_err());
    assert_eq!(entries(fixture.folder.path()), 0, "no staging folder stays");

    directory_link::remove(&crate::NativeHost, &outward).unwrap();
    fixture.install(COPY);
    directory_link::create(&crate::NativeHost, fixture.root.path(), &outward).unwrap();
    let error = install(&fixture.plugin(), &fixture.folder, COPY).unwrap_err();
    assert!(error.problem.contains("is a link"), "{error}");
    assert!(fixture.installed("one").join("SKILL.md").exists());
}

#[test]
fn a_workspace_holds_copies_and_nothing_leaves_it() {
    let fixture = Fixture::new();
    let root = fixture.root.path().join("workspace");
    assert!(SkillsFolder::of_workspace(&root).is_err());
    std::fs::create_dir(&root).unwrap();
    let folder = SkillsFolder::of_workspace(&root).unwrap();
    assert!(install(&fixture.plugin(), &folder, LINK).is_err());
    install(&fixture.plugin(), &folder, COPY).unwrap();
    assert!(root.join(".ai/skills/one/SKILL.md").exists());

    // A workspace can carry a link that leads out of it.
    let outside = fixture.root.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::remove_dir_all(root.join(".ai")).unwrap();
    directory_link::create(&crate::NativeHost, &outside, &root.join(".ai")).unwrap();
    assert!(install(&fixture.plugin(), &folder, COPY).is_err());
    assert!(uninstall(&fixture.plugin(), &folder, false).is_err());
    assert_eq!(entries(&outside), 0);
}

#[test]
fn every_tool_is_found_by_its_own_folder() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join(".gemini")).unwrap();
    for tool in Tool::ALL {
        assert!(!tool.is_present(home.path()), "{tool:?}");
        let folder = SkillsFolder::of_tool_in(tool, home.path());
        std::fs::create_dir_all(folder.path()).unwrap();
        assert!(tool.is_present(home.path()), "{tool:?}");
        assert_eq!(Tool::from_id(tool.id()), Some(tool));
    }
}
