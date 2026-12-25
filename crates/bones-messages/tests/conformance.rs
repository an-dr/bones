//! Generates the conformance vectors shipped in `wit/vectors/` and checks the
//! committed file still matches what this crate actually encodes.
//!
//! The vectors are what a non-Rust implementation tests against
//! (`wit/docs/wire-format.md`), so the one thing that must never happen is the
//! shipped file describing an encoding the engine no longer produces. Deriving
//! the file from `EncodeMessage` rather than writing it by hand makes that
//! impossible: the bytes in it are, by construction, the bytes on the bus.
//!
//! Regenerate after an intentional encoding change:
//!
//! ```text
//! cargo xtask vectors
//! ```
//!
//! That is a deliberate act. An encoding change is an ABI break
//! (`wit/docs/wire-format.md`, ADR-029), so the diff it produces is meant to be
//! read, not waved through.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bones_messages::ai::{Request as AiRequest, Result as AiResult};
use bones_messages::area::{
    Defeated as AreaDefeated, Despawn as AreaDespawn, Interact as AreaInteract,
    Interacted as AreaInteracted, Load as AreaLoad, Loaded as AreaLoaded, Reward as AreaReward,
    Spawn as AreaSpawn, Transition as AreaTransition, Unload as AreaUnload,
    Unloaded as AreaUnloaded,
};
use bones_messages::audio::{LoadSound, PlayMusic, PlaySound, SetMusicVolume, StopMusic};
use bones_messages::extension_control::{Load, Reload, Unload};
use bones_messages::game_core::{
    BodyKind, Collision, EntityOp, EntityOpMessage, EntityTransform, LoadTilemap, PhysicsWorlds,
    Shape, Sprite, SpritePresentation, TilesetImage,
};
use bones_messages::game_ui::{
    Action as GameUiAction, Frame as GameUiFrame, Hide as GameUiHide, Image as GameUiImage,
    Set as GameUiSet, Show as GameUiShow, Value as GameUiValue,
};
use bones_messages::gameplay::{
    Actor as GameplayActor, Attack as GameplayAttack, Damage as GameplayDamage,
    Defeated as GameplayDefeated, Direction as GameplayDirection, Hit as GameplayHit,
    Pause as GameplayPause, Remove as GameplayRemove, State as GameplayState,
    Target as GameplayTarget,
};
use bones_messages::gfx::{
    Clear, ClearDrawBatch, DrawCircle, DrawLine, DrawRect, DrawSprite, DrawText, DrawTriangle,
    LoadSprite, SetCamera, SetDisplay, TextAlign,
};
use bones_messages::input::{
    GamepadAxis, GamepadButtonDown, GamepadButtonUp, GamepadConnected, GamepadDisconnected,
    KeyDown, KeyUp, MouseDown, MouseMove, MouseUp, MouseWheel,
};
use bones_messages::install::{
    Action as InstallAction, Outcome as InstallOutcome, Request as InstallRequest,
    Result as InstallResult,
};
use bones_messages::instance::Launched;
use bones_messages::lifecycle::{Event, LifecycleEvent};
use bones_messages::os::{
    Action as OsAction, Reply as OsReply, Request as OsRequest, Result as OsResult,
};
use bones_messages::persistence::Save;
use bones_messages::renderer::{Capture, Captured, DisplayChanged, LogicalCanvas, Scope};
use bones_messages::tick::Tick;
use bones_messages::tray::{
    Item as TrayItem, ItemKind as TrayItemKind, Menu as TrayMenu, Selected as TraySelected,
};
use bones_messages::ui::kinds::{Button, Label, TextEdit};
use bones_messages::ui::{
    Appeared, Changed, Clicked, Dropped, FreeImage, KeyPressed, Layout, Node, PanelSide,
    ReachedEnd, Root, Selected, SetImage, Spec, Submitted, Toggled, ValueChanged, WidgetProps,
};
use bones_messages::web::{
    ClosePanel, Command as WebCommand, Navigate, OpenPanel, PageMessage, PanelClosed, PanelFailed,
    PanelOpened, PanelSource, SendJson,
};
use bones_messages::window::CloseRequested;
use bones_messages::window_manager::{
    Capabilities as WmCapabilities, Dragging as WmDragging, HotkeyPressed as WmHotkeyPressed,
    Menu as WmMenu, MenuChosen as WmMenuChosen, MenuItem as WmMenuItem, Monitor,
    MonitorsChanged as WmMonitorsChanged, Move as WmMove, Point, Rect,
    RegisterHotkey as WmRegisterHotkey, SetOverlay as WmSetOverlay, Snapshot as WmSnapshot, Window,
    WindowClosed as WmWindowClosed, WindowMaximized as WmWindowMaximized,
    WindowOpened as WmWindowOpened, WindowSettled as WmWindowSettled,
};
use bones_messages::EncodeMessage;

/// One row of the shipped file: what to encode, and the bytes it becomes.
struct Vector {
    topic: &'static str,
    fields: String,
    hex: String,
}

/// Records a typed message as a vector, taking the topic from the type rather
/// than from a string a refactor could leave stale.
fn vector<M: EncodeMessage>(message: &M, fields: &str) -> Vector {
    Vector {
        topic: M::TOPIC,
        fields: fields.to_string(),
        hex: hex(&message.encode()),
    }
}

/// A direct-send payload, which has an endpoint rather than a topic.
fn send_vector(endpoint: &'static str, payload: Vec<u8>, fields: &str) -> Vector {
    Vector {
        topic: endpoint,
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
    vec![
        // -- core -------------------------------------------------------
        vector(&Tick { dt: 0.5 }, "dt=0.5"),
        vector(&bones_messages::tick::Phase { phase: bones_messages::tick::PhaseKind::PrePhysics, dt: 0.5 }, "phase=1;dt=0.5"),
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
        vector(&bones_messages::input::Text { text: "Ada" }, "text=Ada"),
        vector(&bones_messages::audio::Pause { paused: true }, "paused=true"),
        vector(&bones_messages::effects::Pause { paused: true }, "paused=true"),
        vector(
            &bones_messages::states::Push {
                pauses: 1,
                name: "pause",
            },
            "pauses=1;name=pause",
        ),
        vector(
            &bones_messages::states::Replace {
                pauses: 0,
                name: "play",
            },
            "pauses=0;name=play",
        ),
        vector(
            &bones_messages::states::Reset {
                pauses: 1,
                name: "start",
            },
            "pauses=1;name=start",
        ),
        vector(&bones_messages::states::Pop { name: "pause" }, "name=pause"),
        vector(&bones_messages::inspector::Overlay { on: true }, "on=true"),
        vector(
            &bones_messages::states::Entered { name: "pause" },
            "name=pause",
        ),
        vector(
            &bones_messages::states::Exited { name: "pause" },
            "name=pause",
        ),
        vector(
            &bones_messages::states::Changed {
                paused: 7,
                stack: "play",
            },
            "paused=7;stack=play",
        ),
        vector(
            &bones_messages::game_ui::Strings {
                language: "en",
                table: r#"{"start":"Start"}"#,
            },
            r#"language=en;table={"start":"Start"}"#,
        ),
        vector(&bones_messages::game_ui::Language { code: "ru" }, "code=ru"),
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
        vector(&KeyPressed { key: "Escape" }, "key=Escape"),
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
        // -- gameplay ---------------------------------------------------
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
            &bones_messages::gfx::SetView { view: 1, x: 600, y: 8, w: 192, h: 108, camera_x: -4.0, camera_y: 2.5, zoom: 0.25 },
            "view=1;x=600;y=8;w=192;h=108;camera_x=-4;camera_y=2.5;zoom=0.25",
        ),
        vector(&bones_messages::game::Event { name: "door.opened", entity: 1, data: "{}" }, "name=door.opened;entity=1;data={}"),
        vector(&bones_messages::audio::PlayOn { id: 3, volume: 0.5, bus: "voice" }, "id=3;volume=0.5;bus=voice"),
        vector(&bones_messages::audio::PlayAt { id: 3, volume: 1.0, x: 10.0, y: -2.0, range: 400.0 }, "id=3;volume=1;x=10;y=-2;range=400"),
        vector(&bones_messages::audio::SetListener { x: 1.5, y: 2.0 }, "x=1.5;y=2"),
        vector(&bones_messages::audio::SetBus { volume: 0.25, muted: true, bus: "music" }, "volume=0.25;muted=true;bus=music"),
        vector(&bones_messages::audio::Bus { volume: 1.0, muted: false, bus: "master" }, "volume=1;muted=false;bus=master"),
        vector(&bones_messages::audio::Duck { level: 0.25, seconds: 2.0 }, "level=0.25;seconds=2"),
        vector(&bones_messages::actions::Bind { bindings: r#"{"attack":["Space"]}"# }, r#"bindings={"attack":["Space"]}"#),
        vector(&bones_messages::actions::Capture { action: "attack" }, "action=attack"),
        vector(&bones_messages::actions::Bound { action: "attack", binding: "pad:a" }, "action=attack;binding=pad:a"),
        vector(&bones_messages::actions::Pressed { action: "move_left" }, "action=move_left"),
        vector(&bones_messages::actions::Released { action: "move_left" }, "action=move_left"),
        vector(&bones_messages::actions::Axis { x: -1.0, y: 0.5, action: "move" }, "x=-1;y=0.5;action=move"),
        vector(&bones_messages::actions::Player { player: 2, config: r#"{"device":"pad:2"}"# }, r#"player=2;config={"device":"pad:2"}"#),
        vector(&bones_messages::effects::Fade { r: 0, g: 0, b: 0, a: 255, duration: 0.25 }, "r=0;g=0;b=0;a=255;duration=0.25"),
        vector(&bones_messages::effects::Particles { x: 1.5, y: 2.0, count: 8, speed: 60.0, life: 0.5, size: 3.0, r: 255, g: 200, b: 0, a: 255 }, "x=1.5;y=2;count=8;speed=60;life=0.5;size=3;r=255;g=200;b=0;a=255"),
        vector(&bones_messages::effects::Play { name: "flash", id: 5, params: "{}" }, "name=flash;id=5;params={}"),
        vector(&bones_messages::effects::Stop { id: 5 }, "id=5"),
        vector(&bones_messages::gameplay::Tween { entity_id: 7, spec: "{}" }, "entity_id=7;spec={}"),
        vector(&bones_messages::gameplay::Timer { entity_id: 7, spec: "{}" }, "entity_id=7;spec={}"),
        vector(&bones_messages::gameplay::Gravity { y: 900.0 }, "y=900"),
        vector(&bones_messages::effects::ScriptEffect { name: "flash" }, "name=flash"),
        vector(&bones_messages::gameplay::ScriptBehaviour { phase: 1, priority: -5, moves: true, name: "circle" }, "phase=1;priority=-5;moves=1;name=circle"),
        vector(&bones_messages::gameplay::Untarget { entity_id: 1 }, "entity_id=1"),
        vector(&bones_messages::gameplay::Obstacles { rects: "[[10,10,4,4]]" }, "rects=[[10,10,4,4]]"),
        vector(&bones_messages::gameplay::Projectile { id: 3, owner: 100001, x: 1.0, y: 2.0, vx: -120.0, vy: 0.0, kind: "spit" }, "id=3;owner=100001;x=1;y=2;vx=-120;vy=0;kind=spit"),
        vector(&bones_messages::gameplay::ProjectileEnd { id: 3, x: 4.0, y: 2.0 }, "id=3;x=4;y=2"),
        vector(&bones_messages::area::Entered { name: "dock" }, "name=dock"),
        vector(&bones_messages::area::Exited { name: "dock" }, "name=dock"),
        vector(&bones_messages::area::Picked { name: "coin-1", prefab: "coin" }, "name=coin-1;prefab=coin"),
        vector(&bones_messages::area::SetFlag { key: "paid", value: "yes" }, "key=paid;value=yes"),
        vector(&bones_messages::area::ClearFlags, ""),
        vector(&bones_messages::area::SaveSlot { slot: 1, data: r#"{"coins":2}"# }, r#"slot=1;data={"coins":2}"#),
        vector(&bones_messages::area::LoadSlot { slot: 1 }, "slot=1"),
        vector(&bones_messages::area::ClearSlot { slot: 2 }, "slot=2"),
        vector(&bones_messages::area::SlotLoaded { slot: 1, x: 4.0, y: -8.0, area: "hills", data: "d" }, "slot=1;x=4;y=-8;area=hills;data=d"),
        vector(&bones_messages::area::Slots { list: "[]" }, "list=[]"),
        vector(&bones_messages::area::Flags { area: "white-harbour", flags: r#"{"paid":"yes"}"# }, r#"area=white-harbour;flags={"paid":"yes"}"#),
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
        // -- persistence ------------------------------------------------
        vector(&Save { bytes: &[1, 2, 3] }, "bytes=010203"),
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
        vector(&WmSnapshot { capabilities: WmCapabilities { list: true, ..Default::default() }, platform: "x11", windows: vec![], monitors: vec![], focused: 0 }, "list=1;move_windows=0;focus=0;minimize=0;hotkeys=0;overlays=0;menus=0;platform=x11;window_count=0;windows=;monitor_count=0;monitors=;focused=0"),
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
            &OsRequest {
                request_id: 4,
                action: OsAction::OpenUrl,
                value: "https://example.com",
            },
            "request_id=4;action=2;value=https://example.com",
        ),
        vector(
            &OsRequest {
                request_id: 5,
                action: OsAction::ReadClipboard,
                value: "",
            },
            "request_id=5;action=0;value=",
        ),
        vector(
            &OsResult {
                request_id: 5,
                accepted: true,
                value: "copied",
                error: "",
            },
            "request_id=5;accepted=1;value=copied;error=",
        ),
        vector(
            &OsReply { requester: "editor", request_id: 5, accepted: true, value: "copied", error: "" },
            "requester=editor;request_id=5;accepted=1;value=copied;error=",
        ),
        vector(
            &OsReply { requester: "viewer", request_id: 5, accepted: false, value: "", error: "busy" },
            "requester=viewer;request_id=5;accepted=0;value=;error=busy",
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
        send_vector("persistence", Vec::new(), "(empty request: load)"),
        send_vector("files", b"config/theme.json".to_vec(), "path=config/theme.json"),
    ]
}

/// The shipped file, rendered.
///
/// Deliberately a flat, line-oriented format rather than JSON: an
/// implementation checking these vectors may be written in a language whose
/// standard library has no JSON parser, and this crate itself has no
/// dependencies to parse one with either.
fn render(vectors: &[Vector]) -> String {
    let mut out = String::new();
    out.push_str("# bones core message wire format -- conformance vectors\n");
    out.push_str(&format!(
        "# ABI line {}, the version of bones-messages that generated this file\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_str("#\n");
    out.push_str("# Generated from bones-messages. Do not edit by hand: crates/bones-messages/\n");
    out.push_str("# tests/conformance.rs fails when this file and the encoder disagree.\n");
    out.push_str("#\n");
    out.push_str("# One vector per line, three fields separated by a single space:\n");
    out.push_str("#   <topic-or-endpoint> <payload-as-lowercase-hex> <field>=<value>;...\n");
    out.push_str("#\n");
    out.push_str("# A payload of `-` is the empty payload, zero bytes. Byte-slice values are\n");
    out.push_str("# themselves written as hex. An implementation is conformant when it encodes\n");
    out.push_str("# each listed value to exactly the listed bytes, and decodes those bytes back\n");
    out.push_str("# to the listed values.\n");
    for vector in vectors {
        out.push('\n');
        let _ = writeln!(out, "{} {} {}", vector.topic, vector.hex, vector.fields);
    }
    out
}

fn vectors_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit/vectors/vectors.txt")
}

#[test]
fn the_shipped_vectors_match_what_this_crate_encodes() {
    let rendered = render(&vectors());
    let path = vectors_path();

    if std::env::var_os("BONES_WRITE_VECTORS").is_some() {
        std::fs::create_dir_all(path.parent().expect("the path has a parent"))
            .expect("creating wit/vectors");
        std::fs::write(&path, &rendered).expect("writing the vectors");
        return;
    }

    let committed = std::fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "cannot read {}: {err}. Generate it with `cargo xtask vectors`",
            path.display()
        )
    });

    // Compared line by line so a failure names the topic that changed, rather
    // than printing two eight-kilobyte strings at each other.
    for (line, (committed, rendered)) in committed.lines().zip(rendered.lines()).enumerate() {
        assert_eq!(
            committed,
            rendered,
            "wit/vectors/vectors.txt line {} disagrees with this crate's encoding. \
             If the encoding changed on purpose, that is an ABI break: regenerate with \
             `cargo xtask vectors` and bump the ABI version.",
            line + 1
        );
    }
    assert_eq!(
        committed.lines().count(),
        rendered.lines().count(),
        "wit/vectors/vectors.txt has a different number of vectors than this crate produces"
    );
}

#[test]
fn every_vector_is_well_formed() {
    for vector in vectors() {
        assert!(
            !vector.topic.contains(' '),
            "a topic with a space would break the file's one-line-per-vector format"
        );
        assert!(
            !vector.fields.contains('\n'),
            "{}: a field list must stay on one line",
            vector.topic
        );
        assert!(
            vector.hex == "-" || vector.hex.len() % 2 == 0,
            "{}: hex must be whole bytes",
            vector.topic
        );
    }
}
