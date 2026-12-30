//! A view that keeps its text between runs
#![allow(dead_code)]

// guide: editor
use bones_engine::bus::{ModuleContext, Registry};
use bones_engine::messages::ui::{kinds::TextEdit, Root, Spec, WidgetProps};
use bones_engine::ui::{Event, Frame, UiView};

const NAME: &str = "editor"; // the name given to ViewModule::new
const TEXT_ID: u32 = 1;

#[derive(Default)]
struct Editor {
    text: String,
    registry: Option<Registry>,
}

impl UiView for Editor {
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        let registry = ctx.get_service::<Registry>().ok_or("no registry")?;
        let saved = registry.load_state(NAME).map_err(|e| e.to_string())?;
        self.text = String::from_utf8_lossy(&saved).into_owned();
        self.registry = Some(registry.clone());
        Ok(())
    }

    fn on_event(&mut self, event: Event) {
        if let Event::Changed { id: TEXT_ID, text } = event {
            self.text = text;
        }
    }

    fn view(&mut self, _frame: &mut Frame<'_>) -> Spec {
        Spec {
            root: Root::Screen,
            body: TextEdit::multiline(self.text.clone())
                .rows(12)
                .monospace(true)
                .node(TEXT_ID),
        }
    }

    fn begin_shutdown(&mut self) {
        if let Some(registry) = &self.registry {
            if let Err(error) = registry.save_state(NAME, self.text.as_bytes()) {
                eprintln!("the text was not saved: {error}");
            }
        }
    }
}
// guide: end
