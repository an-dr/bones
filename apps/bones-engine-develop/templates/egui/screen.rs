//! The application's screen: a button that counts its clicks.

use bones_engine::messages::ui::kinds::{Button, Label};
use bones_engine::messages::ui::{Layout, Node, Root, Spec, WidgetProps};
use bones_engine::ui::{Event, Frame, UiView};

const BUTTON: u32 = 1;

#[derive(Default)]
pub struct Screen {
    clicks: u32,
}

impl Screen {
    fn text(&self) -> String {
        format!("Clicked {} times", self.clicks)
    }
}

impl UiView for Screen {
    /// What the user did to a widget, named by its id.
    fn on_event(&mut self, event: Event) {
        if let Event::Clicked { id: BUTTON } = event {
            self.clicks += 1;
        }
    }

    /// The whole screen, described anew for every frame.
    fn view(&mut self, _frame: &mut Frame<'_>) -> Spec {
        let content = Node::container(
            Layout::Centred,
            vec![
                Label { text: self.text() }.node(0),
                Button::new("Click").node(BUTTON),
            ],
        );
        Spec {
            root: Root::Screen,
            body: Node::container(Layout::Vertical, vec![content]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_on_the_button_counts() {
        let mut screen = Screen::default();
        assert_eq!(screen.text(), "Clicked 0 times");
        screen.on_event(Event::Clicked { id: BUTTON });
        assert_eq!(screen.text(), "Clicked 1 times");
    }

    #[test]
    fn a_click_elsewhere_does_not() {
        let mut screen = Screen::default();
        screen.on_event(Event::Clicked { id: BUTTON + 1 });
        assert_eq!(screen.text(), "Clicked 0 times");
    }
}
