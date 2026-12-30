/// What a new project starts as. Every kind is a native application.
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

const WEB: Starter = Starter {
    module: "page",
    files: &[
        ("app/src/page.rs", include_str!("../templates/web/page.rs")),
        (
            "app/src/page.html",
            include_str!("../templates/web/page.html"),
        ),
    ],
    feature: Some("web"),
    imports: "use bones_engine::Kernel;

use crate::page::Page;
",
    calls: "        .web()
        .module(Page::default())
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

    /// What the application shows, or `None` for an empty window.
    pub fn starter(self) -> Option<&'static Starter> {
        match self {
            Self::App => None,
            Self::Game => Some(&GAME),
            Self::Egui => Some(&EGUI),
            Self::Web => Some(&WEB),
        }
    }

    /// The source of a starter extension for this kind, and its headless
    /// checks. It stands beside what the application shows: a floating panel,
    /// or a listener where a web page covers the whole window.
    pub fn extension(self) -> (&'static str, &'static str) {
        match self {
            Self::App | Self::Game | Self::Egui => (
                include_str!("../templates/extension/panel.rs"),
                include_str!("../templates/extension/panel_check.rs"),
            ),
            Self::Web => (
                include_str!("../templates/extension/listener.rs"),
                include_str!("../templates/extension/listener_check.rs"),
            ),
        }
    }

    /// The permissions the starter extension needs, as calls on
    /// `Permissions::none()`. Its headless checks state the same ones.
    pub fn extension_grants(self) -> &'static str {
        match self {
            Self::App | Self::Game | Self::Egui => ".ui()",
            Self::Web => ".subscribe([\"web/page-message\"])",
        }
    }
}

#[cfg(test)]
mod tests;
