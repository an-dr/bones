use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext, ServiceRegistry};
use crate::infra::draw_target::{DrawTarget, DrawTargetService, UiMesh};
use crate::infra::logging::{Level, Logger, RecordingSink};
use crate::infra::ui_port::{Theme, UiService};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::ui::kinds::{Button, Label};
use bones_engine_messages::ui::{Layout, Node, Root, Spec, WidgetProps};
use bones_engine_messages::{EncodeMessage, Message};

use super::Ui;
use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;
use bones_engine_messages::ui::kinds::{Fit, Image, Select, TextEdit};
use bones_engine_messages::ui::{Event, Modifiers, SetImage};

/// Everything the ui module asks of a surface, recorded instead of drawn.
///
/// The point of the `draw-target` service is that this is a complete
/// substitute for the renderer as far as ui is concerned — no window, no
/// SDL, and no `renderer` module.
#[derive(Default)]
struct RecordingTarget {
    textures_set: Vec<u64>,
    texture_regions: Vec<u64>,
    textures_freed: Vec<u64>,
    meshes: Vec<UiMesh>,
}

#[derive(Clone, Default)]
struct SharedTarget(Arc<Mutex<RecordingTarget>>);

impl DrawTarget for SharedTarget {
    fn size(&self) -> (u32, u32) {
        (480, 320)
    }

    fn share(&self) -> DrawTargetService {
        Box::new(self.clone())
    }

    fn set_ui_texture(
        &mut self,
        id: u64,
        _width: u32,
        _height: u32,
        _rgba: &[u8],
    ) -> Result<(), String> {
        self.0.lock().unwrap().textures_set.push(id);
        Ok(())
    }

    fn update_ui_texture_region(
        &mut self,
        id: u64,
        _x: u32,
        _y: u32,
        _width: u32,
        _height: u32,
        _rgba: &[u8],
    ) -> Result<(), String> {
        self.0.lock().unwrap().texture_regions.push(id);
        Ok(())
    }

    fn free_ui_texture(&mut self, id: u64) {
        self.0.lock().unwrap().textures_freed.push(id);
    }

    fn draw_ui_mesh(&mut self, mesh: &UiMesh) -> Result<(), String> {
        self.0.lock().unwrap().meshes.push(mesh.clone());
        Ok(())
    }
}

fn ui_with_target(target: SharedTarget) -> Ui {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target))
        .unwrap();
    let mut ctx = ModuleContext::new(&mut services);
    ui.init(&mut ctx).unwrap();
    ui
}

fn spec_envelope() -> Envelope {
    let spec = Spec {
        root: Root::Window {
            title: "notes".into(),
        },
        body: Node::container(
            Layout::Vertical,
            vec![
                Label {
                    text: "existing note".into(),
                }
                .node(0),
                Button::new("Add").node(2),
            ],
        ),
    };
    Envelope {
        topic: Spec::TOPIC.to_string(),
        sender: "notes".to_string(),
        payload: spec.encode(),
    }
}

#[test]
fn a_spec_is_drawn_through_whatever_surface_provides_draw_target() {
    let target = SharedTarget::default();
    let mut ui = ui_with_target(target.clone());

    // Two frames, and the spec is republished for each: ADR-005 is
    // immediate-mode, so `update` drains what it drew. egui's first frame
    // over a fresh context lays an auto-sized window out without painting
    // it, which is a property of egui rather than of this wiring — the
    // real loop republishes every tick, so steady state is what matters.
    for _ in 0..2 {
        ui.handle(&spec_envelope());
        ui.update();
    }

    let recorded = target.0.lock().unwrap();
    assert!(
        !recorded.meshes.is_empty(),
        "a window with a label and a button should tessellate to at least one mesh"
    );
    assert!(
        !recorded.textures_set.is_empty(),
        "egui's font atlas should upload through set_ui_texture"
    );
    assert!(
        recorded
            .meshes
            .iter()
            .all(|mesh| !mesh.vertices.is_empty() && !mesh.indices.is_empty()),
        "no empty mesh should be submitted"
    );
}

#[test]
fn init_without_a_draw_target_is_an_error_not_a_silently_blind_module() {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    let mut ctx = ModuleContext::new(&mut services);

    let result = ui.init(&mut ctx);

    assert!(result.is_err(), "ui has nothing to draw on without one");
}

#[test]
fn update_before_init_draws_nothing_instead_of_panicking() {
    let mut ui = Ui::new(Bus::new(), Logger::default());

    ui.handle(&spec_envelope());
    ui.update();
}

fn tick_envelope() -> Envelope {
    let tick = Tick { dt: 0.016 };
    Envelope {
        topic: Tick::TOPIC.to_string(),
        sender: "runner".to_string(),
        payload: tick.encode(),
    }
}

/// How many meshes one more frame draws.
fn meshes_of_a_frame(ui: &mut Ui, target: &SharedTarget) -> usize {
    target.0.lock().unwrap().meshes.clear();
    ui.update();
    target.0.lock().unwrap().meshes.len()
}

#[test]
fn a_tree_stays_until_the_next_tick_and_no_longer() {
    let target = SharedTarget::default();
    let mut ui = ui_with_target(target.clone());
    ui.handle(&spec_envelope());
    ui.update(); // egui measures a new window before it paints it
    assert!(meshes_of_a_frame(&mut ui, &target) > 0);
    assert!(
        meshes_of_a_frame(&mut ui, &target) > 0,
        "paused: drawn again without a new tree"
    );

    ui.handle(&tick_envelope());
    assert_eq!(meshes_of_a_frame(&mut ui, &target), 0);
}

/// A native owner's widgets are there while paused too, so a click on one
/// waits for the owner instead of hitting nothing.
#[test]
fn a_native_tree_stays_until_the_next_tick_and_no_longer() {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    ui.register(AlwaysClicked);
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let clicks = |ui: &mut Ui| {
        ui.update();
        port.lock().unwrap().take_events("app").len()
    };
    port.lock().unwrap().show("app", screen_of("go", 7));

    assert_eq!(clicks(&mut ui), 1);
    assert_eq!(clicks(&mut ui), 1, "paused: still there without a new tree");

    ui.handle(&tick_envelope());
    assert_eq!(clicks(&mut ui), 0);
}

#[test]
fn a_tree_published_before_the_tick_of_its_frame_is_drawn() {
    let target = SharedTarget::default();
    let mut ui = ui_with_target(target.clone());
    ui.handle(&spec_envelope());
    ui.update();
    ui.handle(&spec_envelope());
    ui.handle(&tick_envelope());
    assert!(meshes_of_a_frame(&mut ui, &target) > 0);
}

#[test]
fn the_module_name_is_the_bus_endpoint_ui_specs_are_addressed_to() {
    let ui = ui_with_target(SharedTarget::default());

    assert_eq!(ui.name(), "ui");
}

#[test]
fn a_broken_widget_republished_every_frame_is_reported_once() {
    let sink = RecordingSink::new();
    let mut ui = Ui::new(Bus::new(), Logger::new(Arc::new(sink.clone())));
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let spec = Spec {
        root: Root::Screen,
        body: Node::Widget {
            kind: "nobody/registered-this".into(),
            id: 1,
            props: vec![],
        },
    };

    for _ in 0..3 {
        ui.handle(&Envelope {
            topic: Spec::TOPIC.to_string(),
            sender: "game".to_string(),
            payload: spec.encode(),
        });
        ui.update();
    }

    let warnings: Vec<String> = sink
        .records()
        .into_iter()
        .filter(|(level, _, _)| *level == Level::Warn)
        .map(|(_, _, message)| message)
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("'game'") && warnings[0].contains("nobody/registered-this"));
}

/// Reports a click every frame it is drawn, so a test needs no pointer.
struct AlwaysClicked;

impl Kind for AlwaysClicked {
    type Props = Label;

    fn draw(&self, ui: &mut egui::Ui, id: u32, props: Label, cx: &mut DrawContext<'_>) {
        ui.label(props.text);
        cx.emit(Event::Clicked { id });
    }
}

#[test]
fn a_native_tree_draws_through_the_ui_service_and_gets_its_events_back() {
    let target = SharedTarget::default();
    let mut ui = Ui::new(Bus::new(), Logger::default());
    ui.register(AlwaysClicked);
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target.clone()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let spec = Spec {
        root: Root::Screen,
        body: Label { text: "go".into() }.node(7),
    };

    for _ in 0..2 {
        port.lock().unwrap().show("app", spec.clone());
        ui.update();
    }

    let events = port.lock().unwrap().take_events("app");
    assert_eq!(events, [Event::Clicked { id: 7 }, Event::Clicked { id: 7 }]);
    assert!(port.lock().unwrap().take_events("app").is_empty());
    assert!(!target.0.lock().unwrap().meshes.is_empty());
}

fn screen_of(text: &str, id: u32) -> Spec {
    Spec {
        root: Root::Screen,
        body: Label { text: text.into() }.node(id),
    }
}

#[test]
fn one_owner_holds_the_screen_and_a_second_claim_is_refused_once() {
    let sink = RecordingSink::new();
    let mut ui = Ui::new(Bus::new(), Logger::new(Arc::new(sink.clone())));
    ui.register(AlwaysClicked);
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    for _ in 0..3 {
        port.lock().unwrap().show("first", screen_of("a", 1));
        port.lock().unwrap().show("second", screen_of("b", 2));
        ui.update();
    }

    let mut port = port.lock().unwrap();
    assert_eq!(port.take_events("first").len(), 3);
    assert!(port.take_events("second").is_empty());
    let warnings: Vec<String> = sink
        .records()
        .into_iter()
        .filter(|(level, _, _)| *level == Level::Warn)
        .map(|(_, _, message)| message)
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("'second'") && warnings[0].contains("'first'"));
}

#[test]
fn zoom_scales_what_is_drawn() {
    let tallest = |zoom: f32| {
        let target = SharedTarget::default();
        let mut ui = Ui::new(Bus::new(), Logger::default());
        let mut services = ServiceRegistry::new();
        services
            .provide::<DrawTargetService>(Box::new(target.clone()))
            .unwrap();
        ui.init(&mut ModuleContext::new(&mut services)).unwrap();
        let port: UiService = services.get::<UiService>().unwrap().clone();
        port.lock().unwrap().set_zoom(zoom);
        // A floating window sizes itself to its content, unlike a Screen,
        // whose central panel always fills the surface.
        let window = Spec {
            root: Root::Window { title: "w".into() },
            body: Label {
                text: "Hello".into(),
            }
            .node(0),
        };
        for _ in 0..2 {
            port.lock().unwrap().show("app", window.clone());
            ui.update();
        }
        let recorded = target.0.lock().unwrap();
        let tallest = recorded
            .meshes
            .iter()
            .flat_map(|mesh| mesh.vertices.iter())
            .map(|vertex| vertex.y)
            .fold(0.0_f32, f32::max);
        // The scale the desktop reports can change while other tests of this
        // process run, so it is taken out of the comparison.
        tallest / ui.display
    };

    let (normal, doubled) = (tallest(1.0), tallest(2.0));

    assert!(
        doubled > normal * 1.5,
        "zoom 2 should draw about twice as large: {normal} vs {doubled}"
    );
}

fn image_screen(handle: u32) -> Spec {
    Spec {
        root: Root::Screen,
        body: Image {
            handle,
            width: 32.0,
            height: 32.0,
            fit: Fit::Cover,
            corner: 0.0,
        }
        .node(0),
    }
}

fn warnings(sink: &RecordingSink) -> Vec<String> {
    sink.records()
        .into_iter()
        .filter(|(level, _, _)| *level == Level::Warn)
        .map(|(_, _, message)| message)
        .collect()
}

#[test]
fn images_upload_once_through_either_door_and_draw_by_handle() {
    let sink = RecordingSink::new();
    let target = SharedTarget::default();
    let mut ui = Ui::new(Bus::new(), Logger::new(Arc::new(sink.clone())));
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target.clone()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    port.lock().unwrap().set_image("app", 1, 2, 1, vec![255; 8]);
    ui.handle(&Envelope {
        topic: SetImage::TOPIC.to_string(),
        sender: "ext".to_string(),
        payload: SetImage {
            handle: 1,
            width: 1,
            height: 1,
            rgba: &[0, 0, 255, 255],
        }
        .encode(),
    });
    for _ in 0..2 {
        port.lock().unwrap().show("app", image_screen(1));
        ui.update();
    }

    // The font atlas plus one texture per owner's image, each uploaded once.
    assert_eq!(target.0.lock().unwrap().textures_set.len(), 3);
    assert!(warnings(&sink).is_empty(), "{:?}", warnings(&sink));
}

#[test]
fn an_image_whose_size_and_pixels_disagree_is_refused_with_a_warning() {
    let sink = RecordingSink::new();
    let mut ui = Ui::new(Bus::new(), Logger::new(Arc::new(sink.clone())));
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    port.lock().unwrap().set_image("app", 4, 10, 10, vec![0; 3]);
    ui.update();

    let warnings = warnings(&sink);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("image 4"));
}

#[test]
fn the_owners_theme_choice_overrides_the_desktop_mode() {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    ui.use_native_look();
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    for (theme, dark) in [
        (Theme::Dark, true),
        (Theme::Light, false),
        (Theme::Dark, true),
    ] {
        port.lock().unwrap().set_theme(theme);
        ui.update();
        assert_eq!(ui.ctx.style().visuals.dark_mode, dark, "{theme:?}");
    }
}

#[test]
fn a_key_no_widget_takes_goes_to_the_screen_owner_only() {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let window = Spec {
        root: Root::Window { title: "w".into() },
        body: Label { text: "w".into() }.node(0),
    };

    port.lock().unwrap().show("app", screen_of("s", 0));
    port.lock().unwrap().show("panel", window);
    ui.events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    ui.update();

    let mut port = port.lock().unwrap();
    assert_eq!(
        port.take_events("app"),
        [Event::KeyPressed {
            modifiers: Modifiers::default(),
            key: "Escape".into()
        }]
    );
    assert!(port.take_events("panel").is_empty());
}

/// Presses and lets go of `key`, as the window reports it.
fn press(ui: &mut Ui, key: sdl3::keyboard::Keycode, keymod: sdl3::keyboard::Mod) {
    use sdl3::event::Event as E;
    ui.feed_event(&E::KeyDown {
        timestamp: 0,
        window_id: 0,
        keycode: Some(key),
        scancode: None,
        keymod,
        repeat: false,
        which: 0,
        raw: 0,
    });
    ui.update();
    ui.feed_event(&E::KeyUp {
        timestamp: 0,
        window_id: 0,
        keycode: Some(key),
        scancode: None,
        keymod: sdl3::keyboard::Mod::NOMOD,
        repeat: false,
        which: 0,
        raw: 0,
    });
}

#[test]
#[cfg(not(target_os = "macos"))]
fn a_shortcut_arrives_while_a_text_field_has_the_focus() {
    use sdl3::keyboard::{Keycode, Mod};
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let field = Spec {
        root: Root::Screen,
        body: TextEdit::new("").node(7),
    };
    port.lock().unwrap().show("app", field);
    ui.update();
    press(&mut ui, Keycode::Tab, Mod::NOMOD);
    ui.update();
    assert!(ui.wants_keyboard_input(), "Tab did not reach the field");
    port.lock().unwrap().take_events("app");

    press(&mut ui, Keycode::S, Mod::LCTRLMOD);
    press(&mut ui, Keycode::W, Mod::LCTRLMOD);
    press(&mut ui, Keycode::F5, Mod::NOMOD);
    // The field's own, an AltGr character, and what leaves the field.
    press(&mut ui, Keycode::C, Mod::LCTRLMOD);
    press(&mut ui, Keycode::Q, Mod::LCTRLMOD | Mod::RALTMOD);
    press(&mut ui, Keycode::Escape, Mod::NOMOD);

    let keys: Vec<(bool, String)> = port
        .lock()
        .unwrap()
        .take_events("app")
        .into_iter()
        .filter_map(|event| match event {
            Event::KeyPressed { modifiers, key } => Some((modifiers.primary(), key)),
            _ => None,
        })
        .collect();
    assert_eq!(
        keys,
        [
            (true, "S".to_string()),
            (true, "W".to_string()),
            (false, "F5".to_string())
        ]
    );
}

fn widest_drawn(body: Node) -> f32 {
    let target = SharedTarget::default();
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target.clone()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    for _ in 0..3 {
        port.lock().unwrap().show(
            "app",
            Spec {
                root: Root::Screen,
                body: body.clone(),
            },
        );
        ui.update();
    }
    let recorded = target.0.lock().unwrap();
    recorded
        .meshes
        .iter()
        .flat_map(|mesh| mesh.vertices.iter())
        .map(|vertex| vertex.x)
        .fold(0.0_f32, f32::max)
}

#[test]
fn a_wrapping_toolbar_and_a_gallery_stay_inside_the_window() {
    let select = |text: &str| Select {
        selected: Some(0),
        placeholder: String::new(),
        options: vec![text.into()],
    };
    let toolbar = Node::container(
        Layout::Wrap,
        vec![
            TextEdit::new("").hint("Search wallpapers").node(1),
            select("Wallhaven").node(2),
            select("Any shape").node(3),
            select("Main display (2560 x 1440)").node(4),
        ],
    );
    let tiles = (1..=6)
        .map(|id| Node::Container {
            id,
            layout: Layout::Tile {
                image: 0,
                width: 300,
                height: 200,
                badge: 0,
            },
            children: vec![],
        })
        .collect();
    let gallery = Node::Container {
        id: 9,
        layout: Layout::Scroll,
        children: vec![Node::container(
            Layout::Gallery {
                row_height: 120,
                gap: 8,
            },
            tiles,
        )],
    };

    let widest = widest_drawn(Node::container(Layout::Vertical, vec![toolbar, gallery]));

    // The test surface is 480 wide.
    assert!(widest <= 480.5, "drawn out to {widest}");
}

/// Input a tool gives to the window works a text field as the user does.
#[test]
fn a_click_and_typed_text_fill_a_text_field() {
    use crate::infra::window_input::WindowInput;

    let target = SharedTarget::default();
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target.clone()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let form = Spec {
        root: Root::Screen,
        body: TextEdit::new("").node(1),
    };
    let window = WindowInput::default();
    let frame = |ui: &mut Ui| {
        for event in window.take() {
            ui.filter_event(&event);
        }
        port.lock().unwrap().show("app", form.clone());
        ui.update();
        port.lock().unwrap().take_events("app")
    };
    frame(&mut ui);

    for down in [true, false] {
        window.mouse("left", down, 30.0, 20.0).unwrap();
        frame(&mut ui);
    }
    window.text("Hello");

    let changed = Event::Changed {
        id: 1,
        text: "Hello".into(),
    };
    assert!(frame(&mut ui).contains(&changed));
}

#[test]
fn enter_adds_a_line_to_a_multiline_field() {
    use crate::infra::window_input::WindowInput;
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();
    let window = WindowInput::default();
    let mut text = String::new();
    let mut frame = |ui: &mut Ui| {
        for event in window.take() {
            ui.filter_event(&event);
        }
        let form = Spec {
            root: Root::Screen,
            body: TextEdit::multiline(text.clone()).focused(true).node(1),
        };
        port.lock().unwrap().show("app", form);
        ui.update();
        let events = port.lock().unwrap().take_events("app");
        for event in &events {
            if let Event::Changed { text: new, .. } = event {
                text = new.clone();
            }
        }
        (text.clone(), events)
    };
    frame(&mut ui);
    frame(&mut ui);

    window.text("one");
    frame(&mut ui);
    window.key("Return", true).unwrap();
    window.key("Return", false).unwrap();
    let (_, events) = frame(&mut ui);
    window.text("two");
    let (text, _) = frame(&mut ui);

    assert!(!events.contains(&Event::Submitted { id: 1 }));
    assert_eq!(text, "one\ntwo");
}

#[test]
fn letting_go_of_ctrl_ends_it() {
    let mut ui = Ui::new(Bus::new(), Logger::default());
    let window = crate::infra::window_input::WindowInput::default();
    window.key("Ctrl+A", true).unwrap();
    window.key("Ctrl+A", false).unwrap();
    for event in window.take() {
        ui.feed_event(&event);
    }
    assert!(!ui.modifiers.ctrl);
}

#[test]
fn extension_widget_events_publish_on_per_owner_topics() {
    let bus = Bus::new();
    let seen = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    struct Spy(Arc<std::sync::Mutex<Vec<String>>>);
    impl Handler for Spy {
        fn handle(&mut self, envelope: &Envelope) {
            self.0.lock().unwrap().push(envelope.topic.clone());
        }
    }
    let alpha = bus.register("alpha", Spy(seen.clone()));
    alpha.subscribe("ui/alpha/*");

    let mut ui = Ui::new(bus.clone(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();

    ui.report(
        "alpha",
        false,
        super::Outcome {
            events: vec![Event::Clicked { id: 7 }],
            problems: Vec::new(),
        },
    );
    ui.report(
        "beta",
        false,
        super::Outcome {
            events: vec![Event::Clicked { id: 7 }],
            problems: Vec::new(),
        },
    );
    bus.dispatch();

    assert_eq!(*seen.lock().unwrap(), vec!["ui/alpha/clicked".to_string()]);
}

#[test]
fn paint_callback_is_skipped_and_warned_once() {
    struct GpuKind;
    impl crate::modules::ui::Kind for GpuKind {
        type Props = Label;
        fn draw(
            &self,
            ui: &mut egui::Ui,
            _id: u32,
            _props: Self::Props,
            _cx: &mut crate::modules::ui::DrawContext<'_>,
        ) {
            let rect = ui.allocate_space(egui::vec2(20.0, 20.0)).1;
            ui.painter().add(egui::Shape::Callback(egui::PaintCallback {
                rect,
                callback: Arc::new(()),
            }));
        }
    }

    let sink = RecordingSink::new();
    let mut ui = Ui::new(Bus::new(), Logger::new(Arc::new(sink.clone())));
    ui.register(GpuKind);
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    let spec = Spec {
        root: Root::Screen,
        body: Label { text: "gpu".into() }.node(1),
    };
    for _ in 0..2 {
        port.lock().unwrap().show("app", spec.clone());
        ui.update();
    }

    let warns = warnings(&sink);
    assert_eq!(warns.len(), 1, "{warns:?}");
    assert!(warns[0].contains("PaintCallback"), "{warns:?}");
}

#[test]
fn wants_text_input_tracks_focused_text_field() {
    use crate::infra::window_input::WindowInput;

    let mut ui = Ui::new(Bus::new(), Logger::default());
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(SharedTarget::default()))
        .unwrap();
    ui.init(&mut ModuleContext::new(&mut services)).unwrap();
    let port: UiService = services.get::<UiService>().unwrap().clone();

    // Without a focused text field, text input stays off.
    port.lock().unwrap().show("app", screen_of("hello", 0));
    ui.update();
    assert_eq!(ui.wants_text_input(), Some(false));
    let typed = sdl3::event::Event::TextInput {
        timestamp: 0,
        window_id: 0,
        text: "a".into(),
    };
    assert!(!ui.filter_event(&typed), "text belongs to the parts below");

    // Clicking a text-edit focuses it and turns text input on.
    let form = Spec {
        root: Root::Screen,
        body: TextEdit::new("").node(1),
    };
    let window = WindowInput::default();
    let frame = |ui: &mut Ui| {
        for event in window.take() {
            ui.filter_event(&event);
        }
        port.lock().unwrap().show("app", form.clone());
        ui.update();
    };
    frame(&mut ui);
    for down in [true, false] {
        window.mouse("left", down, 30.0, 20.0).unwrap();
        frame(&mut ui);
    }
    assert_eq!(ui.wants_text_input(), Some(true));
    assert!(ui.filter_event(&typed));
}

#[test]
#[cfg(not(target_os = "macos"))]
fn copy_and_cut_need_ctrl_without_alt() {
    use sdl3::keyboard::{Keycode, Mod};
    let copies = |keymod| {
        let mut ui = Ui::new(Bus::new(), Logger::default());
        for key in [Keycode::C, Keycode::X] {
            press(&mut ui, key, keymod);
        }
        ui.events
            .iter()
            .filter(|event| matches!(event, egui::Event::Copy | egui::Event::Cut))
            .count()
    };
    assert_eq!(copies(Mod::LCTRLMOD), 2);
    assert_eq!(copies(Mod::LCTRLMOD | Mod::LALTMOD), 0);
}
