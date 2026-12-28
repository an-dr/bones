//! `bones-develop app screenshot`: saves what a running application shows at this
//! moment as a PNG. It presses nothing and moves no time; `press` and `step`
//! do that.
//!
//! With `--window` the image is the whole visible window, web pages included,
//! where the platform can capture it.

use serde_json::Value;

use crate::devtools_client::DevtoolsClient;
use crate::Result;

pub fn run(client: &DevtoolsClient, arguments: &Value) -> Result {
    let out = arguments["out"].as_str().unwrap_or("screenshot.png");
    let window = arguments["window"].as_bool().unwrap_or(false);
    let (png, shows) = capture(client, if window { "window" } else { "canvas" })?;
    std::fs::write(out, &png).map_err(|error| format!("writing {out}: {error}"))?;
    let (width, height) = png_size(&png).unwrap_or_default();
    println!("wrote {out} ({width}x{height}, {shows})");
    if window && shows != "window" {
        println!("the window could not be captured here, so this is the canvas: no web pages; the application's log says why");
    }
    Ok(())
}

/// The next presented frame as PNG bytes, with what it shows: `canvas` or
/// `window`.
pub fn capture(client: &DevtoolsClient, scope: &str) -> Result<(Vec<u8>, String)> {
    let target = format!("/screenshot?scope={scope}");
    let reply = client.request("GET", &target, b"")?.ok()?;
    let shows = reply.header("x-bones-capture-scope").unwrap_or("canvas");
    match reply.content_type.as_str() {
        "image/png" => Ok((reply.body.clone(), shows.to_string())),
        other => Err(format!(
            "the application answered {other}, not a PNG: {}",
            reply.text()
        )),
    }
}

/// Width and height from a PNG's header chunk.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let width = png.get(16..20)?.try_into().ok()?;
    let height = png.get(20..24)?.try_into().ok()?;
    Some((u32::from_be_bytes(width), u32::from_be_bytes(height)))
}

#[cfg(test)]
mod tests;
