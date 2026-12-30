//! Snippets of Docs: Saved state and files

use bones_engine_messages::guest::bindings::bones::extension::host_api::{log, Level};
use bones_engine_messages::guest::bus;

fn state(notes: &mut Vec<String>) {
    // guide: state
    // in init
    if let Ok(bytes) = bus::load_state() {
        // Empty when nothing was saved yet.
        *notes = String::from_utf8_lossy(&bytes)
            .lines()
            .map(String::from)
            .collect();
    }

    // after every change worth keeping
    if let Err(err) = bus::save_state(notes.join("\n").as_bytes()) {
        log(Level::Warn, &format!("the notes are not saved: {err}"));
    }
    // guide: end
}

fn file() {
    // guide: file
    match bus::read_file("first/area.json") {
        Ok(bytes) if bytes.is_empty() => { /* missing, too large, or outside the folder */ }
        Ok(bytes) => { /* the file's content */ }
        Err(_) => { /* the application granted no folder */ }
    }
    // guide: end
}
