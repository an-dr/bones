use std::path::Path;
use std::process::Command;

use bones_engine_build::NativeBuild;
use bones_engine_execs::Spec;

#[test]
fn generated_app_and_launcher_build_and_install_together() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let path = |name: &str| {
        repository
            .join("crates")
            .join(name)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let spec = Spec::new(
        "generated-probe",
        "Generated Probe",
        format!(
            "bones-engine = {{ path = \"{}\", default-features = false, features = [\"presentation\", \"install\"] }}",
            path("bones-engine")
        ),
        format!("bones-engine-execs = {{ path = \"{}\" }}", path("bones-engine-execs")),
    )
    .unwrap();
    let project = tempfile::tempdir().unwrap();
    for file in spec.files() {
        let destination = project.path().join(file.path);
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::write(destination, file.contents).unwrap();
    }
    let artifacts = NativeBuild::new(
        project.path(),
        "generated-probe-app",
        "generated-probe-launcher",
    )
    .env("CARGO_TARGET_DIR", project.path().join("target"))
    .run()
    .unwrap();
    assert!(artifacts.app.is_file());
    assert!(artifacts.launcher.is_file());
    let version = Command::new(&artifacts.app)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("generated-probe 0.1.0"));

    let install = project.path().join("installed");
    let result = Command::new(&artifacts.app)
        .arg("--install")
        .env("GENERATED_PROBE_INSTALL_DIR", &install)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(install.join(executable("generated-probe")).is_file());
    assert!(install
        .join("0.1.0")
        .join(executable("generated-probe-app"))
        .is_file());
}

fn executable(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}
