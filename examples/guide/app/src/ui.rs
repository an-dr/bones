//! docs/user-guide/app/ui.md

use bones_kernel::Kernel;

fn main() -> bones_kernel::Result<()> {
    // guide: view
    use bones_kernel::messages::ui::{kinds::Label, Root, Spec, WidgetProps};
    use bones_kernel::ui::{Event, Frame, UiView, ViewModule};

    #[derive(Default)]
    struct Counter {
        clicks: u32,
    }

    impl UiView for Counter {
        fn on_event(&mut self, event: Event) {
            if let Event::Clicked { .. } = event {
                self.clicks += 1;
            }
        }

        fn view(&mut self, _frame: &mut Frame<'_>) -> Spec {
            Spec {
                root: Root::Screen,
                body: Label {
                    text: self.clicks.to_string(),
                }
                .node(0),
            }
        }
    }

    Kernel::new()
        .window("Counter", 640, 480)
        .ui()
        .module(ViewModule::new("app", Counter::default()))
        .run()?;
    // guide: end
    Ok(())
}
