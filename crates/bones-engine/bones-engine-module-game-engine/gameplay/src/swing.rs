//! Melee swings and which box one strikes.

use bones_engine_messages::gameplay::Direction;

/// One melee swing, as `gameplay/attack` carries it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub sequence: u32,
    pub origin: (f32, f32),
    pub direction: Direction,
    pub reach: f32,
    pub half_width: f32,
    pub damage: u8,
}

/// A box a swing may strike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub entity_id: u32,
    pub at: (f32, f32),
    pub half: [f32; 2],
}

/// The nearest target whose box touches the swing's lane: a rectangle from
/// the origin `reach` long and `2 * half_width` wide. Ties go to the lower id.
pub fn select_target(swing: Swing, targets: impl IntoIterator<Item = Target>) -> Option<Target> {
    let usable = |v: f32| v.is_finite();
    if !(swing.reach > 0.0 && swing.half_width >= 0.0)
        || ![
            swing.origin.0,
            swing.origin.1,
            swing.reach,
            swing.half_width,
        ]
        .into_iter()
        .all(usable)
    {
        return None;
    }
    let mut best: Option<(f32, Target)> = None;
    for target in targets {
        let [half_w, half_h] = target.half;
        if ![target.at.0, target.at.1, half_w, half_h]
            .into_iter()
            .all(usable)
            || half_w < 0.0
            || half_h < 0.0
        {
            continue;
        }
        let dx = target.at.0 - swing.origin.0;
        let dy = target.at.1 - swing.origin.1;
        let (forward, lateral, forward_extent, lateral_extent) = match swing.direction {
            Direction::Up => (-dy, dx, half_h, half_w),
            Direction::Down => (dy, dx, half_h, half_w),
            Direction::Left => (-dx, dy, half_w, half_h),
            Direction::Right => (dx, dy, half_w, half_h),
        };
        let inside = forward + forward_extent >= 0.0
            && forward - forward_extent <= swing.reach
            && lateral.abs() <= swing.half_width + lateral_extent;
        if !inside {
            continue;
        }
        let distance = dx * dx + dy * dy;
        let closer = best.is_none_or(|(best_distance, best_target)| {
            distance < best_distance
                || (distance == best_distance && target.entity_id < best_target.entity_id)
        });
        if closer {
            best = Some((distance, target));
        }
    }
    best.map(|(_, target)| target)
}
