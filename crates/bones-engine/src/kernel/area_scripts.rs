//! An area's `init.lua` runs on the Lua host. The area part knows only its
//! own `Scripts` trait and the host knows no area, so they meet here.

use crate::modules::lua::LuaControl;
use bones_engine_module_game_engine::area::Scripts;

impl Scripts for LuaControl {
    fn start(&self, area: &str) {
        LuaControl::start(self, area);
    }

    fn stop(&self, area: &str) {
        LuaControl::stop(self, area);
    }
}
