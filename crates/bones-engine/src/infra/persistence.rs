//! Keeps the state of every part across runs: a native module, a WASM
//! extension, or a Lua guest saves its own bytes and loads them again. A
//! guest has no file API, so this trusted endpoint writes the file for it.
//!
//! Loading and saving are direct sends (ADR-010) to the `persistence`
//! endpoint, answered with the state or the reason of a failure
//! (`bones_engine_messages::persistence`). The state of `<sender>` is the file
//! `<sender>.bin`.
//!
//! `Kernel::build` always registers it, before every module, so any part can
//! load in `init`. A guest reaches it only when the application grants
//! `Permissions::saved_state`. With `Kernel::read_only_persistence` state is
//! still loaded, and every save fails.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::infra::bus::{Envelope, Handler, Module, ModuleContext};
use crate::infra::guest_name;
use crate::infra::logging::Logger;
use bones_engine_messages::persistence::{Reply, Request, ENDPOINT};

pub struct Persistence {
    dir: PathBuf,
    read_only: bool,
    logger: Option<Logger>,
}

impl Persistence {
    /// `dir` is where the `<sender>.bin` files live, one for each part.
    /// `Kernel::build` resolves a relative one against the folder of the
    /// executable before it gets here.
    pub fn new(dir: impl Into<PathBuf>, read_only: bool) -> Self {
        Self {
            dir: dir.into(),
            read_only,
            logger: None,
        }
    }

    /// `<dir>/<sender>.bin`, or `None` if `sender` isn't a plain name —
    /// `sender` is host-stamped from the caller's own registered endpoint
    /// name, never guest-suppliable (this crate's `host` module's `publish`/`send`
    /// implementations always use their own fixed name), so this isn't a
    /// defense against a malicious extension. It is a defense against a
    /// misconfigured one: a module or extension registered under an
    /// unusual name (a path-like string) must not be able to save outside
    /// its own directory even by accident.
    fn resolve_path(&self, sender: &str) -> Option<PathBuf> {
        let path_like = sender.contains(['/', '\\', ':']) || sender.contains("..");
        if sender.is_empty() || path_like || guest_name::is_device_name(sender) {
            return None;
        }
        Some(self.dir.join(format!("{sender}.bin")))
    }

    /// The saved bytes; empty when nothing was saved, an error when a file
    /// is there but cannot be read.
    fn load(&self, sender: &str) -> Result<Vec<u8>, String> {
        let path = self.path_of(sender)?;
        match std::fs::read(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            read => read.map_err(|error| self.report(sender, "loaded", &path, &error)),
        }
    }

    fn save(&self, sender: &str, bytes: &[u8]) -> Result<(), String> {
        if self.read_only {
            return Err("saved state is read-only in this application".to_string());
        }
        let path = self.path_of(sender)?;
        std::fs::write(&path, bytes).map_err(|error| self.report(sender, "saved", &path, &error))
    }

    fn path_of(&self, sender: &str) -> Result<PathBuf, String> {
        self.resolve_path(sender)
            .ok_or_else(|| format!("'{sender}' is not a name state can be saved under"))
    }

    /// Logs a failure and gives its reason for the caller.
    fn report(&self, sender: &str, done: &str, path: &Path, error: &std::io::Error) -> String {
        if let Some(logger) = &self.logger {
            logger.error(
                ENDPOINT,
                &format!(
                    "the state of '{sender}' is not {done}: {}: {error}",
                    path.display()
                ),
            );
        }
        error.to_string()
    }
}

impl Handler for Persistence {
    fn handle(&mut self, _envelope: &Envelope) {}
}

impl Module for Persistence {
    fn name(&self) -> &str {
        ENDPOINT
    }

    /// Ensures the save directory exists — even in read-only mode, since a
    /// missing directory is itself the kind of environment mistake that
    /// should fail loudly (same stance as renderer's missing
    /// `window-surface` or audio's missing device), not something
    /// read-only mode should paper over.
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.logger = ctx.get_service::<Logger>().cloned();
        std::fs::create_dir_all(&self.dir)
            .map_err(|e| format!("creating save directory {}: {e}", self.dir.display()))?;
        Ok(())
    }

    /// Loads or saves `sender`'s own state file.
    fn respond(&mut self, sender: &str, payload: &[u8]) -> Option<Vec<u8>> {
        let answer = match Request::decode(payload) {
            Ok(Request::Load) => match self.load(sender) {
                Ok(state) => return Some(Reply::State(&state).encode()),
                Err(reason) => Err(reason),
            },
            Ok(Request::Save(bytes)) => self.save(sender, bytes),
            Ok(_) => Err("persistence does not know this request".into()),
            Err(error) => Err(error.to_string()),
        };
        Some(match answer {
            Ok(()) => Reply::Saved.encode(),
            Err(reason) => Reply::Failed(&reason).encode(),
        })
    }
}

#[cfg(test)]
mod tests;
