//! Checks that this crate encodes the conformance vectors of the contract
//! (`wit/vectors/vectors.txt`) to exactly their bytes.
//!
//! The vectors come first: they are what every implementation of the wire
//! format is tested against, and this crate is one of them. A new vector is
//! added there with `cargo wit add-vector`, and its message here; until both
//! exist, this test fails. An existing vector that no longer matches is an
//! ABI break (ADR-029), not a line to update.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use bones_engine_messages::ai::{Request as AiRequest, Result as AiResult};
use bones_engine_messages::audio::{LoadSound, PlayMusic, PlaySound, SetMusicVolume, StopMusic};
use bones_engine_messages::deployment::{
    Action as InstallAction, Outcome as InstallOutcome, Request as InstallRequest,
    Result as InstallResult,
};
use bones_engine_messages::extension_control::{Load, Reload, Unload};
use bones_engine_messages::game_area::{
    Defeated as AreaDefeated, Despawn as AreaDespawn, Interact as AreaInteract,
    Interacted as AreaInteracted, Load as AreaLoad, Loaded as AreaLoaded, Reward as AreaReward,
    Spawn as AreaSpawn, Transition as AreaTransition, Unload as AreaUnload,
    Unloaded as AreaUnloaded,
};
use bones_engine_messages::game_behaviours::{
    Actor as GameplayActor, Attack as GameplayAttack, Damage as GameplayDamage,
    Defeated as GameplayDefeated, Direction as GameplayDirection, Hit as GameplayHit,
    Pause as GameplayPause, Remove as GameplayRemove, State as GameplayState,
    Target as GameplayTarget,
};
use bones_engine_messages::game_core::{
    BodyKind, Collision, EntityOp, EntityOpMessage, EntityTransform, LoadTilemap, PhysicsWorlds,
    Shape, Sprite, SpritePresentation, TilesetImage,
};
use bones_engine_messages::game_ui::{
    Action as GameUiAction, Frame as GameUiFrame, Hide as GameUiHide, Image as GameUiImage,
    Set as GameUiSet, Show as GameUiShow, Value as GameUiValue,
};
use bones_engine_messages::gfx::{
    Clear, ClearDrawBatch, DrawCircle, DrawLine, DrawRect, DrawSprite, DrawText, DrawTriangle,
    LoadSprite, SetCamera, SetDisplay, TextAlign,
};
use bones_engine_messages::input::{
    GamepadAxis, GamepadButtonDown, GamepadButtonUp, GamepadConnected, GamepadDisconnected,
    KeyDown, KeyUp, MouseDown, MouseMove, MouseUp, MouseWheel,
};
use bones_engine_messages::instance::Launched;
use bones_engine_messages::lifecycle::{Event, LifecycleEvent};
use bones_engine_messages::os::{
    ClipboardAction, ClipboardRequest, DialogAction, DialogRequest, FetchAction, FetchRequest,
    OpenAction, OpenRequest, Reply as OsReply,
};
use bones_engine_messages::persistence::{Reply as StateReply, Request as StateRequest};
use bones_engine_messages::renderer::{Capture, Captured, DisplayChanged, LogicalCanvas, Scope};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::tray::{
    Item as TrayItem, ItemKind as TrayItemKind, Menu as TrayMenu, Selected as TraySelected,
};
use bones_engine_messages::ui::kinds::{
    Button, Checkbox, ColorPicker, EmptyState, Fit, Heading, Hyperlink, Icon, IconButton, Image,
    Label, Progress, Select, Selectable, Separator, Slider, Space, Spinner, Strong, TextEdit,
    TitleBar, Toast, Weak,
};
use bones_engine_messages::ui::{
    Appeared, Changed, Clicked, Dropped, FreeImage, KeyPressed, Layout, Modifiers, Node, PanelSide,
    ReachedEnd, Root, Selected, SetImage, Spec, Submitted, Toggled, ValueChanged, WidgetProps,
};
use bones_engine_messages::web::{
    ClosePanel, Command as WebCommand, Navigate, OpenPanel, PageMessage, PanelClosed, PanelFailed,
    PanelOpened, PanelSource, SendJson,
};
use bones_engine_messages::window::CloseRequested;
use bones_engine_messages::window_manager::{
    Capabilities as WmCapabilities, ClearOverlay as WmClearOverlay, DragEnded as WmDragEnded,
    DragStarted as WmDragStarted, Dragging as WmDragging, Focus as WmFocus,
    HotkeyPressed as WmHotkeyPressed, Menu as WmMenu, MenuChosen as WmMenuChosen,
    MenuItem as WmMenuItem, Minimize as WmMinimize, Monitor, MonitorsChanged as WmMonitorsChanged,
    Move as WmMove, OverlayClicked as WmOverlayClicked, Point, Rect,
    RegisterHotkey as WmRegisterHotkey, Restore as WmRestore, SetOverlay as WmSetOverlay,
    Snapshot as WmSnapshot, Trace as WmTrace, UnregisterHotkey as WmUnregisterHotkey, Window,
    WindowClosed as WmWindowClosed, WindowFocused as WmWindowFocused,
    WindowMaximized as WmWindowMaximized, WindowMinimized as WmWindowMinimized,
    WindowMoved as WmWindowMoved, WindowOpened as WmWindowOpened, WindowSettled as WmWindowSettled,
};
use bones_engine_messages::EncodeMessage;

/// One vector as this crate encodes it.
struct Vector {
    name: String,
    fields: String,
    hex: String,
}

/// Records a typed message as a vector, taking the topic from the type rather
/// than from a string a refactor could leave stale.
fn vector<M: EncodeMessage>(message: &M, fields: &str) -> Vector {
    Vector {
        name: M::TOPIC.to_string(),
        fields: fields.to_string(),
        hex: hex(&message.encode()),
    }
}

/// The properties of a widget kind, a payload inside `ui/spec`.
fn props<P: WidgetProps>(props: &P, fields: &str) -> Vector {
    send_vector(&format!("ui/spec:{}", P::KIND), props.encode(), fields)
}

/// A direct send or its reply, which has a name but no topic.
fn send_vector(name: &str, payload: Vec<u8>, fields: &str) -> Vector {
    Vector {
        name: name.to_string(),
        fields: fields.to_string(),
        hex: hex(&payload),
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(out, "{byte:02x}").expect("writing to a String cannot fail");
    }
    if out.is_empty() {
        out.push('-');
    }
    out
}

fn vectors() -> Vec<Vector> {
    let moved = Rect {
        x: -10,
        y: 20,
        w: 800,
        h: 600,
    };
    let held = Point { x: -5, y: 30 };
    vec![
        // -- core -------------------------------------------------------
        vector(&Tick { dt: 0.5 }, "dt=0.5"),
        vector(&bones_engine_messages::tick::Phase { phase: bones_engine_messages::tick::PhaseKind::PrePhysics, dt: 0.5 }, "phase=1;dt=0.5"),
        vector(
            &LifecycleEvent {
                event: Event::Loaded,
                extension: "hello",
            },
            "event=0;extension=hello",
        ),
        vector(
            &LifecycleEvent {
                event: Event::Stopped,
                extension: "hello",
            },
            "event=4;extension=hello",
        ),
        vector(&Load { extension: "notes" }, "extension=notes"),
        vector(&Unload { extension: "notes" }, "extension=notes"),
        vector(&Reload { extension: "notes" }, "extension=notes"),
        vector(&CloseRequested, "(no fields)"),
        // -- input ------------------------------------------------------
        vector(&KeyDown { key: "A" }, "key=A"),
        vector(&KeyUp { key: "Space" }, "key=Space"),
        vector(
            &MouseDown {
                button: 1,
                x: 12.5,
                y: -3.0,
            },
            "button=1;x=12.5;y=-3",
        ),
        vector(
            &MouseUp {
                button: 3,
                x: 0.0,
                y: 0.0,
            },
            "button=3;x=0;y=0",
        ),
        vector(
            &MouseMove {
                x: 100.0,
                y: 200.0,
                dx: -1.5,
                dy: 2.25,
            },
            "x=100;y=200;dx=-1.5;dy=2.25",
        ),
        vector(&MouseWheel { x: 0.0, y: 1.0 }, "x=0;y=1"),
        vector(&bones_engine_messages::input::Text { text: "Ada" }, "text=Ada"),
        vector(&bones_engine_messages::audio::Pause { paused: true }, "paused=true"),
        vector(&bones_engine_messages::game_effects::Pause { paused: true }, "paused=true"),
        vector(
            &bones_engine_messages::game_states::Push {
                pauses: 1,
                name: "pause",
            },
            "pauses=1;name=pause",
        ),
        vector(
            &bones_engine_messages::game_states::Replace {
                pauses: 0,
                name: "play",
            },
            "pauses=0;name=play",
        ),
        vector(
            &bones_engine_messages::game_states::Reset {
                pauses: 1,
                name: "start",
            },
            "pauses=1;name=start",
        ),
        vector(&bones_engine_messages::game_states::Pop { name: "pause" }, "name=pause"),
        vector(&bones_engine_messages::game_inspector::Overlay { on: true }, "on=true"),
        vector(
            &bones_engine_messages::game_states::Entered { name: "pause" },
            "name=pause",
        ),
        vector(
            &bones_engine_messages::game_states::Exited { name: "pause" },
            "name=pause",
        ),
        vector(
            &bones_engine_messages::game_states::Changed {
                paused: 7,
                stack: "play",
            },
            "paused=7;stack=play",
        ),
        vector(
            &bones_engine_messages::game_ui::Strings {
                language: "en",
                table: r#"{"start":"Start"}"#,
            },
            r#"language=en;table={"start":"Start"}"#,
        ),
        vector(&bones_engine_messages::game_ui::Language { code: "ru" }, "code=ru"),
        vector(&GamepadConnected { id: 7 }, "id=7"),
        vector(&GamepadDisconnected { id: 7 }, "id=7"),
        vector(
            &GamepadButtonDown {
                id: 0,
                button: "south",
            },
            "id=0;button=south",
        ),
        vector(
            &GamepadButtonUp {
                id: 0,
                button: "south",
            },
            "id=0;button=south",
        ),
        vector(
            &GamepadAxis {
                id: 0,
                axis: "leftx",
                value: -1.0,
            },
            "id=0;axis=leftx;value=-1",
        ),
        // -- gfx --------------------------------------------------------
        vector(
            &Clear {
                r: 0x11,
                g: 0x22,
                b: 0x33,
                a: 0xff,
            },
            "r=17;g=34;b=51;a=255",
        ),
        vector(&ClearDrawBatch, "(no fields)"),
        vector(
            &LoadSprite {
                id: 1,
                png_bytes: &[0x89, 0x50, 0x4e, 0x47],
            },
            "id=1;png_bytes=89504e47",
        ),
        vector(
            &DrawSprite {
                id: 1,
                dst_x: -4,
                dst_y: 8,
                dst_w: 16,
                dst_h: 32,
                src_x: 0,
                src_y: 0,
                src_w: 16,
                src_h: 16,
                layer: 3,
                angle: 90.0,
                flip_h: true,
                flip_v: false,
                tint: (255, 255, 255, 128),
            },
            "id=1;dst_x=-4;dst_y=8;dst_w=16;dst_h=32;src_x=0;src_y=0;src_w=16;src_h=16;layer=3;angle=90;flip_h=1;flip_v=0;tint_r=255;tint_g=255;tint_b=255;tint_a=128",
        ),
        vector(
            &DrawRect {
                x: 10,
                y: 20,
                w: 100,
                h: 50,
                filled: true,
                color: (255, 0, 0, 255),
                layer: 2,
                screen_space: false,
            },
            "x=10;y=20;w=100;h=50;filled=1;r=255;g=0;b=0;a=255;layer=2;screen_space=0",
        ),
        vector(
            &DrawLine {
                x1: 0,
                y1: 0,
                x2: -10,
                y2: 10,
                color: (0, 255, 0, 255),
                layer: 0,
            },
            "x1=0;y1=0;x2=-10;y2=10;r=0;g=255;b=0;a=255;layer=0",
        ),
        vector(
            &DrawCircle {
                x: 5,
                y: 5,
                radius: 9,
                filled: false,
                color: (0, 0, 255, 255),
                layer: 1,
            },
            "x=5;y=5;radius=9;filled=0;r=0;g=0;b=255;a=255;layer=1",
        ),
        vector(
            &DrawTriangle {
                x1: 0,
                y1: 0,
                x2: 4,
                y2: 0,
                x3: 2,
                y3: 4,
                filled: true,
                color: (1, 2, 3, 4),
                layer: 5,
            },
            "x1=0;y1=0;x2=4;y2=0;x3=2;y3=4;filled=1;r=1;g=2;b=3;a=4;layer=5",
        ),
        vector(
            &DrawText {
                text: "hi",
                x: -1,
                y: 2,
                size: 14,
                color: (255, 255, 255, 255),
                layer: 7,
                screen_space: true,
                align: TextAlign::Center,
            },
            "text=hi;x=-1;y=2;size=14;r=255;g=255;b=255;a=255;layer=7;screen_space=1;align=1",
        ),
        vector(
            &SetCamera {
                x: 1.5,
                y: -2.5,
                zoom: 2.0,
            },
            "x=1.5;y=-2.5;zoom=2",
        ),
        vector(
            &SetDisplay {
                width: 1280,
                height: 720,
                fullscreen: false,
            },
            "width=1280;height=720;fullscreen=0",
        ),
        // -- renderer ---------------------------------------------------
        vector(
            &DisplayChanged {
                width: 1920,
                height: 1080,
            },
            "width=1920;height=1080",
        ),
        vector(
            &LogicalCanvas {
                width: 320,
                height: 180,
            },
            "width=320;height=180",
        ),
        vector(
            &Capture {
                request_id: 7,
                scope: Scope::Canvas,
            },
            "request_id=7;scope=0",
        ),
        vector(
            &Capture {
                request_id: 8,
                scope: Scope::Window,
            },
            "request_id=8;scope=1",
        ),
        vector(
            &Captured {
                request_id: 7,
                scope: Scope::Canvas,
                width: 2,
                height: 1,
                png: &[0x89, 0x50, 0x4e, 0x47],
            },
            "request_id=7;scope=0;width=2;height=1;png=89504e47",
        ),
        // -- ui ---------------------------------------------------------
        vector(
            &Spec {
                root: Root::Window {
                    title: "notes".into(),
                },
                body: Node::container(
                    Layout::Vertical,
                    vec![
                        Label { text: "name".into() }.node(0),
                        TextEdit::new("ada").node(1),
                        Button::new("save")
                        .node(2),
                    ],
                ),
            },
            "root=window(notes);body=vertical#0[label#0(name),text-edit#1(ada),button#2(save)]",
        ),
        vector(
            &Spec {
                root: Root::Screen,
                body: Node::Container {
                    id: 3,
                    layout: Layout::Panel {
                        side: PanelSide::Left,
                    },
                    children: vec![Node::container(Layout::Grid { columns: 2 }, vec![])],
                },
            },
            "root=screen;body=panel(left)#3[grid(2)#0[]]",
        ),
        vector(&Clicked { id: 2 }, "id=2"),
        vector(
            &Changed {
                id: 1,
                text: "ada l",
            },
            "id=1;text=ada l",
        ),
        vector(&Selected { id: 3, index: 1 }, "id=3;index=1"),
        vector(&Toggled { id: 4, on: true }, "id=4;on=1"),
        vector(&ValueChanged { id: 5, value: 1.5 }, "id=5;value=1.5"),
        vector(
            &SetImage {
                handle: 2,
                width: 1,
                height: 1,
                rgba: &[0xff, 0x00, 0x00, 0xff],
            },
            "handle=2;width=1;height=1;rgba=ff0000ff",
        ),
        vector(&FreeImage { handle: 2 }, "handle=2"),
        vector(&Dropped { id: 6, payload: 9 }, "id=6;payload=9"),
        vector(&Submitted { id: 1 }, "id=1"),
        vector(&Appeared { id: 4 }, "id=4"),
        vector(&ReachedEnd { id: 5 }, "id=5"),
        vector(
            &KeyPressed {
                modifiers: Modifiers::default(),
                key: "Escape",
            },
            "ctrl=0;alt=0;shift=0;command=0;key=Escape",
        ),
        vector(
            &KeyPressed {
                modifiers: Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Modifiers::default()
                },
                key: "S",
            },
            "ctrl=1;alt=0;shift=1;command=0;key=S",
        ),
        // -- game-ui ----------------------------------------------------
        vector(
            &GameUiShow {
                screen: "pause",
                document: "{}",
            },
            "screen=pause;document={}",
        ),
        vector(&GameUiHide { screen: "pause" }, "screen=pause"),
        vector(
            &GameUiImage {
                name: "coin",
                png_bytes: &[0x89, 0x50, 0x4e, 0x47],
            },
            "name=coin;png_bytes=89504e47",
        ),
        vector(
            &GameUiSet {
                screen: "hud",
                name: "lives",
                value: GameUiValue::Bool(true),
            },
            "screen=hud;name=lives;tag=0;flag=1",
        ),
        vector(
            &GameUiSet {
                screen: "hud",
                name: "xp",
                value: GameUiValue::Number(0.5),
            },
            "screen=hud;name=xp;tag=1;number=0.5",
        ),
        vector(
            &GameUiSet {
                screen: "hud",
                name: "title",
                value: GameUiValue::Text("Hi"),
            },
            "screen=hud;name=title;tag=2;text=Hi",
        ),
        vector(
            &GameUiSet {
                screen: "menu",
                name: "rows",
                value: GameUiValue::List("[]"),
            },
            "screen=menu;name=rows;tag=3;records=[]",
        ),
        vector(
            &GameUiAction {
                owner: "menu",
                screen: "pause",
                action: "resume",
            },
            "owner=menu;screen=pause;action=resume",
        ),
        vector(&GameUiFrame { text: "label" }, "text=label"),
        // -- game-behaviours ---------------------------------------------------
        vector(
            &GameplayActor {
                entity_id: 7,
                config: "{}",
            },
            "entity_id=7;config={}",
        ),
        vector(&GameplayRemove { entity_id: 7 }, "entity_id=7"),
        vector(&GameplayTarget { entity_id: 1 }, "entity_id=1"),
        vector(&GameplayPause { paused: true }, "paused=1"),
        vector(
            &GameplayAttack {
                sequence: 3,
                x: 1.0,
                y: 2.0,
                direction: GameplayDirection::Left,
                reach: 56.0,
                half_width: 24.0,
                damage: 1,
            },
            "sequence=3;x=1;y=2;direction=2;reach=56;half_width=24;damage=1",
        ),
        vector(
            &GameplayHit {
                sequence: 3,
                entity_id: 7,
                x: 1.0,
                y: 2.0,
            },
            "sequence=3;entity_id=7;x=1;y=2",
        ),
        vector(
            &GameplayDamage {
                target: 1,
                amount: 1,
                source_x: 4.0,
                source_y: 5.0,
            },
            "target=1;amount=1;source_x=4;source_y=5",
        ),
        vector(
            &GameplayState {
                entity_id: 7,
                state: "walk",
            },
            "entity_id=7;state=walk",
        ),
        vector(
            &GameplayDefeated {
                entity_id: 7,
                x: 1.0,
                y: 2.0,
                rewards: "{}",
            },
            "entity_id=7;x=1;y=2;rewards={}",
        ),
        // -- area -------------------------------------------------------
        vector(&AreaLoad { area: "ruins" }, "area=ruins"),
        vector(&AreaUnload, "(no fields)"),
        vector(
            &AreaLoaded {
                api: 1,
                spawn_x: 1.0,
                spawn_y: 2.0,
                area: "ruins",
            },
            "api=1;spawn_x=1;spawn_y=2;area=ruins",
        ),
        vector(&AreaUnloaded { area: "ruins" }, "area=ruins"),
        vector(
            &AreaSpawn {
                x: 1.0,
                y: 2.0,
                name: "a",
                prefab: "slime",
            },
            "x=1;y=2;name=a;prefab=slime",
        ),
        vector(&AreaDespawn { name: "a" }, "name=a"),
        vector(
            &AreaReward {
                amount: 5,
                kind: "coins",
            },
            "amount=5;kind=coins",
        ),
        vector(&AreaTransition { area: "harbour" }, "area=harbour"),
        vector(
            &AreaInteract {
                x: 1.0,
                y: 2.0,
                reach: 40.0,
            },
            "x=1;y=2;reach=40",
        ),
        vector(&AreaInteracted { name: "merchant" }, "name=merchant"),
        vector(
            &AreaDefeated {
                name: "a",
                prefab: "slime",
            },
            "name=a;prefab=slime",
        ),
        // -- audio ------------------------------------------------------
        vector(
            &LoadSound {
                id: 4,
                bytes: &[0x52, 0x49, 0x46, 0x46],
            },
            "id=4;bytes=52494646",
        ),
        vector(
            &PlaySound {
                id: 4,
                volume: 0.75,
            },
            "id=4;volume=0.75",
        ),
        vector(
            &PlayMusic {
                id: 5,
                volume: 1.0,
            },
            "id=5;volume=1",
        ),
        vector(&StopMusic, "(no fields)"),
        vector(&SetMusicVolume { volume: 0.25 }, "volume=0.25"),
        // -- game-core --------------------------------------------------
        vector(
            &EntityOpMessage(EntityOp::Spawn {
                entity_id: 1,
                x: 32.0,
                y: 64.0,
                sprite: Some(Sprite {
                    sprite_id: 9,
                    frame_w: 16,
                    frame_h: 16,
                    frame_count: 4,
                    frame_duration: 0.1,
                }),
                square_color: (255, 0, 255, 255),
                shape: Shape::Rect,
                collider_half_w: 8.0,
                collider_half_h: 8.0,
                body_kind: BodyKind::Dynamic,
                worlds: PhysicsWorlds::RAPIER2D,
            }),
            "tag=0;entity_id=1;x=32;y=64;has_sprite=1;sprite_id=9;frame_w=16;frame_h=16;frame_count=4;frame_duration=0.1;r=255;g=0;b=255;a=255;shape=0;collider_half_w=8;collider_half_h=8;body_kind=0;worlds=1",
        ),
        vector(
            &EntityOpMessage(EntityOp::Spawn {
                entity_id: 2,
                x: 0.0,
                y: 0.0,
                sprite: None,
                square_color: (10, 20, 30, 255),
                shape: Shape::Triangle,
                collider_half_w: 4.0,
                collider_half_h: 4.0,
                body_kind: BodyKind::Fixed,
                worlds: PhysicsWorlds::BOTH,
            }),
            "tag=0;entity_id=2;x=0;y=0;has_sprite=0;sprite_id=0;frame_w=0;frame_h=0;frame_count=0;frame_duration=0;r=10;g=20;b=30;a=255;shape=1;collider_half_w=4;collider_half_h=4;body_kind=3;worlds=3",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetVelocity {
                entity_id: 1,
                vx: -50.0,
                vy: 0.0,
            }),
            "tag=1;entity_id=1;vx=-50;vy=0",
        ),
        vector(
            &EntityOpMessage(EntityOp::Despawn { entity_id: 1 }),
            "tag=2;entity_id=1",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetColor {
                entity_id: 1,
                color: (1, 2, 3, 4),
            }),
            "tag=3;entity_id=1;r=1;g=2;b=3;a=4",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetDebugHitboxes { enabled: true }),
            "tag=4;enabled=1",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetPaused { paused: false }),
            "tag=5;paused=0",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetCameraFollow {
                entity_id: 1,
                viewport_w: 320.0,
                viewport_h: 180.0,
                zoom: 2.0,
            }),
            "tag=6;entity_id=1;viewport_w=320;viewport_h=180;zoom=2",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetSprite {
                entity_id: 1,
                presentation: SpritePresentation {
                    sprite: Sprite {
                        sprite_id: 9,
                        frame_w: 16,
                        frame_h: 16,
                        frame_count: 4,
                        frame_duration: 0.1,
                    },
                    frames_per_row: 4,
                    draw_w: 32,
                    draw_h: 32,
                    looping: true,
                    advance_while_stopped: false,
                    flip_h: false,
                    flip_v: false,
                },
            }),
            "tag=7;entity_id=1;sprite_id=9;frame_w=16;frame_h=16;frame_count=4;frame_duration=0.1;frames_per_row=4;draw_w=32;draw_h=32;looping=1;advance_while_stopped=0;flip_h=0;flip_v=0",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetCameraSmoothing {
                responsiveness: 8.0,
            }),
            "tag=8;responsiveness=8",
        ),
        vector(&EntityOpMessage(EntityOp::Reset), "tag=9"),
        vector(
            &EntityOpMessage(EntityOp::SetSpriteTint {
                entity_id: 1,
                tint: (255, 128, 0, 255),
            }),
            "tag=10;entity_id=1;r=255;g=128;b=0;a=255",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetSpriteSource {
                entity_id: 1,
                source_x: 0,
                source_y: 96,
                pivot_x: 48.0,
                pivot_y: 78.0,
            }),
            "tag=11;entity_id=1;source_x=0;source_y=96;pivot_x=48;pivot_y=78",
        ),
        vector(
            &EntityOpMessage(EntityOp::ShakeCamera {
                amplitude: 4.0,
                duration: 0.25,
            }),
            "tag=12;amplitude=4;duration=0.25",
        ),
        vector(&EntityOpMessage(EntityOp::SetComponent { entity_id: 1, name: "score".into(), json: r#"{"value":3}"#.into() }), r#"tag=13;entity_id=1;name=score;json={"value":3}"#),
        vector(&EntityOpMessage(EntityOp::RemoveComponent { entity_id: 1, name: "score".into() }), "tag=14;entity_id=1;name=score"),
        vector(&EntityOpMessage(EntityOp::ClearTilemap), "tag=15"),
        vector(
            &EntityOpMessage(EntityOp::RemoveCollider { entity_id: 7 }),
            "tag=16;entity_id=7",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetPosition { entity_id: 7, x: 1.5, y: -2.0 }),
            "tag=17;entity_id=7;x=1.5;y=-2",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetCameraZoom { zoom: 2.0 }),
            "tag=18;zoom=2",
        ),
        vector(
            &EntityOpMessage(EntityOp::SetCameraBounds { min_x: -1.0, min_y: 0.0, max_x: 100.0, max_y: 50.0 }),
            "tag=19;min_x=-1;min_y=0;max_x=100;max_y=50",
        ),
        vector(&EntityOpMessage(EntityOp::SetCameraLookAhead { distance: 40.0 }), "tag=20;distance=40"),
        vector(
            &EntityOpMessage(EntityOp::SetCameraView { view: 1, entity_id: 7, left: 600, top: 8, width: 192, height: 108, zoom: 0.25 }),
            "tag=21;view=1;entity_id=7;left=600;top=8;width=192;height=108;zoom=0.25",
        ),
        vector(
            &bones_engine_messages::gfx::SetView { view: 1, x: 600, y: 8, w: 192, h: 108, camera_x: -4.0, camera_y: 2.5, zoom: 0.25 },
            "view=1;x=600;y=8;w=192;h=108;camera_x=-4;camera_y=2.5;zoom=0.25",
        ),
        vector(&bones_engine_messages::game::Event { name: "door.opened", entity: 1, data: "{}" }, "name=door.opened;entity=1;data={}"),
        vector(&bones_engine_messages::audio::PlayOn { id: 3, volume: 0.5, bus: "voice" }, "id=3;volume=0.5;bus=voice"),
        vector(&bones_engine_messages::audio::PlayAt { id: 3, volume: 1.0, x: 10.0, y: -2.0, range: 400.0 }, "id=3;volume=1;x=10;y=-2;range=400"),
        vector(&bones_engine_messages::audio::SetListener { x: 1.5, y: 2.0 }, "x=1.5;y=2"),
        vector(&bones_engine_messages::audio::SetBus { volume: 0.25, muted: true, bus: "music" }, "volume=0.25;muted=true;bus=music"),
        vector(&bones_engine_messages::audio::Bus { volume: 1.0, muted: false, bus: "master" }, "volume=1;muted=false;bus=master"),
        vector(&bones_engine_messages::audio::Duck { level: 0.25, seconds: 2.0 }, "level=0.25;seconds=2"),
        vector(&bones_engine_messages::game_input::Bind { bindings: r#"{"attack":["Space"]}"# }, r#"bindings={"attack":["Space"]}"#),
        vector(&bones_engine_messages::game_input::Capture { action: "attack" }, "action=attack"),
        vector(&bones_engine_messages::game_input::Bound { action: "attack", binding: "pad:a" }, "action=attack;binding=pad:a"),
        vector(&bones_engine_messages::game_input::Pressed { action: "move_left" }, "action=move_left"),
        vector(&bones_engine_messages::game_input::Released { action: "move_left" }, "action=move_left"),
        vector(&bones_engine_messages::game_input::Axis { x: -1.0, y: 0.5, action: "move" }, "x=-1;y=0.5;action=move"),
        vector(&bones_engine_messages::game_input::Player { player: 2, config: r#"{"device":"pad:2"}"# }, r#"player=2;config={"device":"pad:2"}"#),
        vector(&bones_engine_messages::game_effects::Fade { r: 0, g: 0, b: 0, a: 255, duration: 0.25 }, "r=0;g=0;b=0;a=255;duration=0.25"),
        vector(&bones_engine_messages::game_effects::Particles { x: 1.5, y: 2.0, count: 8, speed: 60.0, life: 0.5, size: 3.0, r: 255, g: 200, b: 0, a: 255 }, "x=1.5;y=2;count=8;speed=60;life=0.5;size=3;r=255;g=200;b=0;a=255"),
        vector(&bones_engine_messages::game_effects::Play { name: "flash", id: 5, params: "{}" }, "name=flash;id=5;params={}"),
        vector(&bones_engine_messages::game_effects::Stop { id: 5 }, "id=5"),
        vector(&bones_engine_messages::game_behaviours::Tween { entity_id: 7, spec: "{}" }, "entity_id=7;spec={}"),
        vector(&bones_engine_messages::game_behaviours::Timer { entity_id: 7, spec: "{}" }, "entity_id=7;spec={}"),
        vector(&bones_engine_messages::game_behaviours::Gravity { y: 900.0 }, "y=900"),
        vector(&bones_engine_messages::game_effects::ScriptEffect { name: "flash" }, "name=flash"),
        vector(&bones_engine_messages::game_behaviours::ScriptBehaviour { phase: 1, priority: -5, moves: true, name: "circle" }, "phase=1;priority=-5;moves=1;name=circle"),
        vector(&bones_engine_messages::game_behaviours::Untarget { entity_id: 1 }, "entity_id=1"),
        vector(&bones_engine_messages::game_behaviours::Obstacles { rects: "[[10,10,4,4]]" }, "rects=[[10,10,4,4]]"),
        vector(&bones_engine_messages::game_behaviours::Projectile { id: 3, owner: 100001, x: 1.0, y: 2.0, vx: -120.0, vy: 0.0, kind: "spit" }, "id=3;owner=100001;x=1;y=2;vx=-120;vy=0;kind=spit"),
        vector(&bones_engine_messages::game_behaviours::ProjectileEnd { id: 3, x: 4.0, y: 2.0 }, "id=3;x=4;y=2"),
        vector(&bones_engine_messages::game_area::Entered { name: "dock" }, "name=dock"),
        vector(&bones_engine_messages::game_area::Exited { name: "dock" }, "name=dock"),
        vector(&bones_engine_messages::game_area::Picked { name: "coin-1", prefab: "coin" }, "name=coin-1;prefab=coin"),
        vector(&bones_engine_messages::game_area::SetFlag { key: "paid", value: "yes" }, "key=paid;value=yes"),
        vector(&bones_engine_messages::game_area::ClearFlags, ""),
        vector(&bones_engine_messages::game_area::SaveSlot { slot: 1, data: r#"{"coins":2}"# }, r#"slot=1;data={"coins":2}"#),
        vector(&bones_engine_messages::game_area::LoadSlot { slot: 1 }, "slot=1"),
        vector(&bones_engine_messages::game_area::ClearSlot { slot: 2 }, "slot=2"),
        vector(&bones_engine_messages::game_area::SlotLoaded { slot: 1, x: 4.0, y: -8.0, area: "hills", data: "d" }, "slot=1;x=4;y=-8;area=hills;data=d"),
        vector(&bones_engine_messages::game_area::Slots { list: "[]" }, "list=[]"),
        vector(&bones_engine_messages::game_area::Flags { area: "white-harbour", flags: r#"{"paid":"yes"}"# }, r#"area=white-harbour;flags={"paid":"yes"}"#),
        vector(
            &EntityTransform {
                entity_id: 3,
                x: 1.25,
                y: -1.25,
            },
            "entity_id=3;x=1.25;y=-1.25",
        ),
        vector(
            &Collision {
                entity_id_a: 1,
                entity_id_b: 2,
            },
            "entity_id_a=1;entity_id_b=2",
        ),
        vector(
            &LoadTilemap {
                tmx_bytes: &[0x3c, 0x3f, 0x78, 0x6d],
                tileset_images: vec![TilesetImage {
                    name: "tiles",
                    sprite_id: 1,
                    png_bytes: &[0x89, 0x50],
                }],
            },
            "tmx_bytes=3c3f786d;count=1;images=tiles(1,8950)",
        ),
        // -- web --------------------------------------------------------
        vector(
            &PanelOpened {
                owner: "dashboard",
                panel: "main",
            },
            "owner=dashboard;panel=main",
        ),
        vector(
            &PanelClosed {
                owner: "dashboard",
                panel: "main",
            },
            "owner=dashboard;panel=main",
        ),
        vector(
            &PanelFailed {
                owner: "dashboard",
                panel: "main",
                reason: "no webview",
            },
            "owner=dashboard;panel=main;reason=no webview",
        ),
        vector(
            &PageMessage {
                owner: "dashboard",
                panel: "main",
                json: "{\"a\":1}",
            },
            "owner=dashboard;panel=main;json={\"a\":1}",
        ),
        // -- instance -----------------------------------------------------
        vector(
            &Launched {
                args: vec!["--x", "y"],
                cwd: "/home/me",
            },
            "cwd=/home/me;count=2;args=--x,y",
        ),
        // -- window-manager ----------------------------------------------
        vector(&WmWindowOpened { window: Window { id: 7, title: "t", class: "c", rect: Rect { x: 1, y: 2, w: 3, h: 4 }, monitor: 9, minimized: false, maximized: true } }, "id=7;title=t;class=c;x=1;y=2;w=3;h=4;monitor=9;minimized=0;maximized=1"),
        vector(&WmWindowClosed { id: 7 }, "id=7"),
        vector(&WmWindowSettled { id: 7, rect: Rect { x: 1, y: 2, w: 3, h: 4 }, requested: Rect { x: 1, y: 2, w: 3, h: 4 } }, "id=7;x=1;y=2;w=3;h=4;requested_x=1;requested_y=2;requested_w=3;requested_h=4"),
        vector(&WmWindowMaximized { id: 7, maximized: true }, "id=7;maximized=1"),
        vector(&WmDragging { id: 7, rect: Rect { x: 1, y: 2, w: 3, h: 4 }, cursor: Point { x: 5, y: 6 } }, "id=7;x=1;y=2;w=3;h=4;cursor_x=5;cursor_y=6"),
        vector(&WmMonitorsChanged { monitors: vec![Monitor { id: 9, rect: Rect { x: 1, y: 2, w: 3, h: 4 }, work: Rect { x: 1, y: 2, w: 3, h: 4 }, corner_radius: 8 }] }, "count=1;monitors=9(1,2,3,4,1,2,3,4,8)"),
        vector(&WmHotkeyPressed { owner: "tiler", id: "focus_left" }, "owner=tiler;id=focus_left"),
        vector(&WmMenuChosen { owner: "tiler", id: "m", item: Some(2) }, "owner=tiler;id=m;chosen=1;item=2"),
        vector(&WmMove { id: 7, rect: Rect { x: 1, y: 2, w: 3, h: 4 }, raise: true, delay: 0 }, "id=7;x=1;y=2;w=3;h=4;raise=1;delay=0"),
        vector(&WmRegisterHotkey { id: "focus_left", keys: "alt+left" }, "id=focus_left;keys=alt+left"),
        vector(&WmSetOverlay { id: "focus", rect: Rect { x: 1, y: 2, w: 3, h: 4 }, color: "#00bcd4", width: 3, fill: 0.0, radius: 8, badge: "", attach: 7, fade_in: 0 }, "id=focus;x=1;y=2;w=3;h=4;color=#00bcd4;width=3;fill=0;radius=8;badge=;attach=7;fade_in=0"),
        vector(&WmMenu { id: "m", at: Point { x: 5, y: 6 }, accent: "", items: vec![WmMenuItem { id: 2, label: "w", checked: true, window: 7 }] }, "id=m;at_x=5;at_y=6;accent=;count=1;items=2(w,1,7)"),
        send_vector("window-manager/snapshot", WmSnapshot { capabilities: WmCapabilities { list: true, ..Default::default() }, platform: "x11", windows: vec![], monitors: vec![], focused: 0 }.encode(), "list=1;move_windows=0;focus=0;minimize=0;hotkeys=0;overlays=0;menus=0;platform=x11;window_count=0;windows=;monitor_count=0;monitors=;focused=0"),
        // -- ai -----------------------------------------------------------
        vector(
            &AiRequest {
                request_id: 7,
                request: r#"{"action":"describe"}"#,
            },
            r#"request_id=7;request={"action":"describe"}"#,
        ),
        vector(
            &AiResult {
                requester: "editor",
                request_id: 7,
                result: r#"{"findings":[]}"#,
            },
            r#"requester=editor;request_id=7;result={"findings":[]}"#,
        ),
        // -- tray ---------------------------------------------------------
        vector(
            &TrayMenu {
                tooltip: "App",
                items: vec![TrayItem {
                    id: "show",
                    label: "Show",
                    kind: TrayItemKind::Check,
                    checked: true,
                    enabled: true,
                }],
            },
            "tooltip=App;count=1;items=show(Show,1,1,1)",
        ),
        vector(&TraySelected { id: "show" }, "id=show"),
        // -- os -----------------------------------------------------------
        vector(
            &OpenRequest {
                request_id: 4,
                action: OpenAction::Url,
                value: "https://example.com",
            },
            "request_id=4;action=2;value=https://example.com",
        ),
        vector(
            &ClipboardRequest {
                request_id: 5,
                action: ClipboardAction::Read,
                value: "",
            },
            "request_id=5;action=0;value=",
        ),
        vector(
            &DialogRequest {
                request_id: 6,
                action: DialogAction::PickFile,
                value: "Open",
            },
            "request_id=6;action=3;value=Open",
        ),
        vector(
            &DialogRequest {
                request_id: 8,
                action: DialogAction::SaveFile,
                value: "notes.md",
            },
            "request_id=8;action=7;value=notes.md",
        ),
        vector(
            &FetchRequest {
                request_id: 7,
                action: FetchAction::Url,
                value: "https://example.com/a.png",
            },
            "request_id=7;action=6;value=https://example.com/a.png",
        ),
        vector(
            &OsReply { request_id: 5, accepted: true, value: "copied", error: "" },
            "request_id=5;accepted=1;value=copied;error=",
        ),
        vector(
            &OsReply { request_id: 5, accepted: false, value: "", error: "busy" },
            "request_id=5;accepted=0;value=;error=busy",
        ),
        // -- install ------------------------------------------------------
        vector(
            &InstallRequest {
                request_id: 3,
                action: InstallAction::Register,
            },
            "request_id=3;action=4",
        ),
        vector(
            &InstallResult {
                request_id: 3,
                outcome: InstallOutcome::Registered { registered: true },
            },
            "request_id=3;tag=6;registered=1",
        ),
        vector(
            &InstallRequest {
                request_id: 1,
                action: InstallAction::Check,
            },
            "request_id=1;action=0",
        ),
        vector(
            &InstallRequest {
                request_id: 2,
                action: InstallAction::LastApplied,
            },
            "request_id=2;action=3",
        ),
        vector(
            &InstallResult {
                request_id: 1,
                outcome: InstallOutcome::Available { version: "1.2.0" },
            },
            "request_id=1;tag=0;version=1.2.0",
        ),
        vector(
            &InstallResult {
                request_id: 1,
                outcome: InstallOutcome::UpToDate,
            },
            "request_id=1;tag=1",
        ),
        vector(
            &InstallResult {
                request_id: 2,
                outcome: InstallOutcome::Staged { version: "1.2.0" },
            },
            "request_id=2;tag=2;version=1.2.0",
        ),
        vector(
            &InstallResult {
                request_id: 3,
                outcome: InstallOutcome::Installed { fresh: true },
            },
            "request_id=3;tag=3;fresh=true",
        ),
        vector(
            &InstallResult {
                request_id: 4,
                outcome: InstallOutcome::LastApplied {
                    previous: Some("1.1.0"),
                    current: "1.2.0",
                },
            },
            "request_id=4;tag=4;has_previous=true;previous=1.1.0;current=1.2.0",
        ),
        vector(
            &InstallResult {
                request_id: 5,
                outcome: InstallOutcome::Failed { reason: "offline" },
            },
            "request_id=5;tag=5;reason=offline",
        ),
        // -- direct sends -----------------------------------------------
        send_vector(
            "web",
            WebCommand::Open(OpenPanel {
                panel: "main",
                source: PanelSource::Html("<p>hi</p>"),
            })
            .encode(),
            "tag=0;panel=main;source_kind=0;source=<p>hi</p>",
        ),
        send_vector(
            "web",
            WebCommand::Open(OpenPanel {
                panel: "main",
                source: PanelSource::Url("https://example.test"),
            })
            .encode(),
            "tag=0;panel=main;source_kind=1;source=https://example.test",
        ),
        send_vector(
            "web",
            WebCommand::Close(ClosePanel { panel: "main" }).encode(),
            "tag=1;panel=main",
        ),
        send_vector(
            "web",
            WebCommand::Navigate(Navigate {
                panel: "main",
                url: "https://example.test/next",
            })
            .encode(),
            "tag=2;panel=main;url=https://example.test/next",
        ),
        send_vector(
            "web",
            WebCommand::SendJson(SendJson {
                panel: "main",
                json: "{\"b\":2}",
            })
            .encode(),
            "tag=3;panel=main;json={\"b\":2}",
        ),
        send_vector("persistence", StateRequest::Load.encode(), "tag=0"),
        send_vector(
            "persistence",
            StateRequest::Save(&[1, 2, 3]).encode(),
            "tag=1;bytes=010203",
        ),
        send_vector("files", b"config/theme.json".to_vec(), "path=config/theme.json"),
        send_vector("files/reply", b"{}".to_vec(), "bytes=7b7d"),
        send_vector("web/reply", Vec::new(), "(no fields)"),
        send_vector(
            "persistence/reply",
            StateReply::State(&[1, 2, 3]).encode(),
            "tag=0;bytes=010203",
        ),
        send_vector("persistence/reply", StateReply::Saved.encode(), "tag=1"),
        send_vector(
            "persistence/reply",
            StateReply::Failed("disk full").encode(),
            "tag=2;reason=disk full",
        ),
        send_vector("game-core", b"{\"entity\":7}".to_vec(), "query={\"entity\":7}"),
        send_vector("game-core/reply", b"[3,7]".to_vec(), "result=[3,7]"),
        send_vector("window-manager", Vec::new(), "(no fields)"),
        // -- the properties of each widget kind -------------------------
        props(&Label::new("name"), "text=name"),
        props(
            &TextEdit::multiline("ada")
                .hint("Name")
                .focused(true)
                .error("Taken")
                .monospace(true),
            "text=ada;hint=Name;disabled=false;focused=true;error=Taken;rows=4;monospace=true",
        ),
        props(&Button::new("Save").disabled(true), "label=Save;disabled=true"),
        props(&Heading::new("Library"), "text=Library"),
        props(&Weak::new("12 items"), "text=12 items"),
        props(&Strong::new("Ada"), "text=Ada"),
        props(&Selectable::new("Groups", true), "label=Groups;selected=true"),
        props(
            &Select::new(["Local", "Remote"]).selected(Some(1)).placeholder("Source"),
            "selected=1;placeholder=Source;options=Local,Remote",
        ),
        props(&Checkbox::new("Log", true), "label=Log;checked=true"),
        props(
            &Slider::new(1.25, 0.5, 2.0).suffix(" px"),
            "value=1.25;min=0.5;max=2;suffix= px",
        ),
        props(&ColorPicker::new("#00bcd4").alpha(true), "color=#00bcd4;alpha=true"),
        props(&Separator, "(no fields)"),
        props(
            &Hyperlink::new("Site", "https://example.com"),
            "label=Site;url=https://example.com",
        ),
        props(&Spinner, "(no fields)"),
        props(&Space::new(8.0), "amount=8"),
        props(
            &Image::new(7).size(120.0, 0.0).fit(Fit::Cover).corner(6.0),
            "handle=7;width=120;height=0;fit=1;corner=6",
        ),
        props(&Icon::new("trash-2").size(24.0), "name=trash-2;size=24"),
        props(
            &EmptyState::new("No images").icon("image").detail("Add some"),
            "icon=image;title=No images;detail=Add some",
        ),
        props(&Progress::new(0.5).text("Loading"), "fraction=0.5;text=Loading"),
        props(
            &IconButton::new("download", "Save").primary(true),
            "icon=download;label=Save;primary=true;disabled=false",
        ),
        props(&Toast::new("Saved"), "text=Saved"),
        props(&TitleBar::new("Library").icon(1), "title=Library;icon=1"),
        // -- window-manager, the rest -----------------------------------
        vector(&WmWindowFocused { id: 7 }, "id=7"),
        vector(&WmWindowMinimized { id: 7 }, "id=7"),
        vector(&WmFocus { id: 7 }, "id=7"),
        vector(&WmMinimize { id: 7 }, "id=7"),
        vector(&WmRestore { id: 7 }, "id=7"),
        vector(
            &WmWindowMoved { id: 7, rect: moved },
            "id=7;x=-10;y=20;w=800;h=600",
        ),
        vector(
            &WmDragStarted { id: 7, cursor: held },
            "id=7;cursor_x=-5;cursor_y=30",
        ),
        vector(
            &WmDragEnded { id: 7, rect: moved, cursor: held },
            "id=7;x=-10;y=20;w=800;h=600;cursor_x=-5;cursor_y=30",
        ),
        vector(&WmOverlayClicked { owner: "tiler", id: "badge" }, "owner=tiler;id=badge"),
        vector(&WmTrace { on: true }, "on=true"),
        vector(&WmUnregisterHotkey { id: "left" }, "id=left"),
        vector(&WmClearOverlay { id: "border" }, "id=border"),
    ]
}

#[test]
fn this_crate_encodes_exactly_the_vectors_of_the_contract() {
    let contract: BTreeSet<String> = bones_engine_messages::VECTORS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect();
    let encoded: BTreeSet<String> = vectors()
        .iter()
        .map(|vector| format!("{} {} {}", vector.name, vector.hex, vector.fields))
        .collect();

    let missing: Vec<_> = contract.difference(&encoded).collect();
    let extra: Vec<_> = encoded.difference(&contract).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "wit/vectors/vectors.txt and this crate disagree.\n\
         In the contract, but not encoded here (add the message to this file, or fix the \
         codec): {missing:#?}\n\
         Encoded here, but not in the contract (add it with `cargo wit add-vector`, or fix \
         the codec): {extra:#?}"
    );
}
