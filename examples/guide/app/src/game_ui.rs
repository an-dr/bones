//! Snippets of Docs: Game UI

use bones_engine::game_engine::GameEngine;

// guide: gauge
use bones_engine::game_engine::ui::{Canvas, Rect, Widget};

struct Gauge;

impl Widget for Gauge {
    fn measure(&self, _params: &serde_json::Value) -> (f32, f32) {
        (100.0, 12.0)
    }

    fn draw(&self, params: &serde_json::Value, canvas: &mut Canvas<'_, '_>) {
        let full = params["value"]
            .as_str()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        canvas.fill(Rect::new(0, 0, full, canvas.height()), "accent");
    }
}
// guide: end

fn register() -> Result<GameEngine, String> {
    // guide: register
    let engine = GameEngine::new().ui().widget("gauge", Gauge)?;
    // guide: end
    Ok(engine)
}

#[cfg(test)]
mod tests {
    const PAUSE: &str = r#"{
        "root": {"type": "column", "children": [
            {"type": "label", "text": "Paused"},
            {"type": "button", "text": "Resume", "action": "resume"}
        ]}
    }"#;

    // guide: test
    use bones_engine::game_engine::ui::Ui;

    #[test]
    fn the_pause_menu_focuses_resume() {
        let mut ui = Ui::from_json(PAUSE).unwrap();
        let dump = ui.layout_dump(800, 600);
        assert!(dump.contains(r#"button "Resume" [action=resume] focused"#));
    }
    // guide: end
}
