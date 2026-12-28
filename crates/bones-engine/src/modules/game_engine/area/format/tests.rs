use super::*;

#[test]
fn prefab_inheritance_merges_components_and_replaces_arrays() {
    let area = AreaFile::parse(
        r#"{
      "api":1,"title":"test","spawn":[0,0],
      "prefabs":{
        "base":{"collider":[3,4],"components":{"score":{"value":3,"bonus":1}}},
        "mid":{"extends":"base","components":{"score":{"value":7}}},
        "king":{"extends":"mid","collider":[8,9]}
      }
    }"#,
    )
    .unwrap();
    let king = &area.prefabs["king"];
    assert_eq!(king.collider, [8.0, 9.0]);
    assert_eq!(
        king.components["score"],
        serde_json::json!({"value":7,"bonus":1})
    );
}

#[test]
fn missing_parents_and_cycles_are_rejected() {
    let missing =
        r#"{"api":1,"title":"test","spawn":[0,0],"prefabs":{"child":{"extends":"missing"}}}"#;
    assert!(AreaFile::parse(missing).unwrap_err().contains("missing"));
    let cycle = r#"{"api":1,"title":"test","spawn":[0,0],"prefabs":{"a":{"extends":"b"},"b":{"extends":"a"}}}"#;
    assert!(AreaFile::parse(cycle).unwrap_err().contains("cycle"));
}

/// `cargo xtask schemas` runs this with `BONES_WRITE_SCHEMAS` set to rewrite
/// the committed file; otherwise it fails while the file is stale.
#[test]
fn the_committed_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas/game-engine-area.schema.json");
    let schema = crate::modules::game_engine::area::schema_json();
    if std::env::var_os("BONES_WRITE_SCHEMAS").is_some() {
        std::fs::write(&path, &schema).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed.replace("\r\n", "\n") == schema,
        "schemas/game-engine-area.schema.json is stale: run cargo xtask schemas"
    );
}
