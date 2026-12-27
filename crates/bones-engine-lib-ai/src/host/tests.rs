use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::memory::MemoryHost;
use super::{Host, PathStyle};
use crate::{
    read_sections_with, remove_section_with, set_section_with, Action, Lifetime, Method, Request,
    Response, Section, Setup, State, Target, Tool,
};

fn populate(host: &MemoryHost, style: PathStyle) -> (String, String, String) {
    let (home, plugin, workspace) = match style {
        PathStyle::Windows => (
            r"C:\Users\alice".to_string(),
            r"C:\Apps\demo-plugin".to_string(),
            r"C:\Work\project".to_string(),
        ),
        PathStyle::Posix => (
            "/home/alice".to_string(),
            "/opt/demo-plugin".to_string(),
            "/work/project".to_string(),
        ),
    };
    let join = |a: &str, b: &str| crate::portable_path::join(a, b, style);
    host.create_dir_all(&join(&home, ".claude")).unwrap();
    host.create_dir_all(&workspace).unwrap();
    host.create_dir_all(&join(&plugin, "skills/one")).unwrap();
    host.write_bytes(
        &join(&plugin, "plugin.json"),
        br#"{"name": "demo", "version": "1.0.0", "description": "Demo"}"#,
    )
    .unwrap();
    host.write_bytes(
        &join(&plugin, "skills/one/SKILL.md"),
        b"---\nname: one\ndescription: Use one.\n---\nBody\n",
    )
    .unwrap();
    host.write_bytes(
        &join(&plugin, "mcp.json"),
        br#"{"mcpServers": {"srv": {"type": "stdio", "command": "demo-mcp"}}}"#,
    )
    .unwrap();
    (home, plugin, workspace)
}

#[test]
fn full_lifecycle_works_in_memory_for_both_windows_and_posix_paths() {
    for style in [PathStyle::Windows, PathStyle::Posix] {
        let home_root = match style {
            PathStyle::Windows => r"C:\Users\alice",
            PathStyle::Posix => "/home/alice",
        };
        let host = Arc::new(MemoryHost::new(style, home_root, true));
        let (_home, plugin, workspace) = populate(&host, style);

        let setup = Setup::with_host(host.clone())
            .plugin(&plugin)
            .workspace(&workspace);

        let Response::Description(desc) = setup.perform(&Request::Describe {}) else {
            panic!("expected description");
        };
        assert_eq!(desc.plugins.len(), 1);
        assert!(desc.tools.iter().any(|t| t.id == "claude" && t.present));

        let Response::Changed(changed) = setup.perform(&Request::Install {
            plugins: vec!["demo".into()],
            targets: vec![Target::Tool(Tool::ClaudeCode), Target::Workspace],
            method: Method::Copy,
            overwrite_edited: false,
        }) else {
            panic!("expected changed");
        };
        assert!(changed.iter().all(|o| o.error.is_none()));
        assert_eq!(changed[0].skills[0].action, Action::Installed);
        assert_eq!(changed[0].servers[0].action, Action::Installed);
        assert_eq!(changed[1].skills[0].action, Action::Installed);

        let Response::Installed(inspected) = setup.perform(&Request::Inspect {
            plugins: None,
            targets: None,
        }) else {
            panic!("expected installed");
        };
        assert_eq!(inspected[0].skills[0].state, State::Current);
        assert_eq!(inspected[0].servers[0].state, State::Current);

        let agents = PathBuf::from(crate::portable_path::join(&workspace, "AGENTS.md", style));
        let section = Section {
            id: "note".into(),
            lifetime: Lifetime::Temporary,
            text: "Temp note".into(),
        };
        assert_eq!(
            set_section_with(host.as_ref(), &agents, &section).unwrap(),
            Action::Installed
        );
        assert_eq!(read_sections_with(host.as_ref(), &agents).unwrap().len(), 2);
        assert_eq!(
            remove_section_with(host.as_ref(), &agents, "note").unwrap(),
            Action::Removed
        );
    }
}

#[test]
fn unsupported_links_fail_cleanly_while_copy_still_works() {
    let host = Arc::new(MemoryHost::new(
        PathStyle::Windows,
        r"C:\Users\alice",
        false,
    ));
    let (_home, plugin, workspace) = populate(&host, PathStyle::Windows);
    let setup = Setup::with_host(host).plugin(&plugin).workspace(&workspace);

    let Response::Changed(link_res) = setup.perform(&Request::Install {
        plugins: vec!["demo".into()],
        targets: vec![Target::Tool(Tool::ClaudeCode)],
        method: Method::Link,
        overwrite_edited: false,
    }) else {
        panic!("expected changed");
    };
    assert!(link_res[0]
        .error
        .as_deref()
        .is_some_and(|e| e.contains("not supported")));

    let Response::Changed(copy_res) = setup.perform(&Request::Install {
        plugins: vec!["demo".into()],
        targets: vec![Target::Tool(Tool::ClaudeCode)],
        method: Method::Copy,
        overwrite_edited: false,
    }) else {
        panic!("expected changed");
    };
    assert!(copy_res[0].error.is_none());
    assert_eq!(copy_res[0].skills[0].action, Action::Installed);

    // Requesting a link over an existing copy on a no-link host must leave the
    // installed copy intact (HI.1).
    let Response::Changed(link_over_copy) = setup.perform(&Request::Install {
        plugins: vec!["demo".into()],
        targets: vec![Target::Tool(Tool::ClaudeCode)],
        method: Method::Link,
        overwrite_edited: false,
    }) else {
        panic!("expected changed");
    };
    assert!(link_over_copy[0]
        .error
        .as_deref()
        .is_some_and(|e| e.contains("not supported")));
    let Response::Installed(after) = setup.perform(&Request::Inspect {
        plugins: Some(vec!["demo".into()]),
        targets: Some(vec![Target::Tool(Tool::ClaudeCode)]),
    }) else {
        panic!("expected installed");
    };
    assert_eq!(after[0].skills[0].state, State::Current);
    assert_eq!(after[0].skills[0].method, Some(Method::Copy));
}

#[test]
fn content_hash_sorts_by_path_component_not_raw_bytes() {
    let host = MemoryHost::new(PathStyle::Posix, "/home/alice", true);
    host.create_dir_all("/skill/scripts").unwrap();
    host.create_dir_all("/skill/scripts-old").unwrap();
    host.write_bytes("/skill/scripts/a.sh", b"new").unwrap();
    host.write_bytes("/skill/scripts-old/a.sh", b"old").unwrap();

    let files = crate::content_hash::files(&host, Path::new("/skill")).unwrap();
    // Component ordering puts `scripts/a.sh` before `scripts-old/a.sh`,
    // matching PathBuf ordering in v7 (`'-'` < `'/'` would invert this).
    assert_eq!(files, vec!["scripts/a.sh", "scripts-old/a.sh"]);
}

#[test]
fn edit_write_copies_permissions_before_writing_content() {
    use std::sync::Mutex;

    struct RecordingHost {
        inner: MemoryHost,
        ops: Mutex<Vec<&'static str>>,
    }

    impl Host for RecordingHost {
        fn path_style(&self) -> PathStyle {
            self.inner.path_style()
        }
        fn home_dir(&self) -> Option<String> {
            self.inner.home_dir()
        }
        fn stat(&self, path: &str) -> crate::host::HostResult<Option<crate::host::EntryKind>> {
            self.inner.stat(path)
        }
        fn symlink_stat(
            &self,
            path: &str,
        ) -> crate::host::HostResult<Option<crate::host::EntryKind>> {
            self.inner.symlink_stat(path)
        }
        fn read_bytes(&self, path: &str) -> crate::host::HostResult<Vec<u8>> {
            self.inner.read_bytes(path)
        }
        fn write_bytes(&self, path: &str, content: &[u8]) -> crate::host::HostResult<()> {
            self.ops.lock().unwrap().push(if content.is_empty() {
                "create-empty"
            } else {
                "write-content"
            });
            self.inner.write_bytes(path, content)
        }
        fn copy_permissions(&self, from: &str, to: &str) -> crate::host::HostResult<()> {
            self.ops.lock().unwrap().push("copy-permissions");
            self.inner.copy_permissions(from, to)
        }
        fn create_dir_all(&self, path: &str) -> crate::host::HostResult<()> {
            self.inner.create_dir_all(path)
        }
        fn read_dir(&self, path: &str) -> crate::host::HostResult<Vec<crate::host::DirEntry>> {
            self.inner.read_dir(path)
        }
        fn remove_file(&self, path: &str) -> crate::host::HostResult<()> {
            self.inner.remove_file(path)
        }
        fn remove_dir(&self, path: &str) -> crate::host::HostResult<()> {
            self.inner.remove_dir(path)
        }
        fn remove_dir_all(&self, path: &str) -> crate::host::HostResult<()> {
            self.inner.remove_dir_all(path)
        }
        fn rename(&self, from: &str, to: &str) -> crate::host::HostResult<()> {
            self.ops.lock().unwrap().push("rename");
            self.inner.rename(from, to)
        }
        fn canonicalize(&self, path: &str) -> crate::host::HostResult<String> {
            self.inner.canonicalize(path)
        }
        fn absolute(&self, path: &str) -> crate::host::HostResult<String> {
            self.inner.absolute(path)
        }
        fn read_link(&self, path: &str) -> crate::host::HostResult<Option<String>> {
            self.inner.read_link(path)
        }
    }

    let host = RecordingHost {
        inner: MemoryHost::new(PathStyle::Posix, "/home/alice", true),
        ops: Mutex::new(Vec::new()),
    };
    host.inner
        .write_bytes("/home/alice/.claude.json", b"{}")
        .unwrap();
    crate::edit::write(
        &host,
        Path::new("/home/alice/.claude.json"),
        "{\"ok\":true}",
    )
    .unwrap();
    assert_eq!(
        *host.ops.lock().unwrap(),
        vec![
            "create-empty",
            "copy-permissions",
            "write-content",
            "rename"
        ]
    );
}

#[cfg(unix)]
#[test]
fn copy_install_preserves_executable_bit_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let plugin = dir.path().join("plugin");
    let skill = plugin.join("skills").join("demo");
    let script = skill.join("run.sh");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(
        plugin.join("plugin.json"),
        r#"{"name":"demo","version":"1.0.0","description":"Demo"}"#,
    )
    .unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: demo\ndescription: Demo\n---\n",
    )
    .unwrap();
    std::fs::write(&script, "#!/bin/sh\necho hi\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let setup = Setup::new().home(&home).plugin(&plugin);
    let Response::Changed(res) = setup.perform(&Request::Install {
        plugins: vec!["demo".into()],
        targets: vec![Target::Tool(Tool::ClaudeCode)],
        method: Method::Copy,
        overwrite_edited: false,
    }) else {
        panic!("expected changed");
    };
    assert!(res[0].error.is_none());
    let installed_script = home.join(".claude/skills/demo/run.sh");
    let mode = std::fs::metadata(&installed_script)
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0o111, "executable bit was lost: {mode:o}");
}
