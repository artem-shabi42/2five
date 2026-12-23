use collision::{
    query_cast_ray, query_overlap_circle, Aabb, Collider, LayerFilter, LayerId, LayerMask, Ray,
    SpatialHash,
};
use glam::Vec2;

fn layer(index: u32) -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(index))
}

fn both_0_1() -> LayerMask {
    LayerMask::from_layer(LayerId::new(0)).union(LayerMask::from_layer(LayerId::new(1)))
}

#[test]
fn multi_layer_filter_interacts_on_shared_allowed_layers() {
    let both = LayerFilter::multi(both_0_1());
    assert!(both.interacts(layer(0)));
    assert!(both.interacts(layer(1)));
    assert!(!both.interacts(layer(2)));
    assert!(!layer(0).interacts(layer(1)));

    let only_layer_0 = LayerFilter::from_layers(both_0_1(), LayerMask::from_layer(LayerId::new(0)));
    assert!(only_layer_0.interacts(layer(0)));
    assert!(!only_layer_0.interacts(layer(1)));
}

#[test]
fn multi_layer_filters_require_a_shared_allowed_layer() {
    let a = LayerFilter::from_layers(both_0_1(), LayerMask::from_layer(LayerId::new(0)));
    let b = LayerFilter::from_layers(both_0_1(), LayerMask::from_layer(LayerId::new(1)));
    assert!(!a.interacts(b));
    assert!(!b.interacts(a));
}

#[test]
fn multi_layer_overlap_and_ray_queries_hit_all_covered_layers() {
    let colliders = vec![
        Collider::circle(Vec2::ZERO, 1.0, layer(0)),
        Collider::circle(Vec2::ZERO, 1.0, layer(1)),
        Collider::circle(Vec2::ZERO, 1.0, layer(2)),
    ];
    let query = LayerFilter::multi(both_0_1());
    let hits = query_overlap_circle(&colliders, Vec2::ZERO, 0.5, query);
    assert_eq!(hits, vec![0, 1]);

    let ray = Ray::new(Vec2::new(-5.0, 0.0), Vec2::X, 10.0);
    let (index, _) = query_cast_ray(&colliders, &ray, query).expect("multi-layer ray hit");
    assert!(index == 0 || index == 1);
}

#[test]
fn spatial_hash_indexes_multi_layer_colliders_on_every_layer() {
    let mut hash = SpatialHash::new(1.0);
    let aabb = Aabb::from_center_half_extents(Vec2::ZERO, Vec2::splat(0.5));
    hash.insert(1, LayerFilter::multi(both_0_1()), aabb);
    hash.insert(2, layer(0), aabb);
    hash.insert(3, layer(1), aabb);
    hash.insert(4, layer(2), aabb);

    let query = hash.query(LayerFilter::multi(both_0_1()), aabb);
    assert_eq!(query, vec![1, 2, 3]);
    assert_eq!(hash.potential_pairs(), vec![(1, 2), (1, 3)]);
}
