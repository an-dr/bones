//! Opens a real window and shows one widget window in it, with mouse and
//! keyboard routed through egui, until it is closed.
//! Run with: cargo run -p bones-engine --example ui_smoke

use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::messages::ui::kinds::{Button, Label, TextEdit};
use bones_engine::messages::ui::{Layout, Node, Root, Spec, WidgetProps};
use bones_engine::messages::{EncodeMessage, Message};
use bones_engine::Kernel;

/// Publishes the same `ui/spec` every frame, as the notes example does.
struct Notes {
    bus: Option<Bus>,
}

impl Handler for Notes {
    fn handle(&mut self, _tick: &Envelope) {
        let spec = Spec {
            root: Root::Window {
                title: "notes".into(),
            },
            body: Node::container(
                Layout::Vertical,
                vec![
                    TextEdit::new("buy milk").node(1),
                    Button::new("Add").node(2),
                    Label {
                        text: "existing note".into(),
                    }
                    .node(0),
                ],
            ),
        };
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: Spec::TOPIC.to_string(),
                sender: self.name().to_string(),
                correlation: None,
                payload: spec.encode(),
            });
        }
    }
}

impl Module for Notes {
    fn name(&self) -> &str {
        "notes"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.subscribe("core/tick");
        self.bus = ctx.get_service::<Bus>().cloned();
        Ok(())
    }
}

fn main() -> bones_engine::Result<()> {
    Kernel::new()
        .window("ui smoke test", 480, 320)
        .ui()
        .module(Notes { bus: None })
        .run()
}
