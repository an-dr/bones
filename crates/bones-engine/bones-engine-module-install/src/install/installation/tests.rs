use std::path::{Path, PathBuf};

use super::*;
use crate::install::{is_registered, register, unregister};

/// Scratch locations, so nothing reaches the real desktop. On Windows the
/// classes key is a scratch registry key, removed again on drop.
struct Scratch {
    dir: tempfile::TempDir,
    #[cfg(windows)]
    classes_key: String,
}

impl Scratch {
    // `name` only distinguishes the Windows registry key.
    #[cfg_attr(not(windows), allow(unused_variables))]
    fn new(name: &str) -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            #[cfg(windows)]
            classes_key: format!(
                r"Software\BonesModuleDesktopTest-{name}-{}",
                std::process::id()
            ),
        }
    }

    fn locations(&self) -> Locations {
        #[cfg(windows)]
        return Locations {
            classes_key: self.classes_key.clone(),
            start_menu: self.dir.path().join("Programs"),
            desktop: self.dir.path().join("Desktop"),
            run_key: format!(r"{}\Run", self.classes_key),
        };
        #[cfg(target_os = "linux")]
        return Locations {
            data_home: self.dir.path().to_path_buf(),
            refresh_caches: false,
            config_home: self.dir.path().join("config"),
        };
    }

    /// An executable that exists, so registering it is allowed.
    fn installed(&self) -> PathBuf {
        let executable = self.dir.path().join("app").join("sample.exe");
        std::fs::create_dir_all(executable.parent().unwrap()).unwrap();
        std::fs::write(&executable, b"binary").unwrap();
        executable
    }
}

#[cfg(windows)]
impl Drop for Scratch {
    fn drop(&mut self) {
        let application = Integration {
            executable: PathBuf::new(),
            ..integration(Path::new(""))
        };
        let _ = unregister(&application, &self.locations());
    }
}

fn integration(executable: &Path) -> Integration<'static> {
    Integration {
        id: "bones-module-install-sample",
        name: "BonesModuleDesktopSample",
        comment: "A sample application",
        open_label: Some("Open in Sample"),
        categories: "Development;",
        executable: executable.to_path_buf(),
        icon_png: b"\x89PNG not really",
    }
}

#[test]
fn uninstall_removes_only_a_recognized_installation() {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path().join("app");
    std::fs::create_dir_all(directory.join("1.0.0")).unwrap();
    std::fs::write(directory.join("1.0.0").join("app.exe"), b"app").unwrap();
    let identity = AppIdentity {
        install_dir_name: ".unused",
        install_env_var: "BONES_UNINSTALL_TEST_DIR",
        launcher_stem: "safe-launcher",
        app_stem: "app",
    };
    std::env::set_var(identity.install_env_var, &directory);
    let installation = Installation::new(InstallConfig::new(
        identity,
        ReleaseSource::Url(String::new()),
        "1.0.0",
    ));

    assert!(installation
        .uninstall()
        .unwrap_err()
        .contains("not an installation"));
    assert!(directory.join("1.0.0").exists());
    std::fs::write(directory.join(identity.launcher_exe()), b"launcher").unwrap();
    assert_eq!(installation.uninstall(), Ok(true));
    assert!(!directory.exists());
    assert_eq!(installation.uninstall(), Ok(false));
    std::env::remove_var(identity.install_env_var);
}

#[test]
fn registers_reads_back_and_unregisters() {
    let scratch = Scratch::new("direct");
    let app = integration(&scratch.installed());
    let locations = scratch.locations();

    register(&app, &locations).unwrap();
    assert!(is_registered(&app, &locations));
    unregister(&app, &locations).unwrap();
    assert!(!is_registered(&app, &locations));
}

#[test]
fn registering_without_an_open_label_removes_an_earlier_folder_action() {
    let scratch = Scratch::new("no-open");
    let with_action = integration(&scratch.installed());
    let without_action = Integration {
        open_label: None,
        ..with_action.clone()
    };
    let locations = scratch.locations();

    register(&with_action, &locations).unwrap();
    assert!(!is_registered(&without_action, &locations));
    register(&without_action, &locations).unwrap();
    assert!(is_registered(&without_action, &locations));
    assert!(!is_registered(&with_action, &locations));
}
