//! Snippets of Docs: Saved state and files

use bones_engine::deployment::{InstallConfig, Installation};
use bones_engine::Kernel;

fn folders(config: InstallConfig) -> Result<Kernel, String> {
    // guide: folders
    // Beside the version folders, so an update keeps it.
    let states = Installation::new(config)
        .shared_path("states")
        .ok_or("no home folder")?;
    let kernel = Kernel::new().saves_dir(states).files_root("levels");
    // guide: end
    Ok(kernel)
}

// guide: native
use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine::messages::persistence::Save;

const NAME: &str = "score";

#[derive(Default)]
struct Score {
    bus: Option<Bus>,
    best: u32,
}

impl Module for Score {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned(); // to publish
        ctx.subscribe("score/reached");
        let saved = ctx
            .get_service::<Registry>() // for direct sends
            .and_then(|registry| registry.call(NAME, "persistence", &[]).ok());
        self.best = saved
            .and_then(|bytes| String::from_utf8(bytes).ok()?.parse().ok())
            .unwrap_or(0); // nothing was saved yet
        Ok(())
    }
}

impl Handler for Score {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == "score/reached" {
            let reached = std::str::from_utf8(&envelope.payload).unwrap_or("0");
            self.best = self.best.max(reached.parse().unwrap_or(0));
            if let Some(bus) = &self.bus {
                let bytes = self.best.to_string();
                bus.publish_message(
                    NAME, // whose state it is
                    &Save {
                        bytes: bytes.as_bytes(),
                    },
                );
            }
        }
    }
}
// guide: end
