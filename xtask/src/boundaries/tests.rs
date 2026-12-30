use super::*;
use crate::process::repo_root;

fn found(module: &str, text: &str) -> Vec<(usize, String)> {
    let module: Vec<String> = module.split("::").map(str::to_string).collect();
    violations_in(&module, text).unwrap()
}

#[test]
fn the_repository_keeps_its_boundaries() {
    check(&repo_root()).unwrap();
}

#[test]
fn a_module_names_itself_and_infra() {
    let text = "use crate::infra::bus::Bus;\n\
                use crate::modules::tray::icon::Icon;\n\
                use super::sdl_tray::SdlTray;\n\
                use bones_engine_messages::tray::Menu;\n\
                pub(crate) fn f() {}\n";
    assert_eq!(found("modules::tray::tray_module", text), []);
}

#[test]
fn a_module_naming_another_is_refused_with_its_line() {
    let text = "use std::fmt;\nuse crate::modules::lua::LuaControl;\n";
    assert_eq!(
        found("modules::tray::icon", text),
        [(
            2,
            "`modules::tray` names `crate::modules::lua::LuaControl`".to_string()
        )]
    );
}

#[test]
fn a_violation_cannot_hide() {
    for text in [
        "use crate::{infra::bus, modules::{lua::LuaControl}};",
        "use super::super::lua::LuaControl;",
        "use super::super::{lua as other};",
        "fn f() { println!(\"{}\", crate::modules::lua::NAME); }",
        "mod inner { use super::super::super::lua::LuaControl; }",
        "use crate::*;",
        "use crate::lua::LuaControl;",
        "use crate::support::watch::Watcher;",
        "impl crate::kernel::Part for X {}",
        "struct S { lua: crate::modules::lua::LuaControl }",
        "fn f(lua: super::super::lua::LuaControl) {}",
        "fn f<T: crate::modules::lua::Script>() {}",
        "fn f() -> S { S { lua: crate::modules::lua::NAME } }",
        "use crate as engine;",
    ] {
        assert_eq!(found("modules::tray::icon", text).len(), 1, "{text}");
    }
}

#[test]
fn game_parts_share_infra_and_components_only() {
    let text = "use crate::infra::bus::Bus;\n\
                use crate::modules::game_engine::components::ComponentService;\n\
                use super::loader::Loader;\n";
    assert_eq!(found("modules::game_engine::area::module", text), []);
    for text in [
        "use crate::modules::game_engine::behaviours::Actors;",
        "use super::super::core::GameCore;",
        "use crate::modules::game_engine::GameEngine;",
        "use crate::modules::lua::LuaControl;",
    ] {
        let from = "modules::game_engine::area::module";
        assert_eq!(found(from, text).len(), 1, "{text}");
    }
    let text = "use crate::infra::bus::Bus;";
    assert_eq!(
        found("modules::game_engine::components::query", text).len(),
        1
    );
    let text = "use crate::modules::game_engine::core::GameCore;";
    assert_eq!(found("modules::game_engine", text), []);
    assert_eq!(found("modules::game_engine::tests", text), []);
}

#[test]
fn libraries_infra_and_build_name_only_themselves() {
    assert_eq!(
        found(
            "support::watch::watcher",
            "use crate::support::watch::Change;"
        ),
        []
    );
    assert_eq!(
        found(
            "support::consent",
            "use crate::infra::permissions::Permissions;"
        ),
        []
    );
    for (module, text) in [
        (
            "support::watch::watcher",
            "use crate::support::launch::launch;",
        ),
        ("support::watch::watcher", "use crate::infra::bus::Bus;"),
        (
            "support::watch::watcher",
            "use crate::infra::permissions::Permissions;",
        ),
        ("infra::bus", "use crate::modules::tray::Tray;"),
        ("build::native", "use crate::infra::bus::Bus;"),
    ] {
        assert_eq!(found(module, text).len(), 1, "{module}: {text}");
    }
}

#[test]
fn the_test_harness_uses_the_public_api_and_build() {
    let text = "use crate::bus::Envelope;\nuse crate::Kernel;\nuse crate::build::Build;\n";
    assert_eq!(found("test::app", text), []);
    assert_eq!(
        found("test::app", "use crate::infra::bus::Envelope;").len(),
        1
    );
}

#[test]
fn the_kernel_and_the_crate_root_name_everything() {
    let text = "use crate::modules::tray::Tray;\nuse crate::support::watch::Watcher;\n";
    assert_eq!(found("kernel::builder", text), []);
    assert_eq!(violations_in(&[], text).unwrap(), []);
}

#[test]
fn a_library_on_the_engine_is_found() {
    let metadata = serde_json::json!({ "packages": [
        { "name": "bones-engine-lib-a", "dependencies": [
            { "name": "bones-engine", "rename": "engine", "kind": "dev", "target": "cfg(windows)" },
        ]},
        { "name": "bones-engine-lib-b", "dependencies": [{ "name": "bones-engine-messages" }] },
        { "name": "bones-engine-lib-c", "dependencies": [{ "name": "serde" }] },
        { "name": "bones-engine-develop", "dependencies": [{ "name": "bones-engine" }] },
    ]});
    assert_eq!(
        libraries_on_the_engine(&metadata),
        ["bones-engine-lib-a", "bones-engine-lib-b"]
    );
}

#[test]
fn a_file_is_the_module_its_path_says() {
    for (file, module) in [
        ("lib.rs", ""),
        ("modules/tray.rs", "modules::tray"),
        ("modules/tray/icon.rs", "modules::tray::icon"),
    ] {
        assert_eq!(module_of(Path::new(file)).join("::"), module, "{file}");
    }
}

#[test]
fn a_forbidden_name_in_a_file_is_reported_with_its_place() {
    let root = std::env::temp_dir().join(format!("bones-boundaries-{}", std::process::id()));
    let tray = root.join(SOURCE).join("modules/tray");
    std::fs::create_dir_all(&tray).unwrap();
    std::fs::write(tray.join("icon.rs"), "\nuse crate::modules::lua::Lua;\n").unwrap();
    let names = forbidden_names(&root);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        names.unwrap(),
        [format!(
            "{SOURCE}/modules/tray/icon.rs:2: `modules::tray` names `crate::modules::lua::Lua`"
        )]
    );
}

#[test]
fn optional_library_imports_stay_inside_their_bridge_module() {
    let text = "use bones_engine_lib_ai::Setup;\n";
    assert_eq!(
        bridge_violations_in(
            &["modules", "bridge_ai", "ai_module"].map(String::from),
            text
        ),
        []
    );
    assert_eq!(bridge_violations_in(&[], text).len(), 1);
    assert_eq!(
        bridge_violations_in(&["modules", "tray", "icon"].map(String::from), text).len(),
        1
    );
    assert_eq!(
        bridge_violations_in(&["modules", "bridge_deployment"].map(String::from), text).len(),
        1
    );
    for forbidden_impl in [
        "impl Module for AiBridge {}\n",
        "impl bus::Module for AiBridge {}\n",
        "impl<T> crate::infra::bus::Handler for Wrapper<T> {}\n",
    ] {
        assert_eq!(
            bridge_violations_in(
                &["modules", "bridge_ai", "ai_module"].map(String::from),
                forbidden_impl
            )
            .len(),
            1,
            "{forbidden_impl}"
        );
    }
    assert_eq!(
        bridge_violations_in(
            &["modules", "bridge_ai", "ai_module"].map(String::from),
            "impl BridgeModule for AiBridge {}\n"
        ),
        []
    );
}
