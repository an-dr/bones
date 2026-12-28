//! The web page `page.html` and the logic behind it: it counts the clicks.

use bones_engine::bus::{Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine::logging::Logger;
use bones_engine::messages::web::{Command, OpenPanel, PageMessage, PanelSource, SendJson};
use bones_engine::messages::{DecodeMessage, Message};

const NAME: &str = "page";
const PANEL: &str = "main";
const HTML: &str = include_str!("page.html");

#[derive(Default)]
pub struct Page {
    registry: Option<Registry>,
    logger: Logger,
    clicks: u32,
}

impl Page {
    /// Asks the web module for something, and logs a refusal.
    fn web(&self, command: Command<'_>) {
        let Some(registry) = &self.registry else {
            return;
        };
        if let Err(error) = registry.call(NAME, "web", &command.encode()) {
            self.logger.error(NAME, &format!("web panel: {error:?}"));
        }
    }

    /// The answer to a message from the page, if it needs one.
    fn answer(&mut self, json: &str) -> Option<String> {
        if !json.contains("\"click\"") {
            return None;
        }
        self.clicks += 1;
        Some(format!("{{\"count\":{}}}", self.clicks))
    }
}

impl Module for Page {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.registry = ctx.get_service::<Registry>().cloned();
        self.logger = ctx.get_service::<Logger>().cloned().unwrap_or_default();
        ctx.subscribe(PageMessage::TOPIC);
        self.web(Command::Open(OpenPanel {
            panel: PANEL,
            source: PanelSource::Html(HTML),
        }));
        Ok(())
    }
}

impl Handler for Page {
    fn handle(&mut self, envelope: &Envelope) {
        let Ok(message) = PageMessage::decode(&envelope.payload) else {
            return;
        };
        // Every part hears every page: answer only this one.
        if message.owner != NAME || message.panel != PANEL {
            return;
        }
        if let Some(json) = self.answer(message.json) {
            self.web(Command::SendJson(SendJson {
                panel: PANEL,
                json: &json,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_click_is_counted() {
        let mut page = Page::default();
        assert_eq!(page.answer(r#"{"click":true}"#).unwrap(), r#"{"count":1}"#);
        assert_eq!(page.answer(r#"{"click":true}"#).unwrap(), r#"{"count":2}"#);
    }

    #[test]
    fn another_message_gets_no_answer() {
        assert_eq!(Page::default().answer("{}"), None);
    }
}
