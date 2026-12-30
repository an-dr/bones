use bones_engine_messages::persistence::{Reply, Request, ENDPOINT};

use super::{Registry, StateError};

/// Saved state for native modules (Docs: Persistence design).
impl Registry {
    /// The state the endpoint `name` saved, usually the calling module's own
    /// name; empty when it saved nothing.
    pub fn load_state(&self, name: &str) -> Result<Vec<u8>, StateError> {
        self.ask_state(name, Request::Load, |reply| reply.into_state())
    }

    /// Replaces the saved state of the endpoint `name`. When it returns
    /// `Ok`, the state is written; a failure is in the log as well.
    pub fn save_state(&self, name: &str, bytes: &[u8]) -> Result<(), StateError> {
        self.ask_state(name, Request::Save(bytes), |reply| reply.into_saved())
    }

    fn ask_state<T>(
        &self,
        name: &str,
        request: Request,
        read: impl Fn(Reply) -> Result<T, String>,
    ) -> Result<T, StateError> {
        let reply = self
            .call(name, ENDPOINT, &request.encode())
            .map_err(StateError::Unavailable)?;
        let reply = Reply::decode(&reply).map_err(|error| StateError::Failed(error.to_string()))?;
        read(reply).map_err(StateError::Failed)
    }
}
