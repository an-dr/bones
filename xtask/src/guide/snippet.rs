//! `snippet <path>#<region>`: lines of a source file that compiles, shown
//! as a fenced code block.
//!
//! - The region sits between `// guide: <region>` and `// guide: end`
//!   (`-- guide:` in Lua, `# guide:` in TOML), so the file around it can
//!   hold whatever makes it compile.
//! - Regions nest: a region ends at its own `guide: end`, so one page can
//!   show a whole type and another a method of it. Marker lines inside are
//!   dropped, and so are blank lines at its edges and the common
//!   indentation.

use std::path::Path;

use crate::Result;

pub fn render(root: &Path, arguments: &[&str]) -> Result<String> {
    let [target] = arguments else {
        return Err("`snippet` takes one argument, `<path>#<region>`".to_string());
    };
    let (path, region) = target
        .split_once('#')
        .ok_or_else(|| format!("`{target}` names no region; write `<path>#<region>`"))?;
    let text = std::fs::read_to_string(root.join(path))
        .map_err(|error| format!("reading {path}: {error}"))?;
    let lines = extract(&text, region).ok_or_else(|| format!("{path} has no region `{region}`"))?;
    Ok(format!("```{}\n{}\n```", language(path), lines.join("\n")))
}

/// The region's lines, without markers and common indentation.
pub fn extract<'a>(text: &'a str, region: &str) -> Option<Vec<&'a str>> {
    let mut lines = text.lines();
    lines.by_ref().find(|line| marker(line) == Some(region))?;
    let mut depth = 0;
    let mut body = Vec::new();
    for line in lines {
        match marker(line) {
            Some("end") if depth == 0 => break,
            Some("end") => depth -= 1,
            Some(_) => depth += 1,
            None => body.push(line),
        }
    }
    while body.last().is_some_and(|line| line.trim().is_empty()) {
        body.pop();
    }
    let start = body
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or(body.len());
    let body = &body[start..];
    let indent = body
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    Some(
        body.iter()
            .map(|line| line.get(indent..).unwrap_or("").trim_end())
            .collect(),
    )
}

/// The region a marker line opens or closes, if it is one.
fn marker(line: &str) -> Option<&str> {
    let line = line.trim();
    ["// guide: ", "-- guide: ", "# guide: "]
        .iter()
        .find_map(|prefix| line.strip_prefix(prefix))
        .map(str::trim)
}

fn language(path: &str) -> &str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("rs") => "rust",
        Some("ts") => "ts",
        Some("lua") => "lua",
        Some("toml") => "toml",
        Some("json") => "json",
        _ => "text",
    }
}
