//! The game engine: the parts a 2D game needs, composed as one unit
//! (ADR-059).
//!
//! - [`core`]: the simulation — entities, collision, tilemaps, sprite
//!   animation (ADR-019).
//! - [`ui`]: game screens as data (ADR-056), with the `game-ui` feature.
//! - [`input`]: input actions with rebinding, with the `game-input` feature.
//! - [`effects`]: screen fades and particles, with the `game-effects` feature.
//! - [`gameplay`]: behaviours configured per entity (ADR-057), with the
//!   `gameplay` feature.
//! - [`area`]: areas as data with optional scripts (ADR-058), with the
//!   `area` feature.
//!
//! [`GameEngine`] registers the parts an application picks, in the order
//! they depend on each other. Each part stays a module on its own bus
//! endpoint (`game-core`, `gameplay`, `area`, `game-ui`), so messages keep
//! naming the part that sent them.

use crate::infra::bus::Module;

#[cfg(feature = "area")]
pub(crate) use bones_engine_game_area as area;
pub(crate) use bones_engine_game_components as components;
pub(crate) use bones_engine_game_core as core;
#[cfg(feature = "game-effects")]
pub(crate) mod effects;
#[cfg(feature = "gameplay")]
pub(crate) use bones_engine_game_gameplay as gameplay;
#[cfg(feature = "game-input")]
pub(crate) mod input;
#[cfg(feature = "game-inspector")]
pub(crate) use bones_engine_game_inspector as inspector;
#[cfg(feature = "game-states")]
pub(crate) mod states;
#[cfg(feature = "game-ui")]
pub(crate) mod ui;

/// The parts of the game engine an application uses. Register it with
/// the kernel's `.game_engine(...)`:
///
/// ```ignore
/// Kernel::new()
///     .window("My game", 800, 600)
///     .game_engine(
///         GameEngine::new()
///             .gameplay()
///             .areas(Areas::new("areas").assets("assets").controller("session"))
///             .ui(),
///     )
/// ```
pub struct GameEngine {
    core: core::GameCore,
    #[cfg(feature = "game-input")]
    actions: Option<input::InputActions>,
    #[cfg(feature = "game-effects")]
    effects: Option<effects::Effects>,
    #[cfg(feature = "gameplay")]
    gameplay: Option<gameplay::Gameplay>,
    #[cfg(feature = "area")]
    areas: Option<area::Areas>,
    #[cfg(feature = "game-states")]
    states: Option<states::States>,
    #[cfg(feature = "game-inspector")]
    inspector: Option<inspector::Inspector>,
    #[cfg(feature = "game-ui")]
    ui: Option<ui::GameUi>,
}

impl GameEngine {
    /// The simulation alone.
    pub fn new() -> Self {
        Self {
            core: core::GameCore::new(),
            #[cfg(feature = "game-input")]
            actions: None,
            #[cfg(feature = "game-effects")]
            effects: None,
            #[cfg(feature = "gameplay")]
            gameplay: None,
            #[cfg(feature = "area")]
            areas: None,
            #[cfg(feature = "game-states")]
            states: None,
            #[cfg(feature = "game-inspector")]
            inspector: None,
            #[cfg(feature = "game-ui")]
            ui: None,
        }
    }

    /// Replaces the default simulation with one configured by the caller.
    pub fn core(mut self, core: core::GameCore) -> Self {
        self.core = core;
        self
    }

    /// Registers the native representation of a named JSON component.
    pub fn register_component<T: serde::de::DeserializeOwned + Send + Sync + 'static>(
        mut self,
        name: &str,
    ) -> Result<Self, String> {
        self.core.components_mut().register::<T>(name)?;
        Ok(self)
    }

    /// Shared component service, also usable for offline area checks.
    pub fn component_service(&self) -> components::ComponentService {
        self.core.component_service()
    }

    /// Adds the state stack, configured by the caller.
    #[cfg(feature = "game-states")]
    pub fn states(mut self, states: states::States) -> Self {
        self.states = Some(states);
        self
    }

    /// Adds the inspector, for looking into the running game.
    #[cfg(feature = "game-inspector")]
    pub fn inspector(mut self, inspector: inspector::Inspector) -> Self {
        self.inspector = Some(inspector);
        self
    }

    /// Adds input actions, configured by the caller.
    #[cfg(feature = "game-input")]
    pub fn actions(mut self, actions: input::InputActions) -> Self {
        self.actions = Some(actions);
        self
    }

    /// Adds screen fades and particles.
    #[cfg(feature = "game-effects")]
    pub fn effects(mut self) -> Self {
        if self.effects.is_none() {
            self.effects = Some(effects::Effects::new());
        }
        self
    }

    /// Registers a native named effect.
    #[cfg(feature = "game-effects")]
    pub fn effect<F>(mut self, name: &str, factory: F) -> Result<Self, String>
    where
        F: Fn() -> Box<dyn effects::Effect> + Send + Sync + 'static,
    {
        self.effects
            .get_or_insert_with(effects::Effects::new)
            .effect(name, Box::new(factory))?;
        Ok(self)
    }

    /// Adds gameplay behaviours.
    #[cfg(feature = "gameplay")]
    pub fn gameplay(mut self) -> Self {
        if self.gameplay.is_none() {
            let gameplay = gameplay::Gameplay::new();
            self.describe(&gameplay);
            self.gameplay = Some(gameplay);
        }
        self
    }

    /// Registers a native behaviour for a component name, replacing a
    /// built-in one of that name.
    #[cfg(feature = "gameplay")]
    pub fn behaviour<F>(mut self, name: &str, factory: F) -> Result<Self, String>
    where
        F: Fn() -> Box<dyn gameplay::Behaviour> + Send + Sync + 'static,
    {
        self = self.gameplay();
        let mut gameplay = self.gameplay.take().unwrap_or_default();
        let registered = gameplay.behaviour(name, Box::new(factory));
        self.describe(&gameplay);
        self.gameplay = Some(gameplay);
        registered.map(|()| self)
    }

    /// Lets the component store reject parameters a behaviour would reject.
    #[cfg(feature = "gameplay")]
    fn describe(&mut self, gameplay: &gameplay::Gameplay) {
        for (name, check) in gameplay.validators() {
            self.core.components_mut().set_schema(&name, check);
        }
    }

    /// Adds the area loader, configured by the caller, and the gameplay
    /// behaviours it declares actors to.
    #[cfg(feature = "area")]
    pub fn areas(mut self, areas: area::Areas) -> Self {
        self.areas = Some(areas.components(self.core.component_service()));
        self.gameplay()
    }

    /// Adds game screens. Needs a window.
    #[cfg(feature = "game-ui")]
    pub fn ui(mut self) -> Self {
        if self.ui.is_none() {
            self.ui = Some(ui::GameUi::new());
        }
        self
    }

    /// Adds game screens with a node type of the game's own.
    #[cfg(feature = "game-ui")]
    pub fn widget(mut self, name: &str, widget: impl ui::Widget + 'static) -> Result<Self, String> {
        self.ui = Some(self.ui.take().unwrap_or_default().widget(name, widget)?);
        Ok(self)
    }

    /// The parts as modules, in registration order: the simulation first,
    /// then input actions and effects, then gameplay and areas, which act on it, and
    /// screens last, so they
    /// draw above the scene and are offered input first.
    pub fn into_modules(self) -> Vec<Box<dyn Module>> {
        // Only mutated when a feature adds parts.
        #[allow(unused_mut)]
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(self.core)];
        #[cfg(feature = "game-states")]
        if let Some(states) = self.states {
            modules.push(Box::new(states));
        }
        #[cfg(feature = "game-input")]
        if let Some(actions) = self.actions {
            modules.push(Box::new(actions));
        }
        #[cfg(feature = "game-effects")]
        if let Some(effects) = self.effects {
            modules.push(Box::new(effects));
        }
        #[cfg(feature = "gameplay")]
        if let Some(gameplay) = self.gameplay {
            modules.push(Box::new(gameplay));
        }
        #[cfg(feature = "area")]
        if let Some(areas) = self.areas {
            modules.push(Box::new(areas));
        }
        #[cfg(feature = "game-inspector")]
        if let Some(inspector) = self.inspector {
            modules.push(Box::new(inspector));
        }
        #[cfg(feature = "game-ui")]
        if let Some(ui) = self.ui {
            modules.push(Box::new(ui));
        }
        modules
    }
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
