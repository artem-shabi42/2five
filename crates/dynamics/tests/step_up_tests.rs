use collision::{LayerFilter, LayerId, Rect};
use dynamics::{
    step_dynamic_against_static, step_dynamic_against_static_with_step_up, BodyId, DynamicBody,
    PrismId, StaticPrism,
};
use glam::Vec2;
use height::VerticalInterval;

fn layer() -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(0))
}

fn body() -> DynamicBody {
    DynamicBody::dynamic(
        BodyId(1),
        Vec2::new(-2.0, 0.0),
        0.4,
        1.0,
        layer(),
        VerticalInterval::new(0.0, 1.7),
    )
    .with_velocity(Vec2::new(20.0, 0.0))
}

fn prism(height: f32) -> StaticPrism {
    StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(0.0, 0.0), Vec2::new(0.4, 2.0)),
        VerticalInterval::new(0.0, height),
        layer(),
    )
}

#[test]
fn low_step_is_skipped_with_step_up_and_blocks_without_it() {
    let mut blocked = body();
    let hits = step_dynamic_against_static(&mut blocked, 0.1, &[prism(0.4)]);
    assert!(!hits.is_empty());
    assert!(blocked.position.x < -0.7);

    let mut stepped = body();
    let hits = step_dynamic_against_static_with_step_up(&mut stepped, 0.1, &[prism(0.4)], 0.5);
    assert!(hits.is_empty());
    assert!(stepped.position.x > -0.8);
}

#[test]
fn tall_step_still_blocks_side_entry() {
    let mut body = body();
    let hits = step_dynamic_against_static_with_step_up(&mut body, 0.1, &[prism(1.2)], 0.5);
    assert!(!hits.is_empty());
    assert!(body.position.x < -0.7);
}
