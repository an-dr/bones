use super::*;

#[test]
fn the_size_comes_from_the_png_header() {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(800u32.to_be_bytes());
    png.extend(600u32.to_be_bytes());
    assert_eq!(png_size(&png), Some((800, 600)));
    assert_eq!(png_size(b"short"), None);
}
