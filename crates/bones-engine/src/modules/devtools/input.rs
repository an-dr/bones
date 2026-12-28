//! `/input`: keys, text, and the mouse, given to the window as the user would
//! give them, so widgets are offered them before they become `input/*`.

use serde_json::Value;

use crate::modules::devtools::frame_routes::wait_for;
use crate::modules::devtools::response::Response;
use crate::modules::devtools::server::State;

const SHAPES: &str = "the body is {\"key\": name, \"down\": bool}, {\"text\": text}, \
                      or {\"button\": name, \"down\": bool, \"x\": number, \"y\": number}";

/// Gives the input in the JSON `body` and answers once the application has
/// reacted to it.
pub(crate) fn input(body: &str, state: &State) -> Response {
    let Some(window) = &state.window_input else {
        return Response::text(
            "404 Not Found",
            "this application has no window to give input to\n",
        );
    };
    let body: Value = serde_json::from_str(body).unwrap_or_default();
    let down = body["down"].as_bool();
    let number = |key: &str| body[key].as_f64().map(|number| number as f32);
    let ticket = match (body["key"].as_str(), body["text"].as_str(), down) {
        (Some(key), None, Some(down)) => window.key(key, down),
        (None, Some(text), None) => Ok(window.text(text)),
        (None, None, Some(down)) => match (body["button"].as_str(), number("x"), number("y")) {
            (Some(button), Some(x), Some(y)) => window.mouse(button, down, x, y),
            _ => Err(SHAPES.to_string()),
        },
        _ => Err(SHAPES.to_string()),
    };
    match ticket {
        Err(error) => Response::text("400 Bad Request", format!("{error}\n")),
        Ok(ticket) if wait_for(|| window.settled(ticket)) => Response::text("200 OK", "done\n"),
        Ok(_) => Response::text(
            "504 Gateway Timeout",
            "the input is still waiting; the frame loop is not running\n",
        ),
    }
}

#[cfg(test)]
mod tests;
