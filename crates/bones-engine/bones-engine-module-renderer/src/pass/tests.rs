use super::*;

fn view(view: u8, x: u32) -> SetView {
    SetView {
        view,
        x,
        y: 0,
        w: 400,
        h: 600,
        camera_x: 10.0,
        camera_y: 20.0,
        zoom: 0.5,
    }
}

#[test]
fn view_zero_places_the_main_camera_and_the_rest_add_passes() {
    let main = (1.0, 2.0, 1.0);
    assert_eq!(passes(main, []).len(), 1);
    let split = passes(main, &[view(0, 0), view(1, 400)]);
    assert_eq!(
        (split[0].camera, split[0].rect),
        (main, Some((0, 0, 400, 600)))
    );
    assert_eq!(split[1].camera, (10.0, 20.0, 0.5));
    assert!(split[1].clear && !split[0].clear);
}
