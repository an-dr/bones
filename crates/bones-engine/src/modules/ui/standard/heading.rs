use bones_engine_messages::ui::kinds::Heading;

use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;

pub(crate) struct HeadingKind;

impl Kind for HeadingKind {
    type Props = Heading;

    fn draw(&self, ui: &mut egui::Ui, _id: u32, props: Heading, _cx: &mut DrawContext<'_>) {
        ui.heading(props.text);
    }
}
