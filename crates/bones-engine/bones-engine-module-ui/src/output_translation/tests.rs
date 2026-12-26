use super::*;

/// A half-covered edge pixel of a light shape: premultiplied, its colour is
/// already scaled by its coverage. Unmultiplying it and blending straight is
/// what drew the grey corner arcs; it must reach the renderer as it is.
#[test]
fn texture_pixels_stay_premultiplied() {
    let edge = egui::Color32::from_rgba_premultiplied(113, 113, 113, 128);
    let image = egui::ColorImage::new([2, 1], vec![edge, egui::Color32::TRANSPARENT]);
    assert_eq!(
        color_image_to_premultiplied_rgba(&image),
        vec![113, 113, 113, 128, 0, 0, 0, 0]
    );
}
