use collision::{LayerFilter, LayerId, Rect};
use dynamics::{
    apply_explosion, move_circle_sliding, move_circle_sliding_with_restitution, resolve_body_pairs,
    resolve_circle_pair, step_dynamic_against_static, step_dynamic_against_static_with_step_up,
    BodyId, DynamicBody, Explosion, PrismId, StaticPrism,
};
use glam::Vec2;
use height::VerticalInterval;

fn layer(index: u32) -> LayerFilter {
    LayerFilter::same_layer(LayerId::new(index))
}

fn interval(foot_y: f32) -> VerticalInterval {
    VerticalInterval::new(foot_y, foot_y + 1.8)
}

#[test]
fn circle_circle_separation_removes_overlap() {
    let mut a = DynamicBody::dynamic(
        BodyId(1),
        Vec2::new(0.0, 0.0),
        0.5,
        1.0,
        layer(0),
        interval(0.0),
    );
    let mut b = DynamicBody::dynamic(
        BodyId(2),
        Vec2::new(0.2, 0.0),
        0.5,
        1.0,
        layer(0),
        interval(0.0),
    );
    let contact = resolve_circle_pair(&mut a, &mut b, 0.2).expect("contact");
    assert!(contact.depth > 0.0);
    assert!(a.position.distance(b.position) >= 0.999);
}

#[test]
fn cross_layer_circles_never_separate_or_respond() {
    let mut bodies = vec![
        DynamicBody::dynamic(BodyId(1), Vec2::ZERO, 0.5, 1.0, layer(0), interval(0.0))
            .with_velocity(Vec2::new(1.0, 0.0)),
        DynamicBody::dynamic(
            BodyId(2),
            Vec2::new(0.1, 0.0),
            0.5,
            1.0,
            layer(1),
            interval(0.0),
        ),
    ];
    let contacts = resolve_body_pairs(&mut bodies, 4, 0.2);
    assert!(contacts.is_empty());
    assert!((bodies[0].position - Vec2::ZERO).length() < 1.0e-6);
    assert!((bodies[1].position - Vec2::new(0.1, 0.0)).length() < 1.0e-6);
    assert!((bodies[0].velocity - Vec2::new(1.0, 0.0)).length() < 1.0e-6);
}

#[test]
fn sliding_stops_at_wall_and_preserves_tangential_motion() {
    let wall = StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 3.0),
        layer(0),
    );
    let result = move_circle_sliding(
        Vec2::new(0.0, 0.0),
        0.4,
        Vec2::new(60.0, 30.0),
        0.1,
        layer(0),
        interval(0.0),
        &[wall],
    );
    assert!(result.position.x <= 2.0 - 0.25 - 0.4 + 1.0e-3);
    assert!(result.position.y > 0.5);
    assert!(result.velocity.x.abs() < 1.0e-4);
    assert!((result.velocity.y - 30.0).abs() < 1.0e-4);
    assert!(!result.hits.is_empty());
}

#[test]
fn static_prism_layer_filter_is_applied_before_sweep() {
    let wall = StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(1.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 3.0),
        layer(0),
    );
    let result = move_circle_sliding(
        Vec2::new(0.0, 0.0),
        0.4,
        Vec2::new(100.0, 0.0),
        0.1,
        layer(1),
        interval(0.0),
        &[wall],
    );
    assert!((result.position - Vec2::new(10.0, 0.0)).length() < 1.0e-5);
    assert!(result.hits.is_empty());
}

#[test]
fn explosion_falloff_and_layer_filtering() {
    let mut bodies = vec![
        DynamicBody::dynamic(
            BodyId(3),
            Vec2::new(1.0, 0.0),
            0.4,
            1.0,
            layer(0),
            interval(0.0),
        ),
        DynamicBody::dynamic(
            BodyId(1),
            Vec2::new(2.0, 0.0),
            0.4,
            1.0,
            layer(0),
            interval(0.0),
        ),
        DynamicBody::dynamic(
            BodyId(2),
            Vec2::new(0.5, 0.0),
            0.4,
            1.0,
            layer(1),
            interval(0.0),
        ),
    ];
    let explosion = Explosion::new(Vec2::ZERO, 4.0, 10.0, layer(0), interval(0.0));
    let hits = apply_explosion(&mut bodies, &explosion);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].body_id, BodyId(1));
    assert_eq!(hits[1].body_id, BodyId(3));
    let near = hits.iter().find(|h| h.body_id == BodyId(3)).unwrap();
    let far = hits.iter().find(|h| h.body_id == BodyId(1)).unwrap();
    assert!(near.impulse.length() > far.impulse.length());
    let layer_one = bodies.iter().find(|b| b.id == BodyId(2)).unwrap();
    assert!(layer_one.velocity.length() < 1.0e-6);
}

#[test]
fn explosion_boundary_and_non_finite_radius_are_ignored() {
    let mut bodies = vec![DynamicBody::dynamic(
        BodyId(1),
        Vec2::new(4.0, 0.0),
        0.4,
        1.0,
        layer(0),
        interval(0.0),
    )];
    let at_edge = Explosion::new(Vec2::ZERO, 4.0, 10.0, layer(0), interval(0.0));
    assert!(apply_explosion(&mut bodies, &at_edge).is_empty());
    assert_eq!(bodies[0].velocity, Vec2::ZERO);

    let nan_radius = Explosion::new(Vec2::ZERO, f32::NAN, 10.0, layer(0), interval(0.0));
    assert!(apply_explosion(&mut bodies, &nan_radius).is_empty());
    assert_eq!(bodies[0].velocity, Vec2::ZERO);
}

#[test]
fn deterministic_resolution_order_is_id_sorted() {
    let mut bodies_a = vec![
        DynamicBody::dynamic(
            BodyId(3),
            Vec2::new(0.0, 0.0),
            0.5,
            1.0,
            layer(0),
            interval(0.0),
        ),
        DynamicBody::dynamic(
            BodyId(1),
            Vec2::new(0.4, 0.0),
            0.5,
            1.0,
            layer(0),
            interval(0.0),
        ),
        DynamicBody::dynamic(
            BodyId(2),
            Vec2::new(0.2, 0.1),
            0.5,
            1.0,
            layer(0),
            interval(0.0),
        ),
    ];
    let mut bodies_b = bodies_a.clone();
    bodies_b.reverse();
    resolve_body_pairs(&mut bodies_a, 4, 0.15);
    resolve_body_pairs(&mut bodies_b, 4, 0.15);
    bodies_a.sort_by_key(|b| b.id);
    bodies_b.sort_by_key(|b| b.id);
    for (a, b) in bodies_a.iter().zip(bodies_b.iter()) {
        assert_eq!(a.position, b.position);
        assert_eq!(a.velocity, b.velocity);
    }
}

fn restitution_body(x: f32, velocity_x: f32, restitution: f32) -> DynamicBody {
    DynamicBody::dynamic(
        BodyId(1),
        Vec2::new(x, 0.0),
        0.4,
        1.0,
        layer(0),
        interval(0.0),
    )
    .with_velocity(Vec2::new(velocity_x, 0.0))
    .with_restitution(restitution)
}

fn restitution_wall() -> StaticPrism {
    StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 3.0),
        layer(0),
    )
}

#[test]
fn static_restitution_bounces_and_default_is_zero() {
    let wall = restitution_wall();
    let contact_x = 2.0 - 0.25 - 0.4;
    let mut bouncing = restitution_body(1.0, 5.0, 0.5);
    let hits = step_dynamic_against_static(&mut bouncing, 0.1, &[wall.clone()]);
    assert!(!hits.is_empty());
    assert!(
        (bouncing.velocity.x + 2.5).abs() < 1.0e-4,
        "normal velocity should reflect with restitution: {:?}",
        bouncing.velocity
    );
    assert!(
        bouncing.position.x < contact_x,
        "body should bounce back out of wall"
    );
    assert!(bouncing.position.x > 1.0);

    let mut default_body = restitution_body(1.0, 5.0, 0.0);
    let hits = step_dynamic_against_static(&mut default_body, 0.1, &[wall]);
    assert!(!hits.is_empty());
    assert!(
        default_body.velocity.x.abs() < 1.0e-4,
        "default restitution must not bounce: {:?}",
        default_body.velocity
    );
    assert!(default_body.position.x <= contact_x + 1.0e-3);
    assert!(default_body.position.x > contact_x - 0.05);
}

#[test]
fn restitution_respects_layer_interval_and_step_up_filters() {
    let other_layer = StaticPrism::from_rect(
        PrismId(1),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 3.0),
        layer(1),
    );
    let mut body = restitution_body(1.0, 5.0, 0.8);
    let hits = step_dynamic_against_static(&mut body, 0.1, &[other_layer]);
    assert!(hits.is_empty());
    assert!((body.velocity.x - 5.0).abs() < 1.0e-5);
    assert!(body.position.x > 1.4);

    let tall_above = StaticPrism::from_rect(
        PrismId(2),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(2.0, 3.0),
        layer(0),
    );
    let mut body = restitution_body(1.0, 5.0, 0.8);
    let hits = step_dynamic_against_static(&mut body, 0.1, &[tall_above]);
    assert!(hits.is_empty());
    assert!((body.velocity.x - 5.0).abs() < 1.0e-5);

    let low_step = StaticPrism::from_rect(
        PrismId(3),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 0.4),
        layer(0),
    );
    let mut body = restitution_body(1.0, 5.0, 0.8);
    let hits = step_dynamic_against_static_with_step_up(&mut body, 0.1, &[low_step], 0.5);
    assert!(hits.is_empty(), "step-up low prism must not bounce");
    assert!((body.velocity.x - 5.0).abs() < 1.0e-5);
}

#[test]
fn restitution_is_deterministic_and_order_independent() {
    let wall_a = restitution_wall();
    let wall_b = StaticPrism::from_rect(
        PrismId(2),
        Rect::new(Vec2::new(2.0, 0.0), Vec2::new(0.25, 5.0)),
        VerticalInterval::new(0.0, 3.0),
        layer(0),
    );
    let direct = move_circle_sliding_with_restitution(
        Vec2::new(1.0, 0.0),
        0.4,
        Vec2::new(5.0, 1.0),
        0.1,
        layer(0),
        interval(0.0),
        &[wall_a.clone(), wall_b.clone()],
        0.35,
    );
    let reversed = move_circle_sliding_with_restitution(
        Vec2::new(1.0, 0.0),
        0.4,
        Vec2::new(5.0, 1.0),
        0.1,
        layer(0),
        interval(0.0),
        &[wall_b, wall_a],
        0.35,
    );
    assert_eq!(direct, reversed);
    let mut body_a = restitution_body(1.0, 5.0, 0.35);
    let mut body_b = restitution_body(1.0, 5.0, 0.35);
    let hits_a = step_dynamic_against_static(&mut body_a, 0.1, &[restitution_wall()]);
    let hits_b = step_dynamic_against_static(&mut body_b, 0.1, &[restitution_wall()]);
    assert_eq!(body_a, body_b);
    assert_eq!(hits_a, hits_b);
    assert!(body_a.velocity.x < 0.0);
}
