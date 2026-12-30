//! Read-only world geometry shared with native extensions.

use std::sync::{Arc, RwLock};

/// Shared snapshot refreshed by game-core.
pub type QueryService = Arc<RwLock<WorldQuery>>;

/// Collider geometry supported by the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[non_exhaustive]
pub enum QueryShape {
    /// An axis-aligned rectangle.
    Rect,
    /// An isosceles triangle filling its box, point up.
    Triangle,
}

/// One collider in a world snapshot. Map geometry has no entity id.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct ColliderSnapshot {
    /// Application entity id, or none for map geometry.
    pub entity: Option<u32>,
    /// Collider center.
    pub position: (f32, f32),
    /// Half width and height.
    pub half: (f32, f32),
    /// World velocity.
    pub velocity: (f32, f32),
    /// Shape.
    pub shape: QueryShape,
    /// Collision membership bits.
    pub layer: u32,
    /// Map geometry or a fixed body: what a character cannot pass.
    pub solid: bool,
}

/// A ray hit; `fraction` runs from zero at the origin to one at the end.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct QueryHit {
    /// Entity hit, or none for map geometry.
    pub entity: Option<u32>,
    /// Point of intersection.
    pub point: (f32, f32),
    /// Fraction along the ray segment.
    pub fraction: f32,
}

/// Immutable view of game-core geometry between simulation updates.
#[derive(Debug, Default)]
pub struct WorldQuery {
    bodies: Vec<ColliderSnapshot>,
    centers: Vec<(u32, (f32, f32))>,
}

impl WorldQuery {
    /// Replaces the snapshot.
    pub fn replace(
        &mut self,
        mut bodies: Vec<ColliderSnapshot>,
        mut centers: Vec<(u32, (f32, f32))>,
    ) {
        bodies.sort_by_key(|body| body.entity);
        centers.sort_by_key(|(id, _)| *id);
        self.bodies = bodies;
        self.centers = centers;
    }

    /// Every entity's center, in ascending id order.
    pub fn centers(&self) -> &[(u32, (f32, f32))] {
        &self.centers
    }

    /// All collider snapshots.
    pub fn colliders(&self) -> &[ColliderSnapshot] {
        &self.bodies
    }

    /// Updates a collider's velocity between full snapshots.
    pub fn set_velocity(&mut self, entity: u32, velocity: (f32, f32)) {
        if let Ok(index) = self
            .bodies
            .binary_search_by_key(&Some(entity), |body| body.entity)
        {
            self.bodies[index].velocity = velocity;
        }
    }

    /// The latest collider velocity of an entity.
    pub fn velocity(&self, entity: u32) -> Option<(f32, f32)> {
        let index = self
            .bodies
            .binary_search_by_key(&Some(entity), |body| body.entity)
            .ok()?;
        Some(self.bodies[index].velocity)
    }

    /// Closest collider along a segment, restricted by membership mask.
    pub fn raycast(&self, from: (f32, f32), to: (f32, f32), mask: u32) -> Option<QueryHit> {
        if !finite(from) || !finite(to) {
            return None;
        }
        self.bodies
            .iter()
            .filter(|body| body.layer & mask != 0)
            .filter_map(|body| {
                let polygon = vertices(body);
                let t = if contains(&polygon, from) {
                    Some(0.0)
                } else {
                    edges(&polygon)
                        .filter_map(|(a, b)| intersection(from, to, a, b))
                        .min_by(f32::total_cmp)
                }?;
                Some(QueryHit {
                    entity: body.entity,
                    point: add(from, scale(sub(to, from), t)),
                    fraction: t,
                })
            })
            .min_by(|a, b| {
                a.fraction
                    .total_cmp(&b.fraction)
                    .then_with(|| a.entity.cmp(&b.entity))
            })
    }

    /// Colliders intersecting an axis-aligned rectangle.
    pub fn overlap_rect(
        &self,
        center: (f32, f32),
        half: (f32, f32),
        mask: u32,
    ) -> Vec<ColliderSnapshot> {
        if !finite(center) || !finite(half) || half.0 < 0.0 || half.1 < 0.0 {
            return Vec::new();
        }
        let query = vertices(&ColliderSnapshot {
            entity: None,
            position: center,
            half,
            velocity: (0.0, 0.0),
            shape: QueryShape::Rect,
            layer: mask,
            solid: false,
        });
        self.bodies
            .iter()
            .filter(|body| body.layer & mask != 0 && polygons_overlap(&vertices(body), &query))
            .copied()
            .collect()
    }

    /// Colliders intersecting a circle.
    pub fn overlap_circle(
        &self,
        center: (f32, f32),
        radius: f32,
        mask: u32,
    ) -> Vec<ColliderSnapshot> {
        if !finite(center) || !radius.is_finite() || radius < 0.0 {
            return Vec::new();
        }
        self.bodies
            .iter()
            .filter(|body| {
                let polygon = vertices(body);
                body.layer & mask != 0
                    && (contains(&polygon, center)
                        || edges(&polygon).any(|(a, b)| {
                            point_segment_distance_sq(center, a, b) <= radius * radius
                        }))
            })
            .copied()
            .collect()
    }

    /// Entity ids whose centers lie within a radius, in ascending order.
    pub fn entities_in_radius(&self, center: (f32, f32), radius: f32) -> Vec<u32> {
        if !finite(center) || !radius.is_finite() || radius < 0.0 {
            return Vec::new();
        }
        let mut ids: Vec<_> = self
            .centers
            .iter()
            .filter_map(|(id, at)| (length_sq(sub(*at, center)) <= radius * radius).then_some(*id))
            .collect();
        ids.sort_unstable();
        ids
    }
}

type Point = (f32, f32);
fn finite(a: Point) -> bool {
    a.0.is_finite() && a.1.is_finite()
}
fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn scale(a: Point, n: f32) -> Point {
    (a.0 * n, a.1 * n)
}
fn dot(a: Point, b: Point) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn cross(a: Point, b: Point) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn length_sq(a: Point) -> f32 {
    dot(a, a)
}
fn vertices(body: &ColliderSnapshot) -> Vec<Point> {
    let (x, y) = body.position;
    let (w, h) = body.half;
    match body.shape {
        QueryShape::Rect => vec![
            (x - w, y - h),
            (x + w, y - h),
            (x + w, y + h),
            (x - w, y + h),
        ],
        QueryShape::Triangle => vec![(x, y - h), (x + w, y + h), (x - w, y + h)],
    }
}
fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
        .take(points.len())
}
fn contains(poly: &[Point], point: Point) -> bool {
    let area: f32 = edges(poly).map(|(a, b)| cross(a, b)).sum();
    if area.abs() < 1e-6 {
        return edges(poly).any(|(a, b)| point_segment_distance_sq(point, a, b) <= 1e-10);
    }
    let mut positive = false;
    let mut negative = false;
    for (a, b) in edges(poly) {
        let c = cross(sub(b, a), sub(point, a));
        positive |= c > 1e-5;
        negative |= c < -1e-5;
    }
    !(positive && negative)
}
fn intersection(p: Point, q: Point, a: Point, b: Point) -> Option<f32> {
    let r = sub(q, p);
    let s = sub(b, a);
    let denominator = cross(r, s);
    if denominator.abs() < 1e-6 {
        if cross(sub(a, p), r).abs() >= 1e-6 {
            return None;
        }
        let length = length_sq(r);
        if length < 1e-12 {
            return (point_segment_distance_sq(p, a, b) <= 1e-10).then_some(0.0);
        }
        let t0 = dot(sub(a, p), r) / length;
        let t1 = dot(sub(b, p), r) / length;
        let start = t0.min(t1).max(0.0);
        return (start <= t0.max(t1).min(1.0)).then_some(start);
    }
    let t = cross(sub(a, p), s) / denominator;
    let u = cross(sub(a, p), r) / denominator;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}
fn polygons_overlap(a: &[Point], b: &[Point]) -> bool {
    contains(a, b[0])
        || contains(b, a[0])
        || edges(a).any(|(p, q)| edges(b).any(|(r, s)| intersection(p, q, r, s).is_some()))
}
fn point_segment_distance_sq(point: Point, a: Point, b: Point) -> f32 {
    let ab = sub(b, a);
    let n = length_sq(ab);
    let t = if n > 0.0 {
        (dot(sub(point, a), ab) / n).clamp(0.0, 1.0)
    } else {
        0.0
    };
    length_sq(sub(point, add(a, scale(ab, t))))
}

#[cfg(test)]
mod tests;
