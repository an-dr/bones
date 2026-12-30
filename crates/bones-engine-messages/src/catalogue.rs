//! Every core topic in one place, for checking a payload against its
//! contract without knowing its type in advance.
//!
//! - [`TOPICS`] lists the topics `wit/wire-format.json` specifies; a test keeps
//!   the two equal.
//! - [`validate`] decodes a payload by topic and discards the result, which
//!   is what a host does to report a malformed payload at its source.
//! - [`explain`] turns a failure into a line a person or an agent can act on.
//! - [`closest`] names the core topic a misspelt one most likely meant.
//! - [`is_engine_name`] tells the names no extension can have.

use crate::{
    ai, audio, deployment, extension_control, game_area, game_behaviours, game_core, game_effects,
    game_input, game_inspector, game_states, game_ui, gfx, input, instance, lifecycle, os, tray,
};
use crate::{game, renderer, tick, ui, web, window, window_manager};
use crate::{private_topic, DecodeError, DecodeMessage, Message};

/// Every core topic, in the order Docs: Wire format specifies them.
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
    game_effects::Pause::TOPIC,
    game_states::Push::TOPIC,
    game_states::Replace::TOPIC,
    game_states::Reset::TOPIC,
    game_states::Pop::TOPIC,
    game_states::Entered::TOPIC,
    game_states::Exited::TOPIC,
    game_states::Changed::TOPIC,
    game_inspector::Overlay::TOPIC,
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
    game_behaviours::Actor::TOPIC,
    game_behaviours::Remove::TOPIC,
    game_behaviours::Target::TOPIC,
    game_behaviours::Pause::TOPIC,
    game_behaviours::Attack::TOPIC,
    game_behaviours::Hit::TOPIC,
    game_behaviours::Damage::TOPIC,
    game_behaviours::State::TOPIC,
    game_behaviours::Defeated::TOPIC,
    game_input::Bind::TOPIC,
    game_input::Capture::TOPIC,
    game_input::Bound::TOPIC,
    game_input::Pressed::TOPIC,
    game_input::Released::TOPIC,
    game_input::Axis::TOPIC,
    game_input::Player::TOPIC,
    game_effects::Fade::TOPIC,
    game_effects::Particles::TOPIC,
    game_effects::Play::TOPIC,
    game_effects::Stop::TOPIC,
    game_effects::ScriptEffect::TOPIC,
    game_behaviours::ScriptBehaviour::TOPIC,
    game_behaviours::Tween::TOPIC,
    game_behaviours::Timer::TOPIC,
    game_behaviours::Gravity::TOPIC,
    game_behaviours::Untarget::TOPIC,
    game_behaviours::Obstacles::TOPIC,
    game_behaviours::Projectile::TOPIC,
    game_behaviours::ProjectileEnd::TOPIC,
    game_area::Entered::TOPIC,
    game_area::Exited::TOPIC,
    game_area::Picked::TOPIC,
    game_area::SetFlag::TOPIC,
    game_area::Flags::TOPIC,
    game_area::ClearFlags::TOPIC,
    game_area::SaveSlot::TOPIC,
    game_area::LoadSlot::TOPIC,
    game_area::ClearSlot::TOPIC,
    game_area::SlotLoaded::TOPIC,
    game_area::Slots::TOPIC,
    game_area::Load::TOPIC,
    game_area::Unload::TOPIC,
    game_area::Loaded::TOPIC,
    game_area::Unloaded::TOPIC,
    game_area::Spawn::TOPIC,
    game_area::Despawn::TOPIC,
    game_area::Reward::TOPIC,
    game_area::Transition::TOPIC,
    game_area::Interact::TOPIC,
    game_area::Interacted::TOPIC,
    game_area::Defeated::TOPIC,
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
    os::ClipboardRequest::TOPIC,
    os::OpenRequest::TOPIC,
    os::DialogRequest::TOPIC,
    os::FetchRequest::TOPIC,
    os::Reply::TOPIC,
    deployment::Request::TOPIC,
    deployment::Result::TOPIC,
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
    let result = match private_topic::short(topic) {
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
        game_effects::Pause::TOPIC => check::<game_effects::Pause>(payload),
        game_states::Push::TOPIC => check::<game_states::Push>(payload),
        game_states::Replace::TOPIC => check::<game_states::Replace>(payload),
        game_states::Reset::TOPIC => check::<game_states::Reset>(payload),
        game_states::Pop::TOPIC => check::<game_states::Pop>(payload),
        game_states::Entered::TOPIC => check::<game_states::Entered>(payload),
        game_states::Exited::TOPIC => check::<game_states::Exited>(payload),
        game_states::Changed::TOPIC => check::<game_states::Changed>(payload),
        game_inspector::Overlay::TOPIC => check::<game_inspector::Overlay>(payload),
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
        game_behaviours::Actor::TOPIC => check::<game_behaviours::Actor>(payload),
        game_behaviours::Remove::TOPIC => check::<game_behaviours::Remove>(payload),
        game_behaviours::Target::TOPIC => check::<game_behaviours::Target>(payload),
        game_behaviours::Pause::TOPIC => check::<game_behaviours::Pause>(payload),
        game_behaviours::Attack::TOPIC => check::<game_behaviours::Attack>(payload),
        game_behaviours::Hit::TOPIC => check::<game_behaviours::Hit>(payload),
        game_behaviours::Damage::TOPIC => check::<game_behaviours::Damage>(payload),
        game_behaviours::State::TOPIC => check::<game_behaviours::State>(payload),
        game_behaviours::Defeated::TOPIC => check::<game_behaviours::Defeated>(payload),
        audio::Bus::TOPIC => check::<audio::Bus>(payload),
        game_input::Bind::TOPIC => check::<game_input::Bind>(payload),
        game_input::Capture::TOPIC => check::<game_input::Capture>(payload),
        game_input::Bound::TOPIC => check::<game_input::Bound>(payload),
        game_input::Pressed::TOPIC => check::<game_input::Pressed>(payload),
        game_input::Released::TOPIC => check::<game_input::Released>(payload),
        game_input::Axis::TOPIC => check::<game_input::Axis>(payload),
        game_input::Player::TOPIC => check::<game_input::Player>(payload),
        game_effects::Fade::TOPIC => check::<game_effects::Fade>(payload),
        game_effects::Particles::TOPIC => check::<game_effects::Particles>(payload),
        game_effects::Play::TOPIC => check::<game_effects::Play>(payload),
        game_effects::Stop::TOPIC => check::<game_effects::Stop>(payload),
        game_effects::ScriptEffect::TOPIC => check::<game_effects::ScriptEffect>(payload),
        game_behaviours::ScriptBehaviour::TOPIC => {
            check::<game_behaviours::ScriptBehaviour>(payload)
        }
        game_behaviours::Tween::TOPIC => check::<game_behaviours::Tween>(payload),
        game_behaviours::Timer::TOPIC => check::<game_behaviours::Timer>(payload),
        game_behaviours::Gravity::TOPIC => check::<game_behaviours::Gravity>(payload),
        game_behaviours::Untarget::TOPIC => check::<game_behaviours::Untarget>(payload),
        game_behaviours::Obstacles::TOPIC => check::<game_behaviours::Obstacles>(payload),
        game_behaviours::Projectile::TOPIC => check::<game_behaviours::Projectile>(payload),
        game_behaviours::ProjectileEnd::TOPIC => check::<game_behaviours::ProjectileEnd>(payload),
        game_area::Entered::TOPIC => check::<game_area::Entered>(payload),
        game_area::Exited::TOPIC => check::<game_area::Exited>(payload),
        game_area::Picked::TOPIC => check::<game_area::Picked>(payload),
        game_area::SetFlag::TOPIC => check::<game_area::SetFlag>(payload),
        game_area::Flags::TOPIC => check::<game_area::Flags>(payload),
        game_area::ClearFlags::TOPIC => check::<game_area::ClearFlags>(payload),
        game_area::SaveSlot::TOPIC => check::<game_area::SaveSlot>(payload),
        game_area::LoadSlot::TOPIC => check::<game_area::LoadSlot>(payload),
        game_area::ClearSlot::TOPIC => check::<game_area::ClearSlot>(payload),
        game_area::SlotLoaded::TOPIC => check::<game_area::SlotLoaded>(payload),
        game_area::Slots::TOPIC => check::<game_area::Slots>(payload),
        game_area::Load::TOPIC => check::<game_area::Load>(payload),
        game_area::Unload::TOPIC => check::<game_area::Unload>(payload),
        game_area::Loaded::TOPIC => check::<game_area::Loaded>(payload),
        game_area::Unloaded::TOPIC => check::<game_area::Unloaded>(payload),
        game_area::Spawn::TOPIC => check::<game_area::Spawn>(payload),
        game_area::Despawn::TOPIC => check::<game_area::Despawn>(payload),
        game_area::Reward::TOPIC => check::<game_area::Reward>(payload),
        game_area::Transition::TOPIC => check::<game_area::Transition>(payload),
        game_area::Interact::TOPIC => check::<game_area::Interact>(payload),
        game_area::Interacted::TOPIC => check::<game_area::Interacted>(payload),
        game_area::Defeated::TOPIC => check::<game_area::Defeated>(payload),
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
        os::ClipboardRequest::TOPIC => check::<os::ClipboardRequest>(payload),
        os::OpenRequest::TOPIC => check::<os::OpenRequest>(payload),
        os::DialogRequest::TOPIC => check::<os::DialogRequest>(payload),
        os::FetchRequest::TOPIC => check::<os::FetchRequest>(payload),
        os::Reply::TOPIC => check::<os::Reply>(payload),
        deployment::Request::TOPIC => check::<deployment::Request>(payload),
        deployment::Result::TOPIC => check::<deployment::Result>(payload),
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

/// Endpoints and senders of the engine that no core topic starts with.
const ENGINE_NAMES: &[&str] = &[
    "bones-test",
    "devtools",
    "engine",
    "extension-manager",
    "files",
    "lua-host",
    "persistence",
    "platform",
    "renderer",
    "runner",
];

/// Whether `name` belongs to the engine, so that no extension is loaded under
/// it: an endpoint, a sender, or the first part of a core topic. It does also
/// when an application leaves out the part that uses the name.
pub fn is_engine_name(name: &str) -> bool {
    ENGINE_NAMES.contains(&name)
        || TOPICS
            .iter()
            .any(|topic| topic.split('/').next() == Some(name))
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
/// `abi-v3.0.0` was tagged before that page existed, so any
/// engine release that ships this link must follow a new `abi-v*` release
/// (Docs: Cutting a release).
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
