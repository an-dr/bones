use serde_json::json;

use super::lines;

#[test]
fn the_panel_lists_behaviours_components_and_long_values_cut() {
    let text = lines(&json!({
        "entity": 7,
        "position": [3.4, 5.0],
        "components": {"note": "x".repeat(200)},
        "gameplay": {"mode": "attack", "health": 2,
            "behaviours": [{"name": "state_machine", "detail": {"state": "strike"}}]},
        "events": [{"at": 1.25, "name": "game-behaviours.damage"}],
    }));
    for part in [
        "entity 7 at 3, 5",
        "mode attack, health 2",
        "strike",
        "...",
        "game-behaviours.damage",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(lines(&json!(null)).contains("nothing"));
}
