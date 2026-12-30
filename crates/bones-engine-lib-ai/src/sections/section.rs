use serde::Serialize;

/// A piece of guidance for AI agents, found again by its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Lowercase letters, digits, and single hyphens.
    pub id: String,
    pub lifetime: Lifetime,
    /// Markdown, starting with its heading.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[expect(clippy::exhaustive_enums)]
pub enum Lifetime {
    /// Stays until it is removed.
    Permanent,
    /// Ends by telling the agent to remove it when the work is finished.
    Temporary,
}

impl Lifetime {
    pub(super) const ALL: [Self; 2] = [Self::Permanent, Self::Temporary];

    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Permanent => "permanent",
            Self::Temporary => "temporary",
        }
    }
}

impl Section {
    /// The section with its markers, as it stands in the file.
    pub(super) fn render(&self) -> String {
        let mut text = self.text.replace("\r\n", "\n").trim().to_string();
        if self.lifetime == Lifetime::Temporary {
            text.push_str("\n\nThis section is temporary. Before the work is finished, remove it, from its begin marker to its end marker. Do not commit it.");
        }
        format!(
            "{}{} mode={} -->\n{text}\n{}{} -->\n",
            super::document::BEGIN,
            self.id,
            self.lifetime.word(),
            super::document::END,
            self.id
        )
    }
}
