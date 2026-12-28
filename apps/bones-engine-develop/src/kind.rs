/// What a new project starts as. The kind `web` puts its page into a WASM
/// extension; the others are native applications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    App,
    Game,
    Egui,
    Web,
}

/// What a kind adds to the bare application.
pub struct Starter {
    /// The module of the application that holds it, as `main.rs` declares it.
    pub module: &'static str,
    /// Its files, by their path in the project.
    pub files: &'static [(&'static str, &'static str)],
    /// The feature of `bones-engine` it needs, if any.
    pub feature: Option<&'static str>,
    /// What `app.rs` imports for it.
    pub imports: &'static str,
    /// The calls that compose it, each on a line of its own.
    pub calls: &'static str,
}

const GAME: Starter = Starter {
    module: "game",
    files: &[("app/src/game.rs", include_str!("../templates/game/game.rs"))],
    feature: Some("game"),
    imports: "use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::GameEngine;
use bones_engine::Kernel;

use crate::game::{Game, BINDINGS};
",
    calls: "        .game_engine(GameEngine::new().actions(InputActions::new(BINDINGS)?))
        .module(Game::default())
",
};

const EGUI: Starter = Starter {
    module: "screen",
    files: &[(
        "app/src/screen.rs",
        include_str!("../templates/egui/screen.rs"),
    )],
    feature: None,
    imports: "use bones_engine::ui::ViewModule;
use bones_engine::Kernel;

use crate::screen::Screen;
",
    calls: "        .module(ViewModule::new(\"screen\", Screen::default()))
",
};

impl Kind {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "app" => Some(Self::App),
            "game" => Some(Self::Game),
            "egui" => Some(Self::Egui),
            "web" => Some(Self::Web),
            _ => None,
        }
    }

    /// What the application itself shows, or `None` for an empty window.
    pub fn starter(self) -> Option<&'static Starter> {
        match self {
            Self::App | Self::Web => None,
            Self::Game => Some(&GAME),
            Self::Egui => Some(&EGUI),
        }
    }

    /// The source of a starter extension for this kind, and its headless
    /// checks. It is a floating panel beside what the application shows, or the
    /// page of the kind `web`.
    pub fn extension(self) -> (&'static str, &'static str) {
        match self {
            Self::App | Self::Game | Self::Egui => (
                include_str!("../templates/extension/panel.rs"),
                include_str!("../templates/extension/panel_check.rs"),
            ),
            Self::Web => (
                include_str!("../templates/web/lib.rs"),
                include_str!("../templates/web/check.rs"),
            ),
        }
    }
}

#[cfg(test)]
mod tests;
