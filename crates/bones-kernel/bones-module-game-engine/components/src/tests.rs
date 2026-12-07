use super::ComponentStore;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Score {
    value: u32,
}

#[test]
fn arbitrary_components_can_be_queried_and_removed() {
    let mut store = ComponentStore::default();
    store.set(3, "score", json!({"value": 3})).unwrap();
    store.set(4, "score", json!({"value": 4})).unwrap();
    assert_eq!(store.get(3, "score"), Some(&json!({"value": 3})));
    assert_eq!(store.components(3).count(), 1);
    assert_eq!(store.entities_with("score").count(), 2);
    store.remove(3, "score");
    assert!(store.get(3, "score").is_none());
    store.remove_entity(4);
    assert_eq!(store.entities_with("score").count(), 0);
}

#[test]
fn registration_and_replacement_are_atomic_on_parse_errors() {
    let mut store = ComponentStore::default();
    store.set(1, "score", json!({"value": 3})).unwrap();
    store.set(2, "score", json!({"value": "bad"})).unwrap();
    assert!(store.register::<Score>("score").is_err());
    assert!(store.get_typed::<Score>(1, "score").is_none());
    store.remove(2, "score");
    store.register::<Score>("score").unwrap();
    assert_eq!(store.get_typed::<Score>(1, "score").unwrap().value, 3);
    assert!(store.set(1, "score", json!({"value": "bad"})).is_err());
    assert_eq!(store.get_typed::<Score>(1, "score").unwrap().value, 3);
    assert_eq!(store.get(1, "score"), Some(&json!({"value": 3})));
    assert!(store.register::<Score>("score").is_err());
}
