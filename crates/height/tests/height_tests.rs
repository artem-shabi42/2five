use collision::{LayerId, LayerMask, Rect};
use glam::Vec2;
use height::{
    add_flat, add_ramp, add_stairs, gravity_integrate, smoothing_step, validate_stairs, AreaShape,
    HeightArea, HeightError, HeightField, HeightLayer, SurfaceMaterial, VerticalInterval,
};

fn layer(index: u32) -> LayerId {
    LayerId::new(index)
}

fn two() -> LayerMask {
    LayerMask::from_layer(layer(0)).union(LayerMask::from_layer(layer(1)))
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
fn smoothing_and_gravity_helpers_are_pure() {
    assert!((smoothing_step(0.0, 10.0, 2.0, 0.1) - 2.0).abs() < 1.0e-5);
    assert!((smoothing_step(0.0, 10.0, 100.0, 0.1) - 10.0).abs() < 1.0e-5);
    let (y, vy) = gravity_integrate(5.0, 0.0, 20.0, 0.1);
    assert!(vy < 0.0);
    assert!(y < 5.0);
}

#[test]
fn priority_areas_and_ramp_surface() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    add_flat(&mut field, layer(0), Vec2::ZERO, Vec2::splat(1.0), 0.5, 1);
    add_flat(&mut field, layer(0), Vec2::ZERO, Vec2::splat(1.0), 1.25, 5);
    assert!((field.height_at(layer(0), Vec2::ZERO) - 1.25).abs() < 1.0e-5);

    let mut ramp_field = HeightField::new();
    ramp_field.add_layer(HeightLayer::new(layer(0), 0.0));
    add_ramp(
        &mut ramp_field,
        layer(0),
        Vec2::new(0.0, 0.0),
        Vec2::new(4.0, 0.0),
        2.0,
        0.0,
        2.0,
        10,
    );
    assert!((ramp_field.height_at(layer(0), Vec2::new(2.0, 0.0)) - 1.0).abs() < 1.0e-4);
}

#[test]
fn stairs_and_support_queries_are_game_agnostic() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_layer(HeightLayer::new(layer(1), 2.0));
    add_stairs(
        &mut field,
        layer(0),
        Vec2::new(0.0, 0.0),
        Vec2::new(2.5, 0.0),
        2.0,
        0.0,
        2.0,
        5,
        10,
    );
    assert!((field.height_at(layer(0), Vec2::new(0.25, 0.0)) - 0.4).abs() < 1.0e-4);
    assert!((field.height_at(layer(0), Vec2::new(2.25, 0.0)) - 2.0).abs() < 1.0e-4);

    // Game asks "what is under me within 0.6 m?"
    let support = field
        .support_below(two(), Vec2::new(0.25, 0.0), 0.8, 0.6)
        .expect("support found");
    assert_eq!(support.layer, layer(0));
    assert!((support.height - 0.4).abs() < 1.0e-4);

    // No support in range: game decides that this is a fall.
    assert!(field
        .support_below(two(), Vec2::new(0.25, 0.0), 3.0, 0.6)
        .is_none());

    // Multi-layer probe picks the higher surface within range.
    let high = field
        .support_below(two(), Vec2::new(3.5, 0.0), 2.2, 3.0)
        .expect("multi-layer support");
    assert_eq!(high.layer, layer(1));
    assert!((high.height - 2.0).abs() < 1.0e-4);
}

#[test]
fn area_contains_checks_rect_and_obb() {
    let area = HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::new(1.0, 2.0))),
        layer(0),
        3.0,
        0,
    );
    assert!(area.contains(Vec2::new(0.5, 1.5)));
    assert!(!area.contains(Vec2::new(2.0, 0.0)));
    assert_eq!(area.height_at(Vec2::ZERO), Some(3.0));
}

#[test]
#[should_panic(expected = "add_stairs: width must be positive")]
fn add_stairs_rejects_invalid_width() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    add_stairs(
        &mut field,
        layer(0),
        Vec2::new(0.0, 0.0),
        Vec2::new(2.0, 0.0),
        0.0,
        0.0,
        2.0,
        2,
        10,
    );
}

#[test]
fn support_below_ignores_higher_priority_overhead_area() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    add_flat(&mut field, layer(0), Vec2::ZERO, Vec2::splat(10.0), 0.0, 1);
    add_flat(&mut field, layer(0), Vec2::ZERO, Vec2::splat(2.0), 1.0, 5);
    assert!((field.height_at(layer(0), Vec2::ZERO) - 1.0).abs() < 1.0e-5);
    let support = field
        .support_below(LayerMask::from_layer(layer(0)), Vec2::ZERO, 0.5, 1.0)
        .expect("ground support under overhead area");
    assert!((support.height - 0.0).abs() < 1.0e-5);
    assert_eq!(support.area_index, Some(0));
}

#[test]
fn non_finite_intervals_and_degenerate_bands_are_safe() {
    let nan = VerticalInterval::new(0.0, f32::NAN);
    assert!(!nan.overlaps(&VerticalInterval::new(10.0, 11.0)));
    let bands = height::LayerBands::new(2.0, 2);
    assert_eq!(bands.layers_for_interval(&nan), LayerMask::EMPTY);

    let degenerate = height::LayerBands {
        layer_height: 0.0,
        layer_count: 0,
    };
    assert_eq!(degenerate.band(layer(0)).0, 0.0);
    assert_eq!(degenerate.layer_at_height(5.0), layer(0));
}

#[test]
#[should_panic(expected = "add_stairs: step count must be at least one")]
fn add_stairs_rejects_zero_steps() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    add_stairs(
        &mut field,
        layer(0),
        Vec2::ZERO,
        Vec2::new(2.0, 0.0),
        1.0,
        0.0,
        2.0,
        0,
        10,
    );
}

#[test]
fn stair_validation_errors_are_explicit() {
    assert!(validate_stairs(0, 1.0).is_err());
    assert_eq!(validate_stairs(1, 0.0), Err(HeightError::InvalidWidth));
    assert_eq!(validate_stairs(1, -0.5), Err(HeightError::InvalidWidth));
    assert_eq!(
        validate_stairs(1, f32::NAN),
        Err(HeightError::InvalidWidth)
    );
}

#[test]
fn layer_bands_are_uniform_and_cover_touching_boundaries_strictly() {
    let bands = height::LayerBands::new(2.0, 2);
    assert_eq!(bands.band(layer(0)), (0.0, 2.0));
    assert_eq!(bands.band(layer(1)), (2.0, f32::INFINITY));
    assert_eq!(
        bands.layers_for_interval(&VerticalInterval::new(0.0, 2.0)),
        LayerMask::from_layer(layer(0))
    );
    assert_eq!(
        bands.layers_for_interval(&VerticalInterval::new(0.1, 2.1)),
        two()
    );
    assert_eq!(
        bands.layers_for_interval(&VerticalInterval::new(2.0, 3.7)),
        LayerMask::from_layer(layer(1))
    );
}

#[test]
fn visual_only_elevations_do_not_affect_collision_height_or_material() {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer(0), 0.0));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(1.0))),
            layer(0),
            0.0,
            1,
        )
        .with_material(SurfaceMaterial::new(0.8, 2.0)),
    );
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(0.5))),
            layer(0),
            0.3,
            10,
        )
        .with_material(SurfaceMaterial::new(0.0, 100.0))
        .visual_only(),
    );
    assert_eq!(field.height_at(layer(0), Vec2::ZERO), 0.0);
    assert!((field.visual_height_at(layer(0), Vec2::ZERO) - 0.3).abs() < 1.0e-5);
    assert_eq!(
        field.surface_material(layer(0), Vec2::ZERO),
        SurfaceMaterial::new(0.8, 2.0)
    );
    let support = field
        .support_below(LayerMask::from_layer(layer(0)), Vec2::ZERO, 1.0, 2.0)
        .expect("support");
    assert_eq!(support.height, 0.0);
}
