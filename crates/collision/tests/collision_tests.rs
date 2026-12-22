use collision::{
    query_cast_ray, query_overlap_circle, sweep_circle_vs_obb, sweep_circle_vs_rect, Aabb,
    Collider, LayerFilter, LayerId, LayerMask, Obb, Ray, Rect, SpatialHash,
};
use glam::Vec2;

fn layer(index: u32) -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(index))
}

#[test]
fn swept_circle_never_tunnels_through_rect() {
    let rect = Rect::new(Vec2::new(3.0, 0.0), Vec2::new(0.25, 0.5));
    let start = Vec2::new(-5.0, 0.0);
    let displacement = Vec2::new(10.0, 0.0);
    let hit = sweep_circle_vs_rect(start, 0.2, displacement, &rect).expect("wall hit");
    assert!(hit.toi > 0.0 && hit.toi < 1.0);
    assert!((hit.normal - Vec2::NEG_X).length() < 1.0e-4);
    let center_at_hit = start + displacement * hit.toi;
    assert!((center_at_hit.x - (3.0 - 0.25 - 0.2)).abs() < 1.0e-3);
}

#[test]
fn swept_circle_handles_rotated_obb() {
    let obb = Obb::new(Vec2::new(2.0, 0.0), Vec2::new(0.5, 1.0), 0.5);
    let start = Vec2::new(-2.0, 0.0);
    let displacement = Vec2::new(5.0, 0.0);
    let hit = sweep_circle_vs_obb(start, 0.25, displacement, &obb).expect("obb hit");
    assert!(hit.toi > 0.0 && hit.toi < 1.0);
    assert!(hit.normal.dot(displacement) < 0.0);
    assert!(!obb.contains_point(start + displacement * hit.toi));
}

#[test]
fn ray_and_overlap_queries_filter_layers_before_geometry() {
    let colliders = vec![
        Collider::circle(Vec2::new(0.0, 0.0), 1.0, layer(0)),
        Collider::circle(Vec2::new(0.0, 0.0), 1.0, layer(1)),
    ];
    let hits = query_overlap_circle(&colliders, Vec2::ZERO, 0.5, layer(1));
    assert_eq!(hits, vec![1]);
    let hits = query_overlap_circle(&colliders, Vec2::ZERO, 0.5, layer(2));
    assert!(hits.is_empty());

    let ray = Ray::new(Vec2::new(-5.0, 0.0), Vec2::X, 10.0);
    let (index, hit) = query_cast_ray(&colliders, &ray, layer(0)).expect("layer 0 hit");
    assert_eq!(index, 0);
    assert!((hit.distance - 4.0).abs() < 1.0e-4);
    assert!(query_cast_ray(&colliders, &ray, layer(2)).is_none());
}

#[test]
fn cross_layer_filter_rejects_even_with_multi_bit_masks() {
    let all = LayerMask::ALL;
    let a = LayerFilter::new(LayerId::new(0), all);
    let b = LayerFilter::new(LayerId::new(1), all);
    assert!(!a.interacts(b));
    assert!(a.interacts(LayerFilter::new(LayerId::new(0), LayerMask::ALL)));
}

#[test]
fn spatial_hash_partitions_by_layer_and_returns_stable_order() {
    let mut hash = SpatialHash::new(1.0);
    hash.insert(
        7,
        layer(0),
        Aabb::from_center_half_extents(Vec2::ZERO, Vec2::splat(0.5)),
    );
    hash.insert(
        3,
        layer(0),
        Aabb::from_center_half_extents(Vec2::new(0.2, 0.0), Vec2::splat(0.5)),
    );
    hash.insert(
        9,
        layer(1),
        Aabb::from_center_half_extents(Vec2::ZERO, Vec2::splat(0.5)),
    );
    let query = hash.query(
        layer(0),
        Aabb::from_center_half_extents(Vec2::new(0.1, 0.0), Vec2::splat(0.5)),
    );
    assert_eq!(query, vec![3, 7]);
    assert_eq!(hash.potential_pairs(), vec![(3, 7)]);
    assert!(hash
        .query(layer(2), Aabb::new(Vec2::splat(-2.0), Vec2::splat(2.0)))
        .is_empty());
}
