use collision::{LayerFilter, LayerId, LayerMask, Rect};
use dynamics::{
    apply_explosion, move_circle_sliding, BodyId, DynamicBody, Explosion, PrismId, StaticPrism,
};
use glam::Vec2;
use height::VerticalInterval;

fn layer(index: u32) -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(index))
}

fn both_0_1() -> LayerMask {
    LayerMask::from_layer(LayerId::new(0)).union(LayerMask::from_layer(LayerId::new(1)))
}

#[test]
fn multi_layer_explosion_hits_both_layers_but_not_third() {
    let mut bodies = vec![
        DynamicBody::dynamic(
            BodyId(1),
            Vec2::new(1.0, 0.0),
            0.4,
            1.0,
            layer(0),
            VerticalInterval::new(0.0, 1.8),
        ),
        DynamicBody::dynamic(
            BodyId(2),
            Vec2::new(1.0, 0.0),
            0.4,
            1.0,
            layer(1),
            VerticalInterval::new(2.0, 3.8),
        ),
        DynamicBody::dynamic(
            BodyId(3),
            Vec2::new(1.0, 0.0),
            0.4,
            1.0,
            layer(2),
            VerticalInterval::new(4.0, 5.8),
        ),
    ];
    let explosion = Explosion::multi_layer(
        Vec2::ZERO,
        5.0,
        10.0,
        both_0_1(),
        VerticalInterval::new(0.0, 4.0),
    );
    let hits = apply_explosion(&mut bodies, &explosion);
    assert_eq!(hits.len(), 2);
    assert!(bodies[0].velocity.length() > 0.0);
    assert!(bodies[1].velocity.length() > 0.0);
    assert!(bodies[2].velocity.length() < 1.0e-6);
}

#[test]
fn multi_layer_static_prism_blocks_both_covered_layers() {
    let prism = StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 4.0),
        LayerFilter::multi(both_0_1()),
    );
    for layer_index in 0..=1 {
        let result = move_circle_sliding(
            Vec2::ZERO,
            0.4,
            Vec2::new(100.0, 0.0),
            0.1,
            layer(layer_index),
            VerticalInterval::new(2.0 * layer_index as f32, 2.0 * layer_index as f32 + 1.8),
            std::slice::from_ref(&prism),
        );
        assert!(
            result.position.x < 2.0,
            "layer {layer_index} should be blocked"
        );
        assert!(!result.hits.is_empty());
    }
    let result = move_circle_sliding(
        Vec2::ZERO,
        0.4,
        Vec2::new(100.0, 0.0),
        0.1,
        layer(2),
        VerticalInterval::new(0.0, 1.8),
        &[prism],
    );
    assert!(result.position.x > 9.0);
    assert!(result.hits.is_empty());
}
