//! docs/user-guide/app/composing.md

use bones_kernel::logging::Logger;
use bones_kernel::tray::Tray;
use bones_kernel::Kernel;

fn notes(logger: Logger, icon: Vec<u8>) -> bones_kernel::Result<()> {
    // guide: chain
    Kernel::new()
        .window("Notes", 900, 600) // a window and the renderer that draws into it
        .ui() // desktop widgets
        .module(Tray::new(logger, icon, "Notes")) // any module, built in or yours
        .run()?; // the frame loop, until the window closes

    // guide: end
    Ok(())
}

mod hello {
    // guide: hello
    fn main() -> bones_kernel::Result<()> {
        bones_kernel::Kernel::new()
            .window("Hello", 800, 600)
            .ui()
            .run()
    }
    // guide: end
}

mod module {
    const MENU: &str = r#"{"root": {"type": "button", "text": "Close", "action": "close"}}"#;

    // guide: module
    use bones_kernel::bus::{Bus, Envelope, Handler, Module, ModuleContext};
    use bones_kernel::messages::actions::Pressed;
    use bones_kernel::messages::game_ui::Show;
    use bones_kernel::messages::{DecodeMessage, EncodeMessage, Message};

    const NAME: &str = "menu";

    #[derive(Default)]
    struct Menu {
        bus: Option<Bus>,
    }

    impl Menu {
        fn publish<M: EncodeMessage + Message>(&self, message: &M) {
            if let Some(bus) = &self.bus {
                bus.publish(Envelope {
                    topic: M::TOPIC.into(),
                    sender: NAME.into(),
                    correlation: None,
                    payload: message.encode(),
                });
            }
        }
    }

    impl Module for Menu {
        fn name(&self) -> &str {
            NAME
        }

        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            self.bus = ctx.get_service::<Bus>().cloned(); // to publish later
            ctx.subscribe(Pressed::TOPIC);
            Ok(())
        }
    }

    impl Handler for Menu {
        fn handle(&mut self, envelope: &Envelope) {
            if envelope.topic == Pressed::TOPIC
                && Pressed::decode(&envelope.payload).is_ok_and(|pressed| pressed.action == "menu")
            {
                self.publish(&Show {
                    screen: NAME,
                    document: MENU,
                });
            }
        }
    }
    // guide: end

    fn register() -> bones_kernel::Kernel {
        bones_kernel::Kernel::new().module(Menu::default())
    }
}
