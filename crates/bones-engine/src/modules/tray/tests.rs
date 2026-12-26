use crate::modules::tray::icon::Icon;

fn png(color: png::ColorType, pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(pixels)
        .unwrap();
    bytes
}

#[test]
fn an_rgba_icon_decodes_to_its_pixels() {
    let icon = Icon::from_png(&png(png::ColorType::Rgba, &[1, 2, 3, 4, 5, 6, 7, 8], 2, 1)).unwrap();
    assert_eq!((icon.width, icon.height), (2, 1));
    assert_eq!(icon.rgba, [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn an_icon_without_alpha_becomes_opaque_rgba() {
    let icon = Icon::from_png(&png(png::ColorType::Rgb, &[9, 8, 7], 1, 1)).unwrap();
    assert_eq!(icon.rgba, [9, 8, 7, 255]);
}

#[test]
fn bytes_that_are_not_a_png_are_refused() {
    assert!(Icon::from_png(b"not a png").is_err());
}
