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
use bones_engine::bus::{Envelope, Handler, Module, ModuleContext, Registry};

const NAME: &str = "score";

#[derive(Default)]
struct Score {
    registry: Option<Registry>,
    best: u32,
}

impl Module for Score {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.subscribe("score/reached");
        let registry = ctx.get_service::<Registry>().ok_or("no registry")?;
        let saved = registry
            .load_state(NAME)
            .map_err(|error| error.to_string())?;
        // Empty when nothing was saved yet.
        self.best = String::from_utf8_lossy(&saved).parse().unwrap_or(0);
        self.registry = Some(registry.clone());
        Ok(())
    }
}

impl Handler for Score {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == "score/reached" {
            let reached = std::str::from_utf8(&envelope.payload).unwrap_or("0");
            self.best = self.best.max(reached.parse().unwrap_or(0));
            if let Some(registry) = &self.registry {
                // A failure is in the log already.
                let _ = registry.save_state(NAME, self.best.to_string().as_bytes());
            }
        }
    }
}
// guide: end
