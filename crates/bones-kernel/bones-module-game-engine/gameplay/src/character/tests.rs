use super::{resolve, Contacts, Mover, Solid, Terrain};

const HALF: (f32, f32) = (8.0, 16.0);
const DT: f32 = 1.0 / 60.0;

fn block(centre: (f32, f32), half: (f32, f32)) -> Solid {
    Solid {
        centre,
        half,
        triangle: false,
    }
}

/// A floor whose top is at `y = 100`.
fn floor() -> Solid {
    block((0.0, 110.0), (1000.0, 10.0))
}

/// Walks for `frames`, falling under gravity, and returns each position.
fn walk(
    solids: &[Solid],
    from: (f32, f32),
    speed: f32,
    frames: usize,
) -> Vec<((f32, f32), Contacts)> {
    let terrain = Terrain {
        solids,
        max_slope: 46.0,
        step: 8.0,
        snap: 8.0,
    };
    let (mut at, mut fall, mut grounded) = (from, 0.0, false);
    (0..frames)
        .map(|_| {
            fall += 900.0 * DT;
            let mover = Mover {
                at,
                half: HALF,
                velocity: (speed, fall),
                grounded,
            };
            let (next, contacts) = resolve(mover, terrain, DT);
            at = next;
            grounded = contacts.floor;
            if grounded {
                fall = 0.0;
            }
            (at, contacts)
        })
        .collect()
}

#[test]
fn a_fall_ends_standing_on_the_floor_and_stays_there() {
    let path = walk(&[floor()], (0.0, 0.0), 0.0, 90);
    let (at, contacts) = path[89];
    assert_eq!(at, (0.0, 84.0));
    assert!(contacts.floor);
    assert!(path[60..].iter().all(|(_, c)| c.floor), "no jitter at rest");
}

#[test]
fn a_wall_stops_and_a_ledge_is_walked_up() {
    let wall = block((100.0, 60.0), (10.0, 40.0));
    let (at, contacts) = walk(&[floor(), wall], (0.0, 84.0), 120.0, 90)[89];
    assert_eq!((at.0, contacts.right, contacts.floor), (82.0, true, true));

    let ledge = block((100.0, 97.0), (40.0, 3.0));
    let path = walk(&[floor(), ledge], (0.0, 84.0), 120.0, 45);
    assert_eq!(path[44].0 .1, 78.0, "on top of the 6 high ledge");
    let off = walk(&[floor(), ledge], (0.0, 84.0), 120.0, 110);
    assert!(
        off.iter().skip(1).all(|(_, c)| c.floor),
        "never leaves the ground"
    );
    assert_eq!(off[109].0 .1, 84.0);
}

#[test]
fn a_gentle_hill_is_walked_over_and_a_steep_one_blocks() {
    let hill = Solid {
        centre: (150.0, 80.0),
        half: (60.0, 20.0),
        triangle: true,
    };
    let path = walk(&[floor(), hill], (40.0, 84.0), 120.0, 120);
    let highest = path.iter().map(|(at, _)| at.1).fold(f32::MAX, f32::min);
    assert!(highest < 50.0, "climbed to the top, reached {highest}");
    assert!(
        path.iter().skip(1).all(|(_, c)| c.floor),
        "stays on the slope"
    );
    assert_eq!(path[119].0 .1, 84.0, "and comes down the far side");

    let spike = Solid {
        centre: (150.0, 60.0),
        half: (10.0, 40.0),
        triangle: true,
    };
    let (at, contacts) = walk(&[floor(), spike], (40.0, 84.0), 120.0, 90)[89];
    assert_eq!((at.0, contacts.right), (132.0, true));
}

#[test]
fn a_ceiling_ends_a_rise() {
    let terrain = Terrain {
        solids: &[block((0.0, -10.0), (50.0, 10.0))],
        max_slope: 46.0,
        step: 8.0,
        snap: 8.0,
    };
    let mover = Mover {
        at: (0.0, 18.0),
        half: HALF,
        velocity: (0.0, -300.0),
        grounded: false,
    };
    let (at, contacts) = resolve(mover, terrain, DT);
    assert_eq!((at.1, contacts.ceiling), (16.0, true));
}
