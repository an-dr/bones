//! Finding and refilling the generated blocks of a page.

use crate::Result;

const OPEN: &str = "<!-- generated: ";
const CLOSE: &str = "<!-- /generated -->";

/// `text` with every generated block's content replaced by what `render`
/// returns for its directive, line endings normalised to `\n`.
pub fn regenerate(text: &str, mut render: impl FnMut(&str) -> Result<String>) -> Result<String> {
    let text = text.replace("\r\n", "\n");
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(start) = rest.find(OPEN) {
        let line_end = rest[start..]
            .find("-->")
            .map(|i| start + i + 3)
            .ok_or("a generated block's opening comment is not closed with -->")?;
        let directive = rest[start + OPEN.len()..line_end - 3].trim();
        let close = rest[line_end..]
            .find(CLOSE)
            .map(|i| line_end + i)
            .ok_or_else(|| format!("the block `{directive}` has no {CLOSE}"))?;
        out.push_str(&rest[..line_end]);
        out.push_str("\n\n");
        out.push_str(render(directive)?.trim_end());
        out.push_str("\n\n");
        out.push_str(CLOSE);
        rest = &rest[close + CLOSE.len()..];
    }
    out.push_str(rest);
    Ok(out)
}
