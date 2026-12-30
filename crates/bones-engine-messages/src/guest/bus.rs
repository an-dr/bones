//! Typed calls over the raw `host-api` imports.
//!
//! - The topic of every call comes from the message type, so a misspelt topic
//!   fails to compile instead of reaching no subscriber.
//! - Each core endpoint gets one call shaped like its contract
//!   (Docs: Wire format, "Direct-send endpoints"), so a caller never builds
//!   an endpoint payload by hand.
//! - The raw imports stay available in [`crate::guest::bindings`] for an
//!   extension's own topics, which bones does not type.

use crate::persistence::{Reply, Request};
use crate::web::Command;
use crate::{private_topic, EncodeMessage, Message};

use crate::guest::bindings::bones::extension::host_api;

pub use crate::guest::bindings::bones::extension::host_api::SendError;
pub use crate::guest::state_error::StateError;

/// Publishes a core message on its own topic.
pub fn publish<M: EncodeMessage>(message: &M) {
    host_api::publish(M::TOPIC, &message.encode());
}

/// Subscribes to message type `M`; deliveries arrive in `on_message` and
/// decode with [`crate::guest::Inbound::decode`].
///
/// A message addressed to one extension, a widget event such as `Clicked` or
/// an [`os::Reply`](crate::os::Reply), arrives on a topic with its name, such
/// as `ui/<name>/clicked`. This subscribes to the topic of the caller.
pub fn subscribe<M: Message>() {
    match private_topic::for_extension(&host_api::name(), M::TOPIC) {
        Some(own) => host_api::subscribe(&own),
        None => host_api::subscribe(M::TOPIC),
    }
}

/// This extension's saved state; empty when nothing was saved.
pub fn load_state() -> Result<Vec<u8>, StateError> {
    ask_state(Request::Load, |reply| reply.into_state())
}

/// Replaces this extension's saved state. When it returns `Ok`, the state is
/// written.
pub fn save_state(bytes: &[u8]) -> Result<(), StateError> {
    ask_state(Request::Save(bytes), |reply| reply.into_saved())
}

fn ask_state<T>(
    request: Request,
    read: impl Fn(Reply) -> Result<T, String>,
) -> Result<T, StateError> {
    let reply = host_api::send(crate::persistence::ENDPOINT, &request.encode())
        .map_err(StateError::Unavailable)?;
    let reply = Reply::decode(&reply).map_err(|error| StateError::Failed(error.to_string()))?;
    read(reply).map_err(StateError::Failed)
}

/// A file's bytes from the directory the application granted, or empty when
/// there is nothing to return. Fails with `UnknownEndpoint` when no
/// directory was granted.
pub fn read_file(path: &str) -> Result<Vec<u8>, SendError> {
    host_api::send(crate::files::ENDPOINT, path.as_bytes())
}

/// Sends a command to the `web` endpoint: open, close, or navigate a panel,
/// or post JSON to its page. Fails with `UnknownEndpoint` when the engine
/// runs without web panels.
pub fn web(command: &Command) -> Result<(), SendError> {
    host_api::send(crate::web::ENDPOINT, &command.encode()).map(|_| ())
}
