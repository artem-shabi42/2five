use collision::{LayerId, Rect};
use glam::Vec2;
use height::{
    add_ramp_transition, add_stairs_transition, smooth_height, step_vertical, teleport_state,
    validate_stairs, AreaShape, HeightArea, HeightConfig, HeightError, HeightField, HeightLayer,
    HeightState, VerticalInterval,
};

fn layer(index: u32) -> LayerId {
    LayerId::new(index)
}

#[test]
fn vertical_interval_overlap_is_strict() {
    let a = VerticalInterval::new(0.0, 2.0);
    let b = VerticalInterval::new(1.0, 3.0);
    let touching = VerticalInterval::new(2.0, 3.0);
    assert!(a.overlaps(&b));
    assert!(!a.overlaps(&touching));
}

#[test]
fn smooth_height_uses_proportional_rate() {
    assert!((smooth_height(0.0, 10.0, 2.0, 0.1) - 2.0).abs() < 1.0e-5);
    assert!((smooth_height(0.0, 10.0, 100.0, 0.1) - 10.0).abs() < 1.0e-5);
}

#[test]
fn priority_areas_override_lower_priority() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(1.0))),
        layer(0),
        0.5,
        1,
    ));
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(1.0))),
        layer(0),
        1.25,
        5,
    ));
    assert!((field.height_at(layer(0), Vec2::ZERO) - 1.25).abs() < 1.0e-5);
    assert!((field.base_height(layer(0))).abs() < 1.0e-5);
}

#[test]
fn ramp_climbs_and_transitions_to_next_layer() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_layer(HeightLayer::new(layer(1), 2.0));
    add_ramp_transition(
        &mut field,
        layer(0),
        layer(1),
        Vec2::new(0.0, 0.0),
        Vec2::new(4.0, 0.0),
        2.0,
        0.0,
        2.0,
        10,
    );
    assert!((field.height_at(layer(0), Vec2::new(2.0, 0.0)) - 1.0).abs() < 1.0e-4);
    let config = HeightConfig {
        step_up: 0.5,
        smoothing_rate: 60.0,
        gravity: 20.0,
    };
    let mut state = HeightState::new(layer(0), 0.0);
    let mut transitioned = None;
    for i in 0..120 {
        let pos = Vec2::new((i as f32) * (4.0 / 120.0), 0.0);
        let step = step_vertical(&field, &mut state, pos, 1.0 / 60.0, &config);
        if step.transitioned.is_some() {
            transitioned = step.transitioned;
            break;
        }
    }
    assert_eq!(transitioned, Some(layer(1)));
    assert_eq!(state.layer, layer(1));
}

#[test]
fn stairs_respect_step_up_threshold() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_layer(HeightLayer::new(layer(1), 2.0));
    add_stairs_transition(
        &mut field,
        layer(0),
        layer(1),
        Vec2::new(0.0, 0.0),
        Vec2::new(5.0, 0.0),
        2.0,
        0.0,
        2.0,
        5,
        10,
    );
    let config = HeightConfig {
        step_up: 0.5,
        smoothing_rate: 120.0,
        gravity: 20.0,
    };
    let mut state = HeightState::new(layer(0), 0.0);
    for i in 0..100 {
        let x = (i as f32) * 0.05;
        let _ = step_vertical(&field, &mut state, Vec2::new(x, 0.0), 1.0 / 60.0, &config);
    }
    assert_eq!(state.layer, layer(1));
    assert!(state.foot_y > 1.5);

    let mut tall_field = HeightField::new();
    tall_field.add_layer(HeightLayer::new(layer(0), 0.0));
    tall_field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::new(1.0, 0.0), Vec2::splat(1.0))),
        layer(0),
        1.0,
        1,
    ));
    let mut blocked_state = HeightState::new(layer(0), 0.0);
    let step = step_vertical(
        &tall_field,
        &mut blocked_state,
        Vec2::new(1.0, 0.0),
        1.0 / 60.0,
        &config,
    );
    assert!(step.blocked);
    assert!((blocked_state.foot_y).abs() < 1.0e-5);
}

#[test]
fn teleport_and_falling_helpers() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_layer(HeightLayer::new(layer(1), 3.0));
    let mut state = HeightState::new(layer(1), 3.0);
    teleport_state(&mut state, layer(0), 0.0);
    assert_eq!(state.layer, layer(0));
    assert!(!state.grounded || state.foot_y == 0.0);

    let config = HeightConfig {
        step_up: 0.5,
        smoothing_rate: 12.0,
        gravity: 20.0,
    };
    let mut falling = HeightState {
        layer: layer(0),
        foot_y: 5.0,
        vertical_velocity: 0.0,
        grounded: false,
    };
    let step = step_vertical(&field, &mut falling, Vec2::ZERO, 1.0 / 60.0, &config);
    assert!(!step.grounded);
    assert!(falling.foot_y < 5.0);
    assert!(validate_stairs(0, 1.0).is_err());
    assert_eq!(validate_stairs(1, 0.0), Err(HeightError::InvalidWidth));
}
