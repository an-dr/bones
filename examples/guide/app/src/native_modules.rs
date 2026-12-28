//! Snippets of Docs: Native modules

mod first {
    // guide: first
    use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};
    use bones_engine::logging::Logger;
    use bones_engine::messages::tick::Tick;
    use bones_engine::messages::{DecodeMessage, Message};
    use bones_engine::Kernel;

    /// Logs how long the application has been running.
    #[derive(Default)]
    struct Uptime {
        logger: Logger,
        seconds: f32,
    }

    impl Module for Uptime {
        fn name(&self) -> &str {
            "uptime"
        }

        // Once, while the kernel is built: subscribe, and get what you need.
        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            self.logger = ctx.get_service::<Logger>().cloned().unwrap_or_default();
            ctx.subscribe(Tick::TOPIC);
            Ok(())
        }
    }

    impl Handler for Uptime {
        // For every message you subscribed to.
        fn handle(&mut self, envelope: &Envelope) {
            let Ok(tick) = Tick::decode(&envelope.payload) else {
                return;
            };
            let before = self.seconds;
            self.seconds += tick.dt;
            if self.seconds.floor() > before.floor() {
                self.logger
                    .info("uptime", &format!("{} s", self.seconds.floor()));
            }
        }
    }

    fn main() -> bones_engine::Result<()> {
        Kernel::new().module(Uptime::default()).run()
    }
    // guide: end
}

mod react {
    const MENU: &str = r#"{"root": {"type": "button", "text": "Close", "action": "close"}}"#;

    // guide: react
    use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
    use bones_engine::messages::game_input::Pressed;
    use bones_engine::messages::game_ui::Show;
    use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};

    const NAME: &str = "menu";

    #[derive(Default)]
    struct Menu {
        bus: Option<Bus>,
    }

    impl Menu {
        fn publish<M: EncodeMessage + Message>(&self, message: &M) {
            if let Some(bus) = &self.bus {
                bus.publish_message(NAME, message);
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

    fn register() -> bones_engine::Kernel {
        bones_engine::Kernel::new().module(Menu::default())
    }
}

pub mod dice {
    // guide: message
    use bones_engine::messages::{
        DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer,
    };

    /// Asks for a roll of `count` dice, on behalf of `player`.
    pub struct Roll<'a> {
        pub count: u32,
        pub player: &'a str,
    }

    impl Message for Roll<'_> {
        const TOPIC: &'static str = "dice/roll"; // start it with the module's name
    }

    impl EncodeMessage for Roll<'_> {
        fn encode(&self) -> Vec<u8> {
            Writer::new()
                .u32(self.count)
                .bytes(self.player.as_bytes()) // text that ends the message needs no length
                .finish()
        }
    }

    impl<'a> DecodeMessage<'a> for Roll<'a> {
        fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
            let mut reader = Reader::new(payload);
            Ok(Self {
                count: reader.read_u32()?,
                player: reader.read_str_rest()?,
            })
        }
    }
    // guide: end

    // guide: service
    use std::sync::{Arc, Mutex};

    use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};

    /// The service: a cheap handle that others clone and keep.
    #[derive(Clone, Default)]
    pub struct Rolls(Arc<Mutex<Vec<String>>>);

    impl Rolls {
        pub fn last(&self) -> Option<String> {
            self.0.lock().unwrap().last().cloned()
        }
    }

    #[derive(Default)]
    pub struct Dice {
        rolls: Rolls,
    }

    impl Module for Dice {
        fn name(&self) -> &str {
            "dice"
        }

        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            ctx.provide_service(self.rolls.clone())?; // for modules after this one
            ctx.subscribe(Roll::TOPIC);
            Ok(())
        }

        // Answers a direct send, here with the number of rolls so far.
        fn respond(&mut self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
            let count = self.rolls.0.lock().unwrap().len();
            Some(count.to_string().into_bytes())
        }
    }

    impl Handler for Dice {
        fn handle(&mut self, envelope: &Envelope) {
            if let Ok(roll) = Roll::decode(&envelope.payload) {
                let line = format!("{} rolled {} dice", roll.player, roll.count);
                self.rolls.0.lock().unwrap().push(line);
            }
        }
    }
    // guide: end
}

mod use_services {
    // guide: use-services
    use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};
    use bones_engine::exit::ExitRequest;
    use bones_engine::messages::tray::Selected;
    use bones_engine::messages::{DecodeMessage, Message};
    use bones_engine::window_control::WindowControl;

    #[derive(Default)]
    struct TrayMenu {
        window: Option<WindowControl>,
        exit: Option<ExitRequest>,
    }

    impl Module for TrayMenu {
        fn name(&self) -> &str {
            "tray-menu"
        }

        fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
            self.window = ctx.get_service::<WindowControl>().cloned();
            self.exit = ctx.get_service::<ExitRequest>().cloned();
            ctx.subscribe(Selected::TOPIC);
            Ok(())
        }
    }

    impl Handler for TrayMenu {
        fn handle(&mut self, envelope: &Envelope) {
            let Ok(selected) = Selected::decode(&envelope.payload) else {
                return;
            };
            match (selected.id, &self.window, &self.exit) {
                ("show", Some(window), _) => drop(window.raise()),
                ("quit", _, Some(exit)) => exit.request(),
                _ => {}
            }
        }
    }
    // guide: end
}

mod slow {
    // guide: slow
    use bones_engine::bus::Bus;
    use bones_engine::messages::game::Event;

    fn count_files(bus: Bus, folder: std::path::PathBuf) {
        std::thread::spawn(move || {
            let count = std::fs::read_dir(folder).map_or(0, |entries| entries.count());
            let data = format!(r#"{{"count": {count}}}"#);
            bus.publish_message(
                "files-counter",
                &Event {
                    name: "files.counted",
                    entity: 0,
                    data: &data,
                },
            );
        });
    }
    // guide: end
}

#[cfg(test)]
mod tests {
    use super::dice;

    // guide: test
    use bones_engine::Kernel;
    use dice::{Dice, Roll, Rolls};

    #[test]
    fn a_roll_is_counted() {
        let dice = Dice::default();
        let saves = std::env::temp_dir().join("dice-test");
        let mut kernel = Kernel::new().saves_dir(saves).module(dice).build().unwrap();

        kernel.runner.bus().publish_message(
            "test",
            &Roll {
                count: 2,
                player: "Ann",
            },
        );
        kernel.step(1.0 / 60.0); // one frame delivers it

        let answer = kernel.registry.call("test", "dice", b"").unwrap();
        assert_eq!(answer, b"1");
    }
    // guide: end

    #[test]
    fn the_service_reports_the_last_roll() {
        assert_eq!(Rolls::default().last(), None);
    }
}
