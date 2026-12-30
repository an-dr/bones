//! Snippets of Docs: Lua guests

use bones_engine::logging::Logger;
use bones_engine::Kernel;

fn host(logger: Logger) -> bones_engine::Result<()> {
    // guide: host
    use bones_engine::lua::{LuaHost, Permissions};

    let lua = LuaHost::new(logger.clone())
        .guests_dir("guests")
        .default_permissions(Permissions::all()); // guests you wrote yourself
    Kernel::new().module(lua).run()?;
    // guide: end
    Ok(())
}

fn reload(logger: Logger) {
    use bones_engine::lua::LuaHost;

    // guide: reload
    let lua = LuaHost::new(logger.clone()).guests_dir("guests"); // and its permissions
    let control = lua.control(); // cheap to clone; drives the same host
                                 // later, on F5:
    control.reload_all();
    // guide: end
}

fn permissions(logger: Logger) -> bones_engine::lua::LuaHost {
    use bones_engine::lua::LuaHost;

    // guide: permissions
    use bones_engine::lua::Permissions;

    let lua = LuaHost::new(logger.clone())
        .guests_dir("guests")
        .permissions("greeter", Permissions::none().ui().saved_state());
    // guide: end
    lua
}
