//! Melee swings and which box one strikes.

use bones_engine_messages::game_behaviours::Direction;

/// One melee swing, as `game-behaviours/attack` carries it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    /// A number of its own, which each hit carries back.
    pub sequence: u32,
    /// Where it starts.
    pub origin: (f32, f32),
    /// Where it points.
    pub direction: Direction,
    /// How far it goes.
    pub reach: f32,
    /// Half the width of its lane.
    pub half_width: f32,
    /// Health it takes.
    pub damage: u8,
}

/// A box a swing may strike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    /// Who the box belongs to.
    pub entity_id: u32,
    /// Its centre.
    pub at: (f32, f32),
    /// Half its width and height.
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
