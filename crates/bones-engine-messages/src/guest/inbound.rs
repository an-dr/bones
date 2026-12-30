use crate::ai::Result as AiResult;
use crate::deployment::Result as DeploymentResult;
use crate::game::Event as GameEvent;
use crate::game_core::{Collision, EntityTransform};
use crate::input::{
    GamepadAxis, GamepadButtonDown, GamepadButtonUp, GamepadConnected, GamepadDisconnected,
    KeyDown, KeyUp, MouseDown, MouseMove, MouseUp, MouseWheel,
};
use crate::instance::Launched;
use crate::lifecycle::LifecycleEvent;
use crate::os::{Reply as OsReply, Result as OsResult};
use crate::renderer::{Captured, DisplayChanged, LogicalCanvas};
use crate::tick::{Phase, Tick};
use crate::tray::Selected as TraySelected;
use crate::ui::{
    Appeared, Changed, Clicked, Dropped, KeyPressed, ReachedEnd, Selected, Submitted, Toggled,
    ValueChanged,
};
use crate::web::{PageMessage, PanelClosed, PanelFailed, PanelOpened};
use crate::window::CloseRequested;
use crate::window_manager::{
    DragEnded as WmDragEnded, DragStarted as WmDragStarted, Dragging as WmDragging,
    HotkeyPressed as WmHotkeyPressed, MenuChosen as WmMenuChosen,
    MonitorsChanged as WmMonitorsChanged, OverlayClicked as WmOverlayClicked,
    WindowClosed as WmWindowClosed, WindowFocused as WmWindowFocused,
    WindowMaximized as WmWindowMaximized, WindowMinimized as WmWindowMinimized,
    WindowMoved as WmWindowMoved, WindowOpened as WmWindowOpened, WindowSettled as WmWindowSettled,
};
use crate::{private_topic, DecodeError, DecodeMessage, Message};

/// A message delivered to `on_message`, decoded by its topic.
///
/// - One variant per core topic an extension can subscribe to and receive.
/// - A `ui/*` event and `os/reply` arrive with the extension's name in the
///   topic, `ui/<name>/clicked`; the variants name the short topic.
/// - `Other` carries everything else unchanged: an extension's own topics,
///   and a direct `send`, which arrives with an empty topic.
/// - Borrows from the payload, so decoding copies nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum Inbound<'a> {
    /// `game/event`.
    GameEvent(GameEvent<'a>),
    /// `core/tick`.
    Tick(Tick),
    /// `core/phase`.
    Phase(Phase),
    /// `core/lifecycle`.
    Lifecycle(LifecycleEvent<'a>),
    /// `window/close-requested`.
    CloseRequested(CloseRequested),
    /// `input/key-down`.
    KeyDown(KeyDown<'a>),
    /// `input/key-up`.
    KeyUp(KeyUp<'a>),
    /// `input/mouse-down`.
    MouseDown(MouseDown),
    /// `input/mouse-up`.
    MouseUp(MouseUp),
    /// `input/mouse-move`.
    MouseMove(MouseMove),
    /// `input/mouse-wheel`.
    MouseWheel(MouseWheel),
    /// `input/gamepad-connected`.
    GamepadConnected(GamepadConnected),
    /// `input/gamepad-disconnected`.
    GamepadDisconnected(GamepadDisconnected),
    /// `input/gamepad-button-down`.
    GamepadButtonDown(GamepadButtonDown<'a>),
    /// `input/gamepad-button-up`.
    GamepadButtonUp(GamepadButtonUp<'a>),
    /// `input/gamepad-axis`.
    GamepadAxis(GamepadAxis<'a>),
    /// `ui/clicked`.
    Clicked(Clicked),
    /// `ui/changed`.
    Changed(Changed<'a>),
    /// `ui/selected`: an option of a `select` widget was chosen.
    Selected(Selected),
    /// `ui/toggled`: a `checkbox` widget was clicked.
    Toggled(Toggled),
    /// `ui/value`: a `slider` widget was dragged.
    ValueChanged(ValueChanged),
    /// `ui/dropped`: a `draggable` was dropped on a `drop-target`.
    Dropped(Dropped),
    /// `ui/submitted`: Enter was pressed in a `text-edit` widget.
    Submitted(Submitted),
    /// `ui/key`: a key no widget took, for the `Screen` owner.
    KeyPressed(KeyPressed<'a>),
    /// `ui/appeared`: a `tile` is on screen for the first time.
    Appeared(Appeared),
    /// `ui/reached-end`: a `scroll` container neared its end.
    ReachedEnd(ReachedEnd),
    /// `web/panel-opened`.
    PanelOpened(PanelOpened<'a>),
    /// `web/panel-closed`.
    PanelClosed(PanelClosed<'a>),
    /// `web/panel-failed`.
    PanelFailed(PanelFailed<'a>),
    /// `web/page-message`.
    PageMessage(PageMessage<'a>),
    /// `renderer/display-changed`.
    DisplayChanged(DisplayChanged),
    /// `renderer/logical-canvas`.
    LogicalCanvas(LogicalCanvas),
    /// `renderer/captured`.
    Captured(Captured<'a>),
    /// `game-core/entity-transform`.
    EntityTransform(EntityTransform),
    /// `game-core/collision`.
    Collision(Collision),
    /// `instance/launched`.
    Launched(Launched<'a>),
    /// `ai/result`.
    AiResult(AiResult<'a>),
    /// `tray/selected`.
    TraySelected(TraySelected<'a>),
    /// `window-manager/window-opened`.
    WmWindowOpened(WmWindowOpened<'a>),
    /// `window-manager/window-closed`.
    WmWindowClosed(WmWindowClosed),
    /// `window-manager/window-focused`.
    WmWindowFocused(WmWindowFocused),
    /// `window-manager/window-minimized`.
    WmWindowMinimized(WmWindowMinimized),
    /// `window-manager/window-moved`.
    WmWindowMoved(WmWindowMoved),
    /// `window-manager/window-settled`.
    WmWindowSettled(WmWindowSettled),
    /// `window-manager/window-maximized`.
    WmWindowMaximized(WmWindowMaximized),
    /// `window-manager/drag-started`.
    WmDragStarted(WmDragStarted),
    /// `window-manager/dragging`.
    WmDragging(WmDragging),
    /// `window-manager/drag-ended`.
    WmDragEnded(WmDragEnded),
    /// `window-manager/monitors-changed`.
    WmMonitorsChanged(WmMonitorsChanged),
    /// `window-manager/hotkey-pressed`.
    WmHotkeyPressed(WmHotkeyPressed<'a>),
    /// `window-manager/overlay-clicked`.
    WmOverlayClicked(WmOverlayClicked<'a>),
    /// `window-manager/menu-chosen`.
    WmMenuChosen(WmMenuChosen<'a>),
    /// `deployment/result`.
    DeploymentResult(DeploymentResult<'a>),
    /// `os/result`.
    OsResult(OsResult<'a>),
    /// Caller-aware OS completion on os/reply.
    OsReply(OsReply<'a>),
    /// Any other topic, or a direct send (empty topic), as delivered.
    Other {
        /// The topic, empty for a direct send.
        topic: &'a str,
        /// The payload, undecoded.
        payload: &'a [u8],
    },
}

impl<'a> Inbound<'a> {
    /// Decodes `payload` by `topic`. A core topic whose payload is malformed
    /// is an error, so a version mismatch surfaces at the first message.
    pub fn decode(topic: &'a str, payload: &'a [u8]) -> Result<Self, DecodeError> {
        fn as_<'a, M: DecodeMessage<'a>>(
            payload: &'a [u8],
            wrap: fn(M) -> Inbound<'a>,
        ) -> Result<Inbound<'a>, DecodeError> {
            M::decode(payload).map(wrap)
        }
        match private_topic::short(topic) {
            Tick::TOPIC => as_(payload, Self::Tick),
            Phase::TOPIC => as_(payload, Self::Phase),
            LifecycleEvent::TOPIC => as_(payload, Self::Lifecycle),
            CloseRequested::TOPIC => as_(payload, Self::CloseRequested),
            KeyDown::TOPIC => as_(payload, Self::KeyDown),
            KeyUp::TOPIC => as_(payload, Self::KeyUp),
            MouseDown::TOPIC => as_(payload, Self::MouseDown),
            MouseUp::TOPIC => as_(payload, Self::MouseUp),
            MouseMove::TOPIC => as_(payload, Self::MouseMove),
            MouseWheel::TOPIC => as_(payload, Self::MouseWheel),
            GamepadConnected::TOPIC => as_(payload, Self::GamepadConnected),
            GamepadDisconnected::TOPIC => as_(payload, Self::GamepadDisconnected),
            GamepadButtonDown::TOPIC => as_(payload, Self::GamepadButtonDown),
            GamepadButtonUp::TOPIC => as_(payload, Self::GamepadButtonUp),
            GamepadAxis::TOPIC => as_(payload, Self::GamepadAxis),
            Clicked::TOPIC => as_(payload, Self::Clicked),
            Changed::TOPIC => as_(payload, Self::Changed),
            Selected::TOPIC => as_(payload, Self::Selected),
            Toggled::TOPIC => as_(payload, Self::Toggled),
            ValueChanged::TOPIC => as_(payload, Self::ValueChanged),
            Dropped::TOPIC => as_(payload, Self::Dropped),
            Submitted::TOPIC => as_(payload, Self::Submitted),
            KeyPressed::TOPIC => as_(payload, Self::KeyPressed),
            Appeared::TOPIC => as_(payload, Self::Appeared),
            ReachedEnd::TOPIC => as_(payload, Self::ReachedEnd),
            PanelOpened::TOPIC => as_(payload, Self::PanelOpened),
            PanelClosed::TOPIC => as_(payload, Self::PanelClosed),
            PanelFailed::TOPIC => as_(payload, Self::PanelFailed),
            PageMessage::TOPIC => as_(payload, Self::PageMessage),
            DisplayChanged::TOPIC => as_(payload, Self::DisplayChanged),
            LogicalCanvas::TOPIC => as_(payload, Self::LogicalCanvas),
            Captured::TOPIC => as_(payload, Self::Captured),
            GameEvent::TOPIC => as_(payload, Self::GameEvent),
            EntityTransform::TOPIC => as_(payload, Self::EntityTransform),
            Collision::TOPIC => as_(payload, Self::Collision),
            Launched::TOPIC => as_(payload, Self::Launched),
            AiResult::TOPIC => as_(payload, Self::AiResult),
            TraySelected::TOPIC => as_(payload, Self::TraySelected),
            WmWindowOpened::TOPIC => as_(payload, Self::WmWindowOpened),
            WmWindowClosed::TOPIC => as_(payload, Self::WmWindowClosed),
            WmWindowFocused::TOPIC => as_(payload, Self::WmWindowFocused),
            WmWindowMinimized::TOPIC => as_(payload, Self::WmWindowMinimized),
            WmWindowMoved::TOPIC => as_(payload, Self::WmWindowMoved),
            WmWindowSettled::TOPIC => as_(payload, Self::WmWindowSettled),
            WmWindowMaximized::TOPIC => as_(payload, Self::WmWindowMaximized),
            WmDragStarted::TOPIC => as_(payload, Self::WmDragStarted),
            WmDragging::TOPIC => as_(payload, Self::WmDragging),
            WmDragEnded::TOPIC => as_(payload, Self::WmDragEnded),
            WmMonitorsChanged::TOPIC => as_(payload, Self::WmMonitorsChanged),
            WmHotkeyPressed::TOPIC => as_(payload, Self::WmHotkeyPressed),
            WmOverlayClicked::TOPIC => as_(payload, Self::WmOverlayClicked),
            WmMenuChosen::TOPIC => as_(payload, Self::WmMenuChosen),
            DeploymentResult::TOPIC => as_(payload, Self::DeploymentResult),
            OsResult::TOPIC => as_(payload, Self::OsResult),
            OsReply::TOPIC => as_(payload, Self::OsReply),
            _ => Ok(Self::Other { topic, payload }),
        }
    }
}

#[cfg(test)]
mod tests;
