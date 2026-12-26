use super::*;

fn body(id: Option<u32>, position: Point, shape: QueryShape, layer: u32) -> ColliderSnapshot {
    ColliderSnapshot {
        entity: id,
        position,
        half: (1.0, 1.0),
        velocity: (0.0, 0.0),
        shape,
        layer,
        solid: false,
    }
}

#[test]
fn queries_respect_geometry_layers_and_map_colliders() {
    let mut world = WorldQuery::default();
    world.replace(
        vec![
            body(Some(2), (3.0, 0.0), QueryShape::Rect, 1),
            body(None, (6.0, 0.0), QueryShape::Rect, 2),
            body(Some(3), (10.0, 0.0), QueryShape::Triangle, 1),
        ],
        vec![(3, (10.0, 0.0)), (2, (3.0, 0.0))],
    );
    assert_eq!(
        world.raycast((0.0, 0.0), (12.0, 0.0), 1).unwrap().entity,
        Some(2)
    );
    assert_eq!(
        world.raycast((0.0, 0.0), (12.0, 0.0), 2).unwrap().entity,
        None
    );
    assert_eq!(world.overlap_rect((3.0, 0.0), (0.0, 0.0), 1).len(), 1);
    assert!(world.overlap_rect((100.0, 0.0), (0.0, 0.0), 1).is_empty());
    assert!(world.overlap_circle((9.1, -0.9), 0.05, 1).is_empty());
    assert_eq!(world.entities_in_radius((0.0, 0.0), 4.0), vec![2]);
    assert!(world.raycast((0.0, f32::NAN), (1.0, 0.0), 1).is_none());
}

#[test]
fn raycast_counts_collinear_edges_and_starts_inside() {
    let mut world = WorldQuery::default();
    world.replace(vec![body(Some(1), (0.0, 0.0), QueryShape::Rect, 1)], vec![]);
    assert_eq!(
        world
            .raycast((-2.0, -1.0), (2.0, -1.0), 1)
            .unwrap()
            .fraction,
        0.25
    );
    assert_eq!(
        world.raycast((0.0, 0.0), (2.0, 0.0), 1).unwrap().fraction,
        0.0
    );
}
