use bones_engine_messages::ui::kinds::TextEdit;
use bones_engine_messages::ui::Event;

use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;

pub(crate) struct TextEditKind;

impl Kind for TextEditKind {
    type Props = TextEdit;

    fn draw(&self, ui: &mut egui::Ui, id: u32, props: TextEdit, cx: &mut DrawContext<'_>) {
        let mut text = props.text;
        let multiline = props.rows > 0;
        let field = if multiline {
            egui::TextEdit::multiline(&mut text)
                .desired_rows(props.rows as usize)
                .desired_width(ui.available_width())
        } else {
            // egui's usual field width, or less where the row is narrower, so
            // a field in a wrapping row leaves its neighbours room to wrap.
            let width = ui.spacing().text_edit_width.min(ui.available_width());
            egui::TextEdit::singleline(&mut text).desired_width(width)
        };
        let field = if props.monospace {
            field.font(egui::TextStyle::Monospace)
        } else {
            field
        };
        let field = field
            .hint_text(props.hint)
            .margin(egui::Margin::symmetric(10, 5));
        let refused = !props.error.is_empty();
        let response = ui
            .scope(|ui| {
                if refused {
                    // The look's own red, on the outline in every state.
                    let visuals = ui.visuals_mut();
                    let outline = egui::Stroke::new(1.5_f32, visuals.error_fg_color);
                    let widgets = &mut visuals.widgets;
                    for state in [
                        &mut widgets.inactive,
                        &mut widgets.hovered,
                        &mut widgets.active,
                    ] {
                        state.bg_stroke = outline;
                    }
                    visuals.selection.stroke = outline;
                }
                ui.add_enabled(!props.disabled, field)
            })
            .inner;
        if refused {
            ui.colored_label(ui.visuals().error_fg_color, props.error);
        }
        if props.focused && !response.has_focus() && !response.lost_focus() {
            response.request_focus();
        }
        if response.changed() {
            cx.emit(Event::Changed { id, text });
        }
        if !multiline && response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            cx.emit(Event::Submitted { id });
        }
    }
}
