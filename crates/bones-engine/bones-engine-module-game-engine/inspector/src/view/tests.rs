use super::View;

#[test]
fn a_window_point_goes_through_the_letterbox_and_the_camera() {
    let view = View {
        canvas: (800, 600),
        window: (1600, 1400),
        origin: (0.0, 0.0),
        camera: (100.0, 50.0, 2.0),
    };
    // Twice the size, with 100 window pixels of bar above and below.
    assert_eq!(view.world((0.0, 100.0)), (100.0, 50.0));
    assert_eq!(view.world((400.0, 300.0)), (200.0, 100.0));
}
