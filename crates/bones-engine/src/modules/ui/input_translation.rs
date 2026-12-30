use bones_engine_messages::ui::Modifiers;
use egui::Key;

pub(crate) fn translate_mouse_button(
    button: sdl3::mouse::MouseButton,
) -> Option<egui::PointerButton> {
    match button {
        sdl3::mouse::MouseButton::Left => Some(egui::PointerButton::Primary),
        sdl3::mouse::MouseButton::Right => Some(egui::PointerButton::Secondary),
        sdl3::mouse::MouseButton::Middle => Some(egui::PointerButton::Middle),
        _ => None,
    }
}

/// Every key egui names, by the key pressed and not by the character typed,
/// which arrives separately as text. The keypad counts as the same keys.
pub(crate) fn translate_key(keycode: sdl3::keyboard::Keycode) -> Option<Key> {
    use sdl3::keyboard::Keycode as K;
    Some(match keycode {
        K::Backspace => Key::Backspace,
        K::Delete => Key::Delete,
        K::Insert => Key::Insert,
        K::Return | K::Return2 | K::KpEnter => Key::Enter,
        K::Escape => Key::Escape,
        K::Tab => Key::Tab,
        K::Space => Key::Space,
        K::Left => Key::ArrowLeft,
        K::Right => Key::ArrowRight,
        K::Up => Key::ArrowUp,
        K::Down => Key::ArrowDown,
        K::Home => Key::Home,
        K::End => Key::End,
        K::PageUp => Key::PageUp,
        K::PageDown => Key::PageDown,
        K::Plus | K::KpPlus => Key::Plus,
        K::Minus | K::KpMinus => Key::Minus,
        K::Equals | K::KpEquals => Key::Equals,
        K::Comma => Key::Comma,
        K::Period | K::KpPeriod => Key::Period,
        K::Colon => Key::Colon,
        K::Semicolon => Key::Semicolon,
        K::Slash | K::KpDivide => Key::Slash,
        K::Backslash => Key::Backslash,
        K::Pipe => Key::Pipe,
        K::Question => Key::Questionmark,
        K::Exclaim => Key::Exclamationmark,
        K::LeftBracket => Key::OpenBracket,
        K::RightBracket => Key::CloseBracket,
        K::LeftBrace => Key::OpenCurlyBracket,
        K::RightBrace => Key::CloseCurlyBracket,
        K::Grave => Key::Backtick,
        K::Apostrophe => Key::Quote,
        K::_0 | K::Kp0 => Key::Num0,
        K::_1 | K::Kp1 => Key::Num1,
        K::_2 | K::Kp2 => Key::Num2,
        K::_3 | K::Kp3 => Key::Num3,
        K::_4 | K::Kp4 => Key::Num4,
        K::_5 | K::Kp5 => Key::Num5,
        K::_6 | K::Kp6 => Key::Num6,
        K::_7 | K::Kp7 => Key::Num7,
        K::_8 | K::Kp8 => Key::Num8,
        K::_9 | K::Kp9 => Key::Num9,
        // Letters and function keys have one name in both.
        other => return named(&format!("{other:?}")),
    })
}

/// `A` to `Z` and `F1` to `F24`.
fn named(name: &str) -> Option<Key> {
    let letter = name.len() == 1 && name.as_bytes()[0].is_ascii_uppercase();
    let function = name
        .strip_prefix('F')
        .is_some_and(|number| number.parse::<u8>().is_ok());
    (letter || function).then(|| Key::from_name(name)).flatten()
}

/// The modifiers as egui sees them; `None` while AltGr is held, which picks
/// a character and is no modifier of a shortcut.
pub(crate) fn compute_modifiers(keymod: sdl3::keyboard::Mod) -> Option<egui::Modifiers> {
    use sdl3::keyboard::Mod;
    // Windows reports AltGr as the left Ctrl with the right Alt.
    let windows_altgr = keymod.contains(Mod::LCTRLMOD | Mod::RALTMOD);
    if !cfg!(target_os = "macos") && (windows_altgr || keymod.intersects(Mod::MODEMOD)) {
        return None;
    }
    let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
    let mac_cmd = cfg!(target_os = "macos") && keymod.intersects(Mod::LGUIMOD | Mod::RGUIMOD);
    Some(egui::Modifiers {
        alt: keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
        ctrl,
        shift: keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
        mac_cmd,
        command: match cfg!(target_os = "macos") {
            true => mac_cmd,
            false => ctrl,
        },
    })
}

pub(crate) fn to_message_modifiers(modifiers: egui::Modifiers) -> Modifiers {
    Modifiers {
        ctrl: modifiers.ctrl,
        alt: modifiers.alt,
        shift: modifiers.shift,
        command: modifiers.mac_cmd,
    }
}

/// Whether `key` types a character, so the text input reports it as well.
pub(crate) fn types_a_character(key: Key) -> bool {
    !is_function_key(key)
        && !moves_or_edits(key)
        && !matches!(key, Key::Insert | Key::PageUp | Key::PageDown)
}

fn is_function_key(key: Key) -> bool {
    key.name().len() > 1 && key.name().starts_with('F')
}

fn moves_or_edits(key: Key) -> bool {
    matches!(
        key,
        Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::Backspace
            | Key::Delete
            | Key::Enter
            | Key::Tab
            | Key::Escape
    )
}

/// Whether the application gets `key` although a widget has the focus: a
/// function key, or a combination no text field uses itself.
pub(crate) fn is_shortcut(key: Key, modifiers: egui::Modifiers) -> bool {
    if is_function_key(key) || belongs_to_the_application(key, modifiers) {
        return true;
    }
    let mac = cfg!(target_os = "macos");
    // On a Mac, Option alone picks a character.
    let combined = modifiers.ctrl || modifiers.command || (modifiers.alt && !mac);
    if !combined {
        return false;
    }
    if key == Key::Enter {
        return true;
    }
    if moves_or_edits(key) {
        return false;
    }
    let edits = modifiers.command
        && !modifiers.alt
        && matches!(key, Key::A | Key::C | Key::V | Key::X | Key::Y | Key::Z);
    let mac_moves = mac
        && modifiers.ctrl
        && matches!(
            key,
            Key::A | Key::B | Key::E | Key::F | Key::H | Key::K | Key::N | Key::P | Key::U | Key::W
        );
    !edits && !mac_moves
}

/// A combination egui would act on although applications use it: it leaves a
/// field with Ctrl+Tab, and deletes with Ctrl+H, K, U, and W, which only a Mac
/// does.
pub(crate) fn belongs_to_the_application(key: Key, modifiers: egui::Modifiers) -> bool {
    modifiers.ctrl
        && match key {
            Key::Tab => true,
            Key::H | Key::K | Key::U | Key::W => !cfg!(target_os = "macos"),
            _ => false,
        }
}

#[cfg(test)]
mod tests;
