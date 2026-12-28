use super::*;

#[test]
fn a_half_transparent_pixel_gets_its_full_colour_back() {
    let straight = pixels(&[128, 64, 0, 128, 9, 9, 9, 255, 0, 0, 0, 0]);
    assert_eq!(*straight, [255, 128, 0, 128, 9, 9, 9, 255, 0, 0, 0, 0]);
}

#[test]
fn a_transparent_corner_fades_the_colour_of_its_triangle() {
    let mut colors = [[200, 100, 50, 255], [0; 4], [0; 4]];
    vertices(&mut colors, &[0, 1, 2]);
    assert_eq!(colors[1], [200, 100, 50, 0]);
    assert_eq!(colors[2], [200, 100, 50, 0]);
}

#[test]
fn an_invisible_triangle_stays_as_it_is() {
    let mut colors = [[0; 4]; 3];
    vertices(&mut colors, &[0, 1, 2]);
    assert_eq!(colors, [[0; 4]; 3]);
}
