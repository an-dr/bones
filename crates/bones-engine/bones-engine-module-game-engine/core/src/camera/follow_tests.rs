use super::*;

fn camera() -> Camera {
    let mut camera = Camera::new();
    camera.set_follow(1, 200.0, 100.0, 1.0);
    camera
}

fn settle(camera: &mut Camera, target: Vec2) -> Vec2 {
    camera.advance(Some(target), Some((1000.0, 500.0)), 0.1);
    camera.view().0
}

#[test]
fn bounds_replace_the_level_and_centre_when_too_small() {
    let mut camera = camera();
    assert_eq!(
        settle(&mut camera, Vec2::new(990.0, 0.0)),
        Vec2::new(800.0, 0.0)
    );
    camera.set_bounds(Vec2::new(-100.0, -50.0), Vec2::new(300.0, 0.0));
    // Clamped across; the 50 high rectangle sits in the middle of the view.
    assert_eq!(
        settle(&mut camera, Vec2::new(990.0, 0.0)),
        Vec2::new(100.0, -75.0)
    );
    camera.set_bounds(Vec2::ZERO, Vec2::ZERO);
    assert_eq!(settle(&mut camera, Vec2::ZERO), Vec2::ZERO);
}

#[test]
fn it_looks_ahead_of_a_moving_target_and_keeps_looking_when_it_stops() {
    let mut camera = camera();
    camera.set_look_ahead(40.0);
    let mut target = Vec2::new(500.0, 250.0);
    for _ in 0..40 {
        target.x += 5.0;
        settle(&mut camera, target);
    }
    let centre = settle(&mut camera, target).x + 100.0;
    assert!((centre - target.x - 40.0).abs() < 0.5, "{centre} {target}");
}
