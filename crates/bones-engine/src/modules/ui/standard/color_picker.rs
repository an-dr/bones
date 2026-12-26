use bones_engine_messages::ui::kinds::ColorPicker;
use bones_engine_messages::ui::Event;

use crate::modules::ui::draw_context::DrawContext;
use crate::modules::ui::kind::Kind;

pub(crate) struct ColorPickerKind;

impl Kind for ColorPickerKind {
    type Props = ColorPicker;

    fn draw(&self, ui: &mut egui::Ui, id: u32, props: ColorPicker, cx: &mut DrawContext<'_>) {
        let mut color = parse(&props.color);
        let alpha = if props.alpha {
            egui::color_picker::Alpha::OnlyBlend
        } else {
            egui::color_picker::Alpha::Opaque
        };
        if egui::color_picker::color_edit_button_srgba(ui, &mut color, alpha).changed() {
            cx.emit(Event::Changed {
                id,
                text: format(color, props.alpha),
            });
        }
    }
}

/// `#rrggbb` or `#rrggbbaa`; anything else is black.
pub(crate) fn parse(text: &str) -> egui::Color32 {
    let hex = text.trim().trim_start_matches('#');
    let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    match (hex.len(), channel(0), channel(2), channel(4)) {
        (6, Some(r), Some(g), Some(b)) => egui::Color32::from_rgb(r, g, b),
        (8, Some(r), Some(g), Some(b)) => {
            egui::Color32::from_rgba_unmultiplied(r, g, b, channel(6).unwrap_or(255))
        }
        _ => egui::Color32::BLACK,
    }
}

pub(crate) fn format(color: egui::Color32, alpha: bool) -> String {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    if alpha {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_reads_back_as_the_text_it_came_from() {
        assert_eq!(format(parse("#00bcd4"), false), "#00bcd4");
        assert_eq!(format(parse("#ff000080"), true), "#ff000080");
        assert_eq!(format(parse("nonsense"), false), "#000000");
    }
}
