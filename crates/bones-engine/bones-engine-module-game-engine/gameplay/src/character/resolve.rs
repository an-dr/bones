use super::{Contacts, Solid};

/// The moving box.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mover {
    pub at: (f32, f32),
    pub half: (f32, f32),
    pub velocity: (f32, f32),
    /// Whether it stood on something before this move.
    pub grounded: bool,
}

/// What it moves through, and what it can walk up.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Terrain<'a> {
    pub solids: &'a [Solid],
    /// The steepest side of a triangle that is floor, in degrees.
    pub max_slope: f32,
    /// The tallest ledge walked onto without jumping.
    pub step: f32,
    /// How far below its feet a walker stays attached to the ground.
    pub snap: f32,
}

impl Terrain<'_> {
    fn is_slope(&self, solid: &Solid) -> bool {
        solid.triangle && solid.slope() <= self.max_slope
    }

    fn boxes(&self) -> impl Iterator<Item = &Solid> {
        self.solids.iter().filter(|solid| !self.is_slope(solid))
    }

    fn free(&self, at: (f32, f32), half: (f32, f32)) -> bool {
        !self.boxes().any(|solid| solid.overlaps(at, half))
    }
}

/// Moves one axis at a time, stopping at what is in the way. Returns where
/// the box ends up and what it touches. Gravity points down the screen.
pub(crate) fn resolve(mover: Mover, terrain: Terrain<'_>, dt: f32) -> ((f32, f32), Contacts) {
    let Mover {
        mut at,
        half,
        velocity,
        grounded,
    } = mover;
    let mut contacts = Contacts::default();

    // Across, stepping onto ledges low enough to walk up.
    let wanted = at.0 + velocity.0 * dt;
    let mut x = wanted;
    let mut y = at.1;
    for solid in terrain.boxes() {
        if !solid.overlaps((x, y), half) {
            continue;
        }
        let raised = solid.top() - half.1;
        let rise = y - raised;
        if grounded && rise > 0.0 && rise <= terrain.step && terrain.free((x, raised), half) {
            y = raised;
            continue;
        }
        if velocity.0 > 0.0 {
            x = x.min(solid.centre.0 - solid.half.0 - half.0).max(at.0);
            contacts.right = true;
        } else if velocity.0 < 0.0 {
            x = x.max(solid.centre.0 + solid.half.0 + half.0).min(at.0);
            contacts.left = true;
        }
    }
    let travelled = (x - at.0).abs();
    at = (x, y);

    // Down or up.
    let mut y = at.1 + velocity.1 * dt;
    for solid in terrain.boxes() {
        if !solid.overlaps((at.0, y), half) {
            continue;
        }
        if velocity.1 >= 0.0 && at.1 <= solid.centre.1 {
            y = y.min(solid.top() - half.1);
            contacts.floor = true;
        } else if velocity.1 < 0.0 && at.1 >= solid.centre.1 {
            y = y.max(solid.bottom() + half.1);
            contacts.ceiling = true;
        }
    }

    // Slopes carry the middle of the feet.
    if velocity.1 >= 0.0 {
        // A walker follows the ground as far as it could have dropped.
        let follow = if grounded {
            terrain.snap + travelled * terrain.max_slope.to_radians().tan()
        } else {
            0.0
        };
        let climb = terrain.step + travelled * terrain.max_slope.to_radians().tan();
        for solid in terrain.solids.iter().filter(|s| terrain.is_slope(s)) {
            let Some(surface) = solid.surface(at.0) else {
                continue;
            };
            let feet = y + half.1;
            let sunk = feet - surface;
            if sunk >= -follow && sunk <= climb + velocity.1 * dt {
                y = surface - half.1;
                contacts.floor = true;
            }
        }
        // Walking off a step stays on the ground just below.
        if grounded && !contacts.floor {
            let below = terrain
                .boxes()
                .filter(|solid| solid.overlaps((at.0, y + terrain.snap), half))
                .map(|solid| solid.top() - half.1)
                .filter(|&rest| rest >= y)
                .min_by(f32::total_cmp);
            if let Some(rest) = below {
                y = rest;
                contacts.floor = true;
            }
        }
    }
    ((at.0, y), contacts)
}
