/// The fields of a `SKILL.md` header.
///
/// Reads the part of YAML that skill headers use for the fields needed here:
/// plain and quoted values, and `>` or `|` blocks. A nested key is written
/// `parent.key`.
pub struct Frontmatter {
    fields: Vec<(String, String)>,
}

impl Frontmatter {
    /// `None` when `text` does not start with a `---` header.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let (header, _) = text.strip_prefix("---\n")?.split_once("\n---")?;
        let mut fields: Vec<(String, String)> = Vec::new();
        let mut parent = String::new();
        for line in header.lines() {
            let indented = line.starts_with([' ', '\t']);
            let content = line.trim();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            // An indented line continues the value above it, unless that value
            // is empty: then it is a nested key.
            if indented {
                if let Some((key, value)) = fields.last_mut() {
                    if *key == parent && !value.is_empty() {
                        if matches!(value.as_str(), ">" | "|" | ">-" | "|-" | ">+" | "|+") {
                            value.clear();
                        } else {
                            value.push(' ');
                        }
                        value.push_str(content);
                        continue;
                    }
                }
            }
            let Some((key, value)) = content.split_once(':') else {
                continue;
            };
            let key = if indented {
                format!("{parent}.{key}")
            } else {
                parent = key.to_string();
                parent.clone()
            };
            fields.push((key, value.trim().to_string()));
        }
        Some(Self { fields })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        let (_, value) = self.fields.iter().find(|(name, _)| name == key)?;
        let value = ['"', '\'']
            .into_iter()
            .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
            .unwrap_or(value);
        (!value.is_empty()).then_some(value)
    }
}
