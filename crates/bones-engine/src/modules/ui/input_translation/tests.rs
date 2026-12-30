use sdl3::keyboard::{Keycode, Mod};

use super::*;

const CTRL: egui::Modifiers = egui::Modifiers {
    ctrl: true,
    command: !cfg!(target_os = "macos"),
    ..egui::Modifiers::NONE
};

#[test]
fn every_common_key_is_named() {
    for (keycode, name) in [
        (Keycode::S, "S"),
        (Keycode::_1, "1"),
        (Keycode::Kp1, "1"),
        (Keycode::F1, "F1"),
        (Keycode::F12, "F12"),
        (Keycode::F24, "F24"),
        (Keycode::Space, "Space"),
        (Keycode::PageDown, "PageDown"),
        (Keycode::Comma, "Comma"),
        (Keycode::KpEnter, "Enter"),
        (Keycode::Left, "Left"),
    ] {
        assert_eq!(translate_key(keycode).map(Key::name), Some(name));
    }
    assert_eq!(translate_key(Keycode::LCtrl), None);
    assert_eq!(translate_key(Keycode::CapsLock), None);
}

#[test]
#[cfg(not(target_os = "macos"))]
fn altgr_is_no_modifier_but_ctrl_with_the_left_alt_is() {
    assert_eq!(compute_modifiers(Mod::LCTRLMOD | Mod::RALTMOD), None);
    assert_eq!(compute_modifiers(Mod::MODEMOD), None);
    let both = compute_modifiers(Mod::LCTRLMOD | Mod::LALTMOD).unwrap();
    assert!(both.ctrl && both.alt);
    assert!(compute_modifiers(Mod::RALTMOD).unwrap().alt);
}

#[test]
#[cfg(not(target_os = "macos"))]
fn a_focused_field_keeps_what_it_uses_and_leaves_the_rest() {
    let shift = egui::Modifiers::SHIFT;
    for (key, modifiers) in [
        (Key::S, CTRL),
        (Key::S, CTRL | shift),
        (Key::W, CTRL),
        (Key::Tab, CTRL),
        (Key::Enter, CTRL),
        (Key::PageUp, CTRL),
        (Key::Plus, CTRL),
        (Key::F, egui::Modifiers::ALT),
        (Key::F5, egui::Modifiers::NONE),
    ] {
        assert!(is_shortcut(key, modifiers), "{key:?} {modifiers:?}");
    }
    for (key, modifiers) in [
        (Key::S, egui::Modifiers::NONE),
        (Key::S, shift),
        (Key::C, CTRL),
        (Key::Z, CTRL | shift),
        (Key::ArrowLeft, CTRL),
        (Key::Backspace, CTRL),
        (Key::Enter, egui::Modifiers::NONE),
        (Key::Escape, egui::Modifiers::NONE),
    ] {
        assert!(!is_shortcut(key, modifiers), "{key:?} {modifiers:?}");
    }
}
