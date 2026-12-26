//! Backend-independent web panel ownership and bus protocol.

mod backend;
mod backend_event;
mod web_module;

pub use backend::Backend;
pub use backend_event::BackendEvent;
pub use web_module::Web;

mod wry_backend;
mod wry_presentation;
pub use wry_backend::WryBackend;
pub use wry_presentation::WryPresentation;
