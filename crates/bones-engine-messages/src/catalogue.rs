//! Every core topic in one place, for checking a payload against its
//! contract without knowing its type in advance.
//!
//! - [`TOPICS`] lists the topics `wit/wire-format.json` specifies; a test keeps
//!   the two equal.
//! - [`validate`] decodes a payload by topic and discards the result, which
//!   is what a host does to report a malformed payload at its source.
//! - [`explain`] turns a failure into a line a person or an agent can act on.
//! - [`closest`] names the core topic a misspelt one most likely meant.

use crate::{
    actions, ai, area, audio, deployment, effects, extension_control, game_core, game_ui, gameplay,
    gfx, input, inspector, instance, lifecycle, os, tray,
};
use crate::{game, persistence, renderer, states, tick, ui, web, window, window_manager};
use crate::{DecodeError, DecodeMessage, Message};

/// Every core topic, in the order `wit/docs/wire-format.md` specifies them.
pub const TOPICS: &[&str] = &[
    tick::Tick::TOPIC,
    tick::Phase::TOPIC,
    lifecycle::LifecycleEvent::TOPIC,
    extension_control::Load::TOPIC,
    extension_control::Unload::TOPIC,
    extension_control::Reload::TOPIC,
    window::CloseRequested::TOPIC,
    input::KeyDown::TOPIC,
    input::KeyUp::TOPIC,
    input::MouseDown::TOPIC,
    input::MouseUp::TOPIC,
    input::MouseMove::TOPIC,
    input::MouseWheel::TOPIC,
    input::Text::TOPIC,
    audio::Pause::TOPIC,
    effects::Pause::TOPIC,
    states::Push::TOPIC,
    states::Replace::TOPIC,
    states::Reset::TOPIC,
    states::Pop::TOPIC,
    states::Entered::TOPIC,
    states::Exited::TOPIC,
    states::Changed::TOPIC,
    inspector::Overlay::TOPIC,
    input::GamepadConnected::TOPIC,
    input::GamepadDisconnected::TOPIC,
    input::GamepadButtonDown::TOPIC,
    input::GamepadButtonUp::TOPIC,
    input::GamepadAxis::TOPIC,
    gfx::Clear::TOPIC,
    gfx::ClearDrawBatch::TOPIC,
    gfx::LoadSprite::TOPIC,
    gfx::DrawSprite::TOPIC,
    gfx::DrawRect::TOPIC,
    gfx::DrawLine::TOPIC,
    gfx::DrawCircle::TOPIC,
    gfx::DrawTriangle::TOPIC,
    gfx::DrawText::TOPIC,
    gfx::SetCamera::TOPIC,
    gfx::SetView::TOPIC,
    gfx::SetDisplay::TOPIC,
    renderer::DisplayChanged::TOPIC,
    renderer::LogicalCanvas::TOPIC,
    renderer::Capture::TOPIC,
    renderer::Captured::TOPIC,
    ui::Spec::TOPIC,
    ui::Clicked::TOPIC,
    ui::Changed::TOPIC,
    ui::Selected::TOPIC,
    ui::Toggled::TOPIC,
    ui::ValueChanged::TOPIC,
    ui::SetImage::TOPIC,
    ui::FreeImage::TOPIC,
    ui::Dropped::TOPIC,
    ui::Submitted::TOPIC,
    ui::KeyPressed::TOPIC,
    ui::Appeared::TOPIC,
    ui::ReachedEnd::TOPIC,
    game_ui::Show::TOPIC,
    game_ui::Hide::TOPIC,
    game_ui::Image::TOPIC,
    game_ui::Set::TOPIC,
    game_ui::Action::TOPIC,
    game_ui::Frame::TOPIC,
    game_ui::Strings::TOPIC,
    game_ui::Language::TOPIC,
    game::Event::TOPIC,
    gameplay::Actor::TOPIC,
    gameplay::Remove::TOPIC,
    gameplay::Target::TOPIC,
    gameplay::Pause::TOPIC,
    gameplay::Attack::TOPIC,
    gameplay::Hit::TOPIC,
    gameplay::Damage::TOPIC,
    gameplay::State::TOPIC,
    gameplay::Defeated::TOPIC,
    actions::Bind::TOPIC,
    actions::Capture::TOPIC,
    actions::Bound::TOPIC,
    actions::Pressed::TOPIC,
    actions::Released::TOPIC,
    actions::Axis::TOPIC,
    actions::Player::TOPIC,
    effects::Fade::TOPIC,
    effects::Particles::TOPIC,
    effects::Play::TOPIC,
    effects::Stop::TOPIC,
    effects::ScriptEffect::TOPIC,
    gameplay::ScriptBehaviour::TOPIC,
    gameplay::Tween::TOPIC,
    gameplay::Timer::TOPIC,
    gameplay::Gravity::TOPIC,
    gameplay::Untarget::TOPIC,
    gameplay::Obstacles::TOPIC,
    gameplay::Projectile::TOPIC,
    gameplay::ProjectileEnd::TOPIC,
    area::Entered::TOPIC,
    area::Exited::TOPIC,
    area::Picked::TOPIC,
    area::SetFlag::TOPIC,
    area::Flags::TOPIC,
    area::ClearFlags::TOPIC,
    area::SaveSlot::TOPIC,
    area::LoadSlot::TOPIC,
    area::ClearSlot::TOPIC,
    area::SlotLoaded::TOPIC,
    area::Slots::TOPIC,
    area::Load::TOPIC,
    area::Unload::TOPIC,
    area::Loaded::TOPIC,
    area::Unloaded::TOPIC,
    area::Spawn::TOPIC,
    area::Despawn::TOPIC,
    area::Reward::TOPIC,
    area::Transition::TOPIC,
    area::Interact::TOPIC,
    area::Interacted::TOPIC,
    area::Defeated::TOPIC,
    audio::PlayOn::TOPIC,
    audio::PlayAt::TOPIC,
    audio::SetListener::TOPIC,
    audio::SetBus::TOPIC,
    audio::Bus::TOPIC,
    audio::Duck::TOPIC,
    audio::LoadSound::TOPIC,
    audio::PlaySound::TOPIC,
    audio::PlayMusic::TOPIC,
    audio::SetMusicVolume::TOPIC,
    audio::StopMusic::TOPIC,
    game_core::EntityOpMessage::TOPIC,
    game_core::EntityTransform::TOPIC,
    game_core::Collision::TOPIC,
    game_core::LoadTilemap::TOPIC,
    web::PanelOpened::TOPIC,
    web::PanelClosed::TOPIC,
    web::PanelFailed::TOPIC,
    web::PageMessage::TOPIC,
    instance::Launched::TOPIC,
    ai::Request::TOPIC,
    ai::Result::TOPIC,
    tray::Menu::TOPIC,
    tray::Selected::TOPIC,
    window_manager::WindowOpened::TOPIC,
    window_manager::WindowClosed::TOPIC,
    window_manager::WindowFocused::TOPIC,
    window_manager::WindowMinimized::TOPIC,
    window_manager::WindowMoved::TOPIC,
    window_manager::WindowSettled::TOPIC,
    window_manager::WindowMaximized::TOPIC,
    window_manager::DragStarted::TOPIC,
    window_manager::Dragging::TOPIC,
    window_manager::DragEnded::TOPIC,
    window_manager::MonitorsChanged::TOPIC,
    window_manager::HotkeyPressed::TOPIC,
    window_manager::OverlayClicked::TOPIC,
    window_manager::MenuChosen::TOPIC,
    window_manager::Focus::TOPIC,
    window_manager::Minimize::TOPIC,
    window_manager::Restore::TOPIC,
    window_manager::Move::TOPIC,
    window_manager::Trace::TOPIC,
    window_manager::RegisterHotkey::TOPIC,
    window_manager::UnregisterHotkey::TOPIC,
    window_manager::ClearOverlay::TOPIC,
    window_manager::SetOverlay::TOPIC,
    window_manager::Menu::TOPIC,
    window_manager::Snapshot::TOPIC,
    os::Request::TOPIC,
    os::Result::TOPIC,
    os::Reply::TOPIC,
    deployment::Request::TOPIC,
    deployment::Result::TOPIC,
    persistence::Save::TOPIC,
];

/// Decodes `payload` as the core message `topic` names.
///
/// `None` when `topic` is not a core topic, so the bus's opaque application
/// traffic is never judged.
pub fn validate(topic: &str, payload: &[u8]) -> Option<Result<(), DecodeError>> {
    fn check<'a, M: DecodeMessage<'a>>(payload: &'a [u8]) -> Result<(), DecodeError> {
        M::decode(payload).map(|_| ())
    }
    fn found<T>(decoded: Result<Option<T>, DecodeError>) -> Option<Result<(), DecodeError>> {
        match decoded {
            Ok(Some(_)) => Some(Ok(())),
            Ok(None) => None,
            Err(error) => Some(Err(error)),
        }
    }
    if let Some(result) = found(gfx::Command::decode(topic, payload)) {
        return Some(result);
    }
    if let Some(result) = found(audio::Command::decode(topic, payload)) {
        return Some(result);
    }
    if let Some(result) = found(extension_control::Command::decode(topic, payload)) {
        return Some(result);
    }
    let result = match topic {
        tick::Tick::TOPIC => check::<tick::Tick>(payload),
        tick::Phase::TOPIC => check::<tick::Phase>(payload),
        lifecycle::LifecycleEvent::TOPIC => check::<lifecycle::LifecycleEvent>(payload),
        window::CloseRequested::TOPIC => check::<window::CloseRequested>(payload),
        input::KeyDown::TOPIC => check::<input::KeyDown>(payload),
        input::KeyUp::TOPIC => check::<input::KeyUp>(payload),
        input::MouseDown::TOPIC => check::<input::MouseDown>(payload),
        input::MouseUp::TOPIC => check::<input::MouseUp>(payload),
        input::MouseMove::TOPIC => check::<input::MouseMove>(payload),
        input::MouseWheel::TOPIC => check::<input::MouseWheel>(payload),
        input::Text::TOPIC => check::<input::Text>(payload),
        effects::Pause::TOPIC => check::<effects::Pause>(payload),
        states::Push::TOPIC => check::<states::Push>(payload),
        states::Replace::TOPIC => check::<states::Replace>(payload),
        states::Reset::TOPIC => check::<states::Reset>(payload),
        states::Pop::TOPIC => check::<states::Pop>(payload),
        states::Entered::TOPIC => check::<states::Entered>(payload),
        states::Exited::TOPIC => check::<states::Exited>(payload),
        states::Changed::TOPIC => check::<states::Changed>(payload),
        inspector::Overlay::TOPIC => check::<inspector::Overlay>(payload),
        input::GamepadConnected::TOPIC => check::<input::GamepadConnected>(payload),
        input::GamepadDisconnected::TOPIC => check::<input::GamepadDisconnected>(payload),
        input::GamepadButtonDown::TOPIC => check::<input::GamepadButtonDown>(payload),
        input::GamepadButtonUp::TOPIC => check::<input::GamepadButtonUp>(payload),
        input::GamepadAxis::TOPIC => check::<input::GamepadAxis>(payload),
        renderer::DisplayChanged::TOPIC => check::<renderer::DisplayChanged>(payload),
        renderer::LogicalCanvas::TOPIC => check::<renderer::LogicalCanvas>(payload),
        renderer::Capture::TOPIC => check::<renderer::Capture>(payload),
        renderer::Captured::TOPIC => check::<renderer::Captured>(payload),
        ui::Spec::TOPIC => check::<ui::Spec>(payload),
        ui::Clicked::TOPIC => check::<ui::Clicked>(payload),
        ui::Changed::TOPIC => check::<ui::Changed>(payload),
        ui::Selected::TOPIC => check::<ui::Selected>(payload),
        ui::Toggled::TOPIC => check::<ui::Toggled>(payload),
        ui::ValueChanged::TOPIC => check::<ui::ValueChanged>(payload),
        ui::SetImage::TOPIC => check::<ui::SetImage>(payload),
        ui::FreeImage::TOPIC => check::<ui::FreeImage>(payload),
        ui::Dropped::TOPIC => check::<ui::Dropped>(payload),
        ui::Submitted::TOPIC => check::<ui::Submitted>(payload),
        ui::KeyPressed::TOPIC => check::<ui::KeyPressed>(payload),
        ui::Appeared::TOPIC => check::<ui::Appeared>(payload),
        ui::ReachedEnd::TOPIC => check::<ui::ReachedEnd>(payload),
        game_ui::Show::TOPIC => check::<game_ui::Show>(payload),
        game_ui::Strings::TOPIC => check::<game_ui::Strings>(payload),
        game_ui::Language::TOPIC => check::<game_ui::Language>(payload),
        game_ui::Hide::TOPIC => check::<game_ui::Hide>(payload),
        game_ui::Image::TOPIC => check::<game_ui::Image>(payload),
        game_ui::Set::TOPIC => check::<game_ui::Set>(payload),
        game_ui::Action::TOPIC => check::<game_ui::Action>(payload),
        game_ui::Frame::TOPIC => check::<game_ui::Frame>(payload),
        game::Event::TOPIC => check::<game::Event>(payload),
        gameplay::Actor::TOPIC => check::<gameplay::Actor>(payload),
        gameplay::Remove::TOPIC => check::<gameplay::Remove>(payload),
        gameplay::Target::TOPIC => check::<gameplay::Target>(payload),
        gameplay::Pause::TOPIC => check::<gameplay::Pause>(payload),
        gameplay::Attack::TOPIC => check::<gameplay::Attack>(payload),
        gameplay::Hit::TOPIC => check::<gameplay::Hit>(payload),
        gameplay::Damage::TOPIC => check::<gameplay::Damage>(payload),
        gameplay::State::TOPIC => check::<gameplay::State>(payload),
        gameplay::Defeated::TOPIC => check::<gameplay::Defeated>(payload),
        audio::Bus::TOPIC => check::<audio::Bus>(payload),
        actions::Bind::TOPIC => check::<actions::Bind>(payload),
        actions::Capture::TOPIC => check::<actions::Capture>(payload),
        actions::Bound::TOPIC => check::<actions::Bound>(payload),
        actions::Pressed::TOPIC => check::<actions::Pressed>(payload),
        actions::Released::TOPIC => check::<actions::Released>(payload),
        actions::Axis::TOPIC => check::<actions::Axis>(payload),
        actions::Player::TOPIC => check::<actions::Player>(payload),
        effects::Fade::TOPIC => check::<effects::Fade>(payload),
        effects::Particles::TOPIC => check::<effects::Particles>(payload),
        effects::Play::TOPIC => check::<effects::Play>(payload),
        effects::Stop::TOPIC => check::<effects::Stop>(payload),
        effects::ScriptEffect::TOPIC => check::<effects::ScriptEffect>(payload),
        gameplay::ScriptBehaviour::TOPIC => check::<gameplay::ScriptBehaviour>(payload),
        gameplay::Tween::TOPIC => check::<gameplay::Tween>(payload),
        gameplay::Timer::TOPIC => check::<gameplay::Timer>(payload),
        gameplay::Gravity::TOPIC => check::<gameplay::Gravity>(payload),
        gameplay::Untarget::TOPIC => check::<gameplay::Untarget>(payload),
        gameplay::Obstacles::TOPIC => check::<gameplay::Obstacles>(payload),
        gameplay::Projectile::TOPIC => check::<gameplay::Projectile>(payload),
        gameplay::ProjectileEnd::TOPIC => check::<gameplay::ProjectileEnd>(payload),
        area::Entered::TOPIC => check::<area::Entered>(payload),
        area::Exited::TOPIC => check::<area::Exited>(payload),
        area::Picked::TOPIC => check::<area::Picked>(payload),
        area::SetFlag::TOPIC => check::<area::SetFlag>(payload),
        area::Flags::TOPIC => check::<area::Flags>(payload),
        area::ClearFlags::TOPIC => check::<area::ClearFlags>(payload),
        area::SaveSlot::TOPIC => check::<area::SaveSlot>(payload),
        area::LoadSlot::TOPIC => check::<area::LoadSlot>(payload),
        area::ClearSlot::TOPIC => check::<area::ClearSlot>(payload),
        area::SlotLoaded::TOPIC => check::<area::SlotLoaded>(payload),
        area::Slots::TOPIC => check::<area::Slots>(payload),
        area::Load::TOPIC => check::<area::Load>(payload),
        area::Unload::TOPIC => check::<area::Unload>(payload),
        area::Loaded::TOPIC => check::<area::Loaded>(payload),
        area::Unloaded::TOPIC => check::<area::Unloaded>(payload),
        area::Spawn::TOPIC => check::<area::Spawn>(payload),
        area::Despawn::TOPIC => check::<area::Despawn>(payload),
        area::Reward::TOPIC => check::<area::Reward>(payload),
        area::Transition::TOPIC => check::<area::Transition>(payload),
        area::Interact::TOPIC => check::<area::Interact>(payload),
        area::Interacted::TOPIC => check::<area::Interacted>(payload),
        area::Defeated::TOPIC => check::<area::Defeated>(payload),
        game_core::EntityOpMessage::TOPIC => check::<game_core::EntityOpMessage>(payload),
        game_core::EntityTransform::TOPIC => check::<game_core::EntityTransform>(payload),
        game_core::Collision::TOPIC => check::<game_core::Collision>(payload),
        game_core::LoadTilemap::TOPIC => check::<game_core::LoadTilemap>(payload),
        web::PanelOpened::TOPIC => check::<web::PanelOpened>(payload),
        web::PanelClosed::TOPIC => check::<web::PanelClosed>(payload),
        web::PanelFailed::TOPIC => check::<web::PanelFailed>(payload),
        web::PageMessage::TOPIC => check::<web::PageMessage>(payload),
        instance::Launched::TOPIC => check::<instance::Launched>(payload),
        ai::Request::TOPIC => check::<ai::Request>(payload),
        ai::Result::TOPIC => check::<ai::Result>(payload),
        tray::Menu::TOPIC => check::<tray::Menu>(payload),
        tray::Selected::TOPIC => check::<tray::Selected>(payload),
        window_manager::WindowOpened::TOPIC => check::<window_manager::WindowOpened>(payload),
        window_manager::WindowClosed::TOPIC => check::<window_manager::WindowClosed>(payload),
        window_manager::WindowFocused::TOPIC => check::<window_manager::WindowFocused>(payload),
        window_manager::WindowMinimized::TOPIC => check::<window_manager::WindowMinimized>(payload),
        window_manager::WindowMoved::TOPIC => check::<window_manager::WindowMoved>(payload),
        window_manager::WindowSettled::TOPIC => check::<window_manager::WindowSettled>(payload),
        window_manager::WindowMaximized::TOPIC => check::<window_manager::WindowMaximized>(payload),
        window_manager::DragStarted::TOPIC => check::<window_manager::DragStarted>(payload),
        window_manager::Dragging::TOPIC => check::<window_manager::Dragging>(payload),
        window_manager::DragEnded::TOPIC => check::<window_manager::DragEnded>(payload),
        window_manager::MonitorsChanged::TOPIC => check::<window_manager::MonitorsChanged>(payload),
        window_manager::HotkeyPressed::TOPIC => check::<window_manager::HotkeyPressed>(payload),
        window_manager::OverlayClicked::TOPIC => check::<window_manager::OverlayClicked>(payload),
        window_manager::MenuChosen::TOPIC => check::<window_manager::MenuChosen>(payload),
        window_manager::Focus::TOPIC => check::<window_manager::Focus>(payload),
        window_manager::Minimize::TOPIC => check::<window_manager::Minimize>(payload),
        window_manager::Restore::TOPIC => check::<window_manager::Restore>(payload),
        window_manager::Move::TOPIC => check::<window_manager::Move>(payload),
        window_manager::Trace::TOPIC => check::<window_manager::Trace>(payload),
        window_manager::RegisterHotkey::TOPIC => check::<window_manager::RegisterHotkey>(payload),
        window_manager::UnregisterHotkey::TOPIC => {
            check::<window_manager::UnregisterHotkey>(payload)
        }
        window_manager::ClearOverlay::TOPIC => check::<window_manager::ClearOverlay>(payload),
        window_manager::SetOverlay::TOPIC => check::<window_manager::SetOverlay>(payload),
        window_manager::Menu::TOPIC => check::<window_manager::Menu>(payload),
        window_manager::Snapshot::TOPIC => check::<window_manager::Snapshot>(payload),
        os::Request::TOPIC => check::<os::Request>(payload),
        os::Result::TOPIC => check::<os::Result>(payload),
        os::Reply::TOPIC => check::<os::Reply>(payload),
        deployment::Request::TOPIC => check::<deployment::Request>(payload),
        deployment::Result::TOPIC => check::<deployment::Result>(payload),
        persistence::Save::TOPIC => check::<persistence::Save>(payload),
        _ => return None,
    };
    Some(result)
}

/// The core topic within two edits of `topic`, when `topic` is not one
/// itself: what a misspelt topic most likely meant.
pub fn closest(topic: &str) -> Option<&'static str> {
    if TOPICS.contains(&topic) {
        return None;
    }
    TOPICS
        .iter()
        .map(|candidate| (edit_distance(topic, candidate), *candidate))
        .filter(|(distance, _)| *distance <= MAX_EDITS)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// How far a topic may be from a core one and still count as a misspelling.
const MAX_EDITS: usize = 2;

/// Levenshtein distance over characters.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != *cb);
            current.push(substitution.min(previous[j + 1] + 1).min(current[j] + 1));
        }
        previous = current;
    }
    previous[b.len()]
}
/// The rendered wire format this crate was built with, on the web: a program
/// that got bones from a registry has no copy of the page.
///
/// `abi-v3.0.0` was tagged before `wit/docs/wire-format.md` existed, so any
/// engine release that ships this link must follow a new `abi-v*` release
/// (see `docs/developer-guide/contributing/releasing.md`).
const LAYOUTS: &str = concat!(
    "https://github.com/an-dr/bones/blob/abi-v",
    env!("CARGO_PKG_VERSION"),
    "/crates/bones-engine-messages/wit/docs/wire-format.md"
);

/// How many leading payload bytes [`explain`] shows.
const PREVIEW_BYTES: usize = 16;

/// A one-line account of why `payload` failed to decode as `topic`: the
/// failure, the payload's length and leading bytes, and where its layout is
/// specified.
pub fn explain(topic: &str, payload: &[u8], error: &DecodeError) -> String {
    let preview: String = payload
        .iter()
        .take(PREVIEW_BYTES)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let more = if payload.len() > PREVIEW_BYTES {
        "…"
    } else {
        ""
    };
    format!(
        "'{topic}' payload of {} bytes does not decode: {error} (bytes: {preview}{more}); \
         its layout is at {LAYOUTS} under `{topic}`",
        payload.len()
    )
}

#[cfg(test)]
mod tests;
