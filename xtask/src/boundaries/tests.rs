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
        "use crate::modules::game_engine::gameplay::Actors;",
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
    for (module, text) in [
        (
            "support::watch::watcher",
            "use crate::support::launch::launch;",
        ),
        ("support::watch::watcher", "use crate::infra::bus::Bus;"),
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
    assert!(depends_on_the_engine(
        "[dependencies]\nbones-engine = \"7\"\n"
    ));
    assert!(depends_on_the_engine("bones-engine.workspace = true\n"));
    assert!(depends_on_the_engine(
        "e = { package = \"bones-engine\" }\n"
    ));
    assert!(!depends_on_the_engine(
        "bones-engine-messages.workspace = true\n"
    ));
}
