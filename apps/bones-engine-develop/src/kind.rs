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

    /// The extension's source.
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::App => None,
            Self::Game | Self::Embed => Some(GAME_LIB),
            Self::Egui => Some(EGUI_LIB),
            Self::Web => Some(WEB_LIB),
        }
    }

    /// The headless check of the extension.
    pub fn check(self) -> Option<&'static str> {
        match self {
            Self::App => None,
            Self::Game | Self::Embed => Some(GAME_CHECK),
            Self::Egui => Some(EGUI_CHECK),
            Self::Web => Some(WEB_CHECK),
        }
    }
}
