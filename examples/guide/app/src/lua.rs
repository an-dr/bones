//! docs/user-guide/extensions/lua.md

use bones_kernel::logging::Logger;
use bones_kernel::Kernel;

fn host(logger: Logger) -> bones_kernel::Result<()> {
    // guide: host
    use bones_kernel::lua::LuaHost;

    let lua = LuaHost::new(logger.clone()).guests_dir("guests");
    Kernel::new().module(lua).run()?;
    // guide: end
    Ok(())
}

fn reload(logger: Logger) {
    use bones_kernel::lua::LuaHost;

    // guide: reload
    let lua = LuaHost::new(logger.clone()).guests_dir("guests");
    let control = lua.control(); // cheap to clone; drives the same host
                                 // later, on F5:
    control.reload_all();
    // guide: end
}

fn permissions(logger: Logger) -> bones_kernel::lua::LuaHost {
    use bones_kernel::lua::LuaHost;

    // guide: permissions
    use bones_kernel::lua::Permissions;

    let lua = LuaHost::new(logger.clone())
        .guests_dir("guests")
        .permissions("greeter", Permissions::deny(["os/*"]));
    // guide: end
    lua
}
