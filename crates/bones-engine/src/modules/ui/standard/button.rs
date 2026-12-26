use bones_engine_messages::ui::kinds::Button;
use bones_engine_messages::ui::Event;

use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;

pub(crate) struct ButtonKind;

impl Kind for ButtonKind {
    type Props = Button;

    fn draw(&self, ui: &mut egui::Ui, id: u32, props: Button, cx: &mut DrawContext<'_>) {
        let button = egui::Button::new(props.label);
        let response = super::highlight::button(ui, |ui| ui.add_enabled(!props.disabled, button));
        if response.clicked() {
            cx.emit(Event::Clicked { id });
        }
    }
}
