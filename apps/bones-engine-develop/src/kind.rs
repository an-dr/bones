/// What a new project starts as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    App,
    Game,
    Egui,
    Web,
    Embed,
}

const GAME_LIB: &str = include_str!("../templates/game/lib.rs");
const GAME_CHECK: &str = include_str!("../templates/game/check.rs");
const EGUI_LIB: &str = include_str!("../templates/egui/lib.rs");
const EGUI_CHECK: &str = include_str!("../templates/egui/check.rs");
const WEB_LIB: &str = include_str!("../templates/web/lib.rs");
const WEB_CHECK: &str = include_str!("../templates/web/check.rs");

impl Kind {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "app" => Some(Self::App),
            "game" => Some(Self::Game),
            "egui" => Some(Self::Egui),
            "web" => Some(Self::Web),
            "embed" => Some(Self::Embed),
            _ => None,
        }
    }

    /// The extension's source: its path under `templates/` and the
    /// compiled-in copy.
    pub fn extension(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::App => None,
            Self::Game | Self::Embed => Some(("game/lib.rs", GAME_LIB)),
            Self::Egui => Some(("egui/lib.rs", EGUI_LIB)),
            Self::Web => Some(("web/lib.rs", WEB_LIB)),
        }
    }

    /// The headless check of the extension, as `extension` gives it.
    pub fn check(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::App => None,
            Self::Game | Self::Embed => Some(("game/check.rs", GAME_CHECK)),
            Self::Egui => Some(("egui/check.rs", EGUI_CHECK)),
            Self::Web => Some(("web/check.rs", WEB_CHECK)),
        }
    }
}
