use bones_engine_messages::ui::kinds::Selectable;
use bones_engine_messages::ui::Event;

use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;

pub(crate) struct SelectableKind;

impl Kind for SelectableKind {
    type Props = Selectable;

    fn draw(&self, ui: &mut egui::Ui, id: u32, props: Selectable, cx: &mut DrawContext<'_>) {
        if super::highlight::selectable(ui, props.selected, &props.label).clicked() {
            cx.emit(Event::Clicked { id });
        }
    }
}
