//! Walking around obstacles: a line-of-sight test against boxes and a grid
//! A* that finds the next waypoint when the straight line is blocked.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Side of one grid cell, in world units.
pub const CELL: f32 = 16.0;
/// Most cells one search expands before it gives up.
const MAX_EXPANSIONS: usize = 4096;

/// A box nothing walks through: centre and half extents.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obstacle {
    /// Its centre.
    pub centre: (f32, f32),
    /// Half its width and height.
    pub half: (f32, f32),
}

impl Obstacle {
    /// Parses `game-behaviours/obstacles`' JSON: `[[cx, cy, hw, hh], ...]`.
    pub fn parse_list(json: &str) -> Result<Vec<Self>, String> {
        let rects: Vec<[f32; 4]> = serde_json::from_str(json).map_err(|err| err.to_string())?;
        rects
            .into_iter()
            .map(|[cx, cy, hw, hh]| {
                if [cx, cy, hw, hh].iter().all(|v| v.is_finite()) && hw >= 0.0 && hh >= 0.0 {
                    Ok(Self {
                        centre: (cx, cy),
                        half: (hw, hh),
                    })
                } else {
                    Err("every obstacle needs finite numbers and half extents of at least 0".into())
                }
            })
            .collect()
    }

    /// Whether a point lies inside the box grown by `margin`.
    fn contains(&self, (x, y): (f32, f32), margin: f32) -> bool {
        (x - self.centre.0).abs() < self.half.0 + margin
            && (y - self.centre.1).abs() < self.half.1 + margin
    }

    /// Whether the segment crosses the box grown by `margin` (slab test).
    fn crosses(&self, from: (f32, f32), to: (f32, f32), margin: f32) -> bool {
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        let axes = [
            (from.0, to.0 - from.0, self.centre.0, self.half.0 + margin),
            (from.1, to.1 - from.1, self.centre.1, self.half.1 + margin),
        ];
        for (start, delta, centre, half) in axes {
            let (low, high) = (centre - half, centre + half);
            if delta.abs() < f32::EPSILON {
                if start <= low || start >= high {
                    return false;
                }
                continue;
            }
            let (mut a, mut b) = ((low - start) / delta, (high - start) / delta);
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            t0 = t0.max(a);
            t1 = t1.min(b);
            if t0 >= t1 {
                return false;
            }
        }
        true
    }
}

/// Whether a walker `margin` wide can go straight from `from` to `to`.
pub fn clear_line(obstacles: &[Obstacle], from: (f32, f32), to: (f32, f32), margin: f32) -> bool {
    !obstacles.iter().any(|o| o.crosses(from, to, margin))
}

/// A ranged actor's own fixed collider must not block its shot.
pub fn clear_shot(obstacles: &[Obstacle], from: (f32, f32), to: (f32, f32)) -> bool {
    !obstacles
        .iter()
        .any(|obstacle| !obstacle.contains(from, 0.0) && obstacle.crosses(from, to, 0.0))
}

/// Whether any obstacle holds the point.
pub fn blocked(obstacles: &[Obstacle], at: (f32, f32), margin: f32) -> bool {
    obstacles.iter().any(|o| o.contains(at, margin))
}

fn cell_of((x, y): (f32, f32)) -> (i32, i32) {
    ((x / CELL).floor() as i32, (y / CELL).floor() as i32)
}

fn centre_of((cx, cy): (i32, i32)) -> (f32, f32) {
    ((cx as f32 + 0.5) * CELL, (cy as f32 + 0.5) * CELL)
}

/// The point to walk toward next on the way from `from` to `to`: `to` itself
/// when the line is clear, else the farthest visible cell centre on an A*
/// path. `None` when no path is found within the search budget.
pub fn next_waypoint(
    obstacles: &[Obstacle],
    from: (f32, f32),
    to: (f32, f32),
    margin: f32,
) -> Option<(f32, f32)> {
    if clear_line(obstacles, from, to, margin) {
        return Some(to);
    }
    let path = find_path(obstacles, from, to, margin)?;
    // Skip ahead to the farthest point still in sight, so walks stay smooth.
    path.iter()
        .rev()
        .find(|&&point| clear_line(obstacles, from, point, margin))
        .copied()
        .or_else(|| path.first().copied())
}

/// The velocity that walks from `at` toward `goal` at `speed`, around obstacles.
pub fn steer(
    obstacles: &[Obstacle],
    at: (f32, f32),
    goal: (f32, f32),
    speed: f32,
    margin: f32,
) -> (f32, f32) {
    let Some(point) = next_waypoint(obstacles, at, goal, margin) else {
        return (0.0, 0.0);
    };
    let (dx, dy) = (point.0 - at.0, point.1 - at.1);
    let length = (dx * dx + dy * dy).sqrt();
    if length <= f32::EPSILON {
        (0.0, 0.0)
    } else {
        (dx / length * speed, dy / length * speed)
    }
}

/// Grid A* with eight neighbours; diagonal steps may not cut a corner.
fn find_path(
    obstacles: &[Obstacle],
    from: (f32, f32),
    to: (f32, f32),
    margin: f32,
) -> Option<Vec<(f32, f32)>> {
    let start = cell_of(from);
    let goal = cell_of(to);
    let free = |cell: (i32, i32)| cell == goal || !blocked(obstacles, centre_of(cell), margin);
    let heuristic = |(x, y): (i32, i32)| {
        let (dx, dy) = ((x - goal.0).abs(), (y - goal.1).abs());
        // Octile distance in tenths of a cell.
        10 * (dx + dy) - 6 * dx.min(dy)
    };
    let mut open = BinaryHeap::new();
    let mut cost: HashMap<(i32, i32), i32> = HashMap::from([(start, 0)]);
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    open.push(Reverse((heuristic(start), start)));
    let mut expansions = 0;
    while let Some(Reverse((_, cell))) = open.pop() {
        if cell == goal {
            let mut path = vec![to];
            let mut at = cell;
            while let Some(&previous) = came_from.get(&at) {
                if previous != start {
                    path.push(centre_of(previous));
                }
                at = previous;
            }
            path.reverse();
            return Some(path);
        }
        expansions += 1;
        if expansions > MAX_EXPANSIONS {
            return None;
        }
        let here = cost[&cell];
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let next = (cell.0 + dx, cell.1 + dy);
            if !free(next) {
                continue;
            }
            let diagonal = dx != 0 && dy != 0;
            if diagonal && !(free((cell.0 + dx, cell.1)) && free((cell.0, cell.1 + dy))) {
                continue;
            }
            let step = if diagonal { 14 } else { 10 };
            let total = here + step;
            if cost.get(&next).is_none_or(|&known| total < known) {
                cost.insert(next, total);
                came_from.insert(next, cell);
                open.push(Reverse((total + heuristic(next), next)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Vec<Obstacle> {
        // A wall from y = -100 to 100 at x = 0, 16 wide.
        vec![Obstacle {
            centre: (0.0, 0.0),
            half: (8.0, 100.0),
        }]
    }

    #[test]
    fn a_clear_line_goes_straight() {
        assert_eq!(
            next_waypoint(&wall(), (-50.0, 200.0), (50.0, 200.0), 4.0),
            Some((50.0, 200.0))
        );
    }

    #[test]
    fn a_wall_is_walked_around() {
        let obstacles = wall();
        let mut at = (-60.0f32, 0.0f32);
        let goal = (60.0, 0.0);
        for _ in 0..400 {
            let Some(point) = next_waypoint(&obstacles, at, goal, 4.0) else {
                panic!("no path from {at:?}");
            };
            let (dx, dy) = (point.0 - at.0, point.1 - at.1);
            let length = (dx * dx + dy * dy).sqrt();
            if length < 2.0 {
                at = point;
            } else {
                at = (at.0 + dx / length * 2.0, at.1 + dy / length * 2.0);
            }
            assert!(
                !blocked(&obstacles, at, 0.0),
                "walked into the wall at {at:?}"
            );
            if (at.0 - goal.0).abs() < 1.0 && (at.1 - goal.1).abs() < 1.0 {
                return;
            }
        }
        panic!("never arrived; stopped at {at:?}");
    }

    #[test]
    fn an_enclosed_goal_has_no_path() {
        let ring = vec![
            Obstacle {
                centre: (0.0, -40.0),
                half: (48.0, 8.0),
            },
            Obstacle {
                centre: (0.0, 40.0),
                half: (48.0, 8.0),
            },
            Obstacle {
                centre: (-40.0, 0.0),
                half: (8.0, 48.0),
            },
            Obstacle {
                centre: (40.0, 0.0),
                half: (8.0, 48.0),
            },
        ];
        assert_eq!(next_waypoint(&ring, (-200.0, 0.0), (0.0, 0.0), 4.0), None);
    }

    #[test]
    fn obstacles_parse_and_reject_bad_numbers() {
        assert_eq!(Obstacle::parse_list("[[1, 2, 3, 4]]").unwrap().len(), 1);
        assert!(Obstacle::parse_list("[[1, 2, -3, 4]]").is_err());
    }
}
