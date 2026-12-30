use super::*;
use crate::infra::bus::ServiceRegistry;

#[test]
fn init_creates_the_save_directory() {
    let dir = std::env::temp_dir().join("bones-persistence-test-init");
    std::fs::remove_dir_all(&dir).ok();
    assert!(!dir.exists(), "test setup: directory must not pre-exist");

    let mut registry = ServiceRegistry::new();
    let mut ctx = ModuleContext::new(&mut registry);
    let mut persistence = Persistence::new(&dir, false);

    persistence
        .init(&mut ctx)
        .expect("creating a scratch directory should succeed");

    assert!(dir.is_dir());

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn init_is_fine_with_an_already_existing_directory() {
    let dir = std::env::temp_dir().join("bones-persistence-test-existing");
    std::fs::create_dir_all(&dir).unwrap();

    let mut registry = ServiceRegistry::new();
    let mut ctx = ModuleContext::new(&mut registry);
    let mut persistence = Persistence::new(&dir, false);

    persistence
        .init(&mut ctx)
        .expect("an already-existing directory is not an error");

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn name_is_persistence() {
    assert_eq!(Persistence::new("saves", false).name(), "persistence");
}

fn ready(dir: &std::path::Path, read_only: bool) -> Persistence {
    std::fs::remove_dir_all(dir).ok();
    let mut registry = ServiceRegistry::new();
    let mut ctx = ModuleContext::new(&mut registry);
    let mut persistence = Persistence::new(dir, read_only);
    persistence.init(&mut ctx).unwrap();
    persistence
}

fn load(persistence: &mut Persistence, sender: &str) -> Result<Vec<u8>, String> {
    let reply = persistence
        .respond(sender, &Request::Load.encode())
        .unwrap();
    Reply::decode(&reply).unwrap().into_state()
}

fn save(persistence: &mut Persistence, sender: &str, bytes: &[u8]) -> Result<(), String> {
    let reply = persistence
        .respond(sender, &Request::Save(bytes).encode())
        .unwrap();
    Reply::decode(&reply).unwrap().into_saved()
}

#[test]
fn each_sender_loads_what_it_saved_and_nothing_else() {
    let dir = std::env::temp_dir().join("bones-persistence-test-round-trip");
    let mut persistence = ready(&dir, false);

    assert_eq!(load(&mut persistence, "sprite_demo"), Ok(Vec::new()));
    assert_eq!(save(&mut persistence, "sprite_demo", b"level=3"), Ok(()));

    assert_eq!(
        load(&mut persistence, "sprite_demo"),
        Ok(b"level=3".to_vec())
    );
    assert_eq!(load(&mut persistence, "keyecho"), Ok(Vec::new()));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_sender_name_that_looks_like_a_path_is_rejected_not_traversed() {
    let dir = std::env::temp_dir().join("bones-persistence-test-traversal");
    let mut persistence = ready(&dir, false);

    assert!(save(&mut persistence, "../evil", b"nowhere").is_err());
    assert!(load(&mut persistence, "../evil").is_err());
    assert!(!dir.parent().unwrap().join("evil.bin").exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_sender_named_like_a_windows_device_is_rejected() {
    let dir = std::env::temp_dir().join("bones-persistence-test-device");
    let mut persistence = ready(&dir, false);

    for name in ["nul", "CON", "com1", "aux.old", "a:b"] {
        assert!(save(&mut persistence, name, b"lost").is_err(), "{name}");
        assert!(load(&mut persistence, name).is_err(), "{name}");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn read_only_mode_refuses_saves_but_still_loads() {
    let dir = std::env::temp_dir().join("bones-persistence-test-read-only");
    save(&mut ready(&dir, false), "sprite_demo", b"before").unwrap();
    let mut read_only = Persistence::new(&dir, true);

    let refused = save(&mut read_only, "sprite_demo", b"after").unwrap_err();

    assert!(refused.contains("read-only"), "got {refused}");
    assert_eq!(load(&mut read_only, "sprite_demo"), Ok(b"before".to_vec()));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_state_that_cannot_be_written_or_read_fails_and_is_logged() {
    use crate::infra::logging::RecordingSink;

    let dir = std::env::temp_dir().join("bones-persistence-test-unwritable");
    // A folder in the place of the file: reading and writing fail everywhere.
    std::fs::create_dir_all(dir.join("score.bin")).unwrap();
    let log = RecordingSink::new();
    let mut registry = ServiceRegistry::new();
    registry
        .provide(Logger::new(std::sync::Arc::new(log.clone())))
        .unwrap();
    let mut persistence = Persistence::new(&dir, false);
    persistence
        .init(&mut ModuleContext::new(&mut registry))
        .unwrap();

    assert!(save(&mut persistence, "score", b"12").is_err());
    assert!(load(&mut persistence, "score").is_err());

    let lines = format!("{:?}", log.records());
    assert!(lines.contains("'score' is not saved"), "got {lines}");
    assert!(lines.contains("'score' is not loaded"), "got {lines}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_payload_that_is_no_request_fails() {
    let dir = std::env::temp_dir().join("bones-persistence-test-malformed");
    let reply = ready(&dir, false).respond("notes", b"").unwrap();
    assert!(matches!(Reply::decode(&reply), Ok(Reply::Failed(_))));
    std::fs::remove_dir_all(&dir).ok();
}
