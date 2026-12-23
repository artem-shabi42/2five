use bevy::prelude::*;
use collision::{LayerId, LayerMask, Rect};
use engine::{
    EnginePlugin, Gravity, HeightMap, PhysicsBody, PhysicsSettings, SpawnBody, StableId,
    SurfaceState,
};
use glam::Vec2;
use height::{AreaShape, HeightArea, HeightField, HeightLayer, SurfaceMaterial, VerticalInterval};

fn new_app(settings: PhysicsSettings) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(EnginePlugin::default());
    app.insert_resource(settings);
    app.finish();
    app.cleanup();
    app
}

fn step(app: &mut App, ticks: usize) {
    for _ in 0..ticks {
        app.world_mut().run_schedule(FixedUpdate);
    }
}

fn body_by_id(app: &mut App, id: u64) -> PhysicsBody {
    let world = app.world_mut();
    let mut query = world.query::<(&StableId, &PhysicsBody)>();
    query
        .iter(world)
        .find(|(stable, _)| stable.0 == id)
        .map(|(_, body)| body.clone())
        .expect("body exists")
}

fn surface_by_id(app: &mut App, id: u64) -> SurfaceState {
    let world = app.world_mut();
    let mut query = world.query::<(&StableId, &SurfaceState)>();
    query
        .iter(world)
        .find(|(stable, _)| stable.0 == id)
        .map(|(_, state)| state.clone())
        .expect("surface exists")
}

fn has_gravity(app: &mut App, id: u64) -> bool {
    let world = app.world_mut();
    let mut query = world.query::<(&StableId, Option<&Gravity>)>();
    query
        .iter(world)
        .find(|(stable, _)| stable.0 == id)
        .map(|(_, gravity)| gravity.is_some())
        .expect("body exists")
}

fn settings_2m() -> PhysicsSettings {
    PhysicsSettings {
        layer_height: 2.0,
        layer_count: 2,
        gravity: 20.0,
        ..default()
    }
}

fn flat_material_field(material: SurfaceMaterial) -> HeightField {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0).with_material(material));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(100.0))),
            LayerId(0),
            0.0,
            0,
        )
        .with_material(material),
    );
    field
}

#[test]
fn gravity_falls_in_vacuum_independently_of_mass_and_lands() {
    let mut app = new_app(settings_2m());
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 0.0), 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity(),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(1.0, 0.0), 0.4, 1.5, 10.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity(),
    );
    // Without Gravity the body must stay airborne.
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(2.0, 0.0), 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false),
    );
    step(&mut app, 1);
    assert!(has_gravity(&mut app, 1));
    assert!(!has_gravity(&mut app, 3));
    let one_tick = body_by_id(&mut app, 1);
    let dt = 1.0 / 60.0;
    let expected_vy = -20.0 * dt;
    assert!((one_tick.vertical_velocity - expected_vy).abs() < 1.0e-4);
    assert!((one_tick.foot_y - (4.0 + expected_vy * dt)).abs() < 1.0e-4);

    step(&mut app, 120);
    let light = body_by_id(&mut app, 1);
    let heavy = body_by_id(&mut app, 2);
    let hovering = body_by_id(&mut app, 3);
    assert!(light.grounded);
    assert!(heavy.grounded);
    assert!((light.foot_y - 0.0).abs() < 1.0e-4);
    assert!((heavy.foot_y - 0.0).abs() < 1.0e-4);
    assert_eq!(light.vertical_velocity, 0.0);
    assert_eq!(heavy.vertical_velocity, 0.0);
    assert!(hovering.foot_y > 3.9);
    assert!(!hovering.grounded);
    assert_eq!(light.layer, LayerId(0));
    assert_eq!(surface_by_id(&mut app, 1).collision_y, 0.0);
}

#[test]
fn friction_stops_bodies_and_is_independent_of_mass() {
    let mut app = new_app(settings_2m());
    app.world_mut().resource_mut::<HeightMap>().0 =
        flat_material_field(SurfaceMaterial::new(1.0, 0.0));
    for (id_mass, x) in [(1.0, 0.0), (8.0, 2.0)] {
        app.world_mut().write_message(
            SpawnBody::dynamic(Vec2::new(x, 0.0), 0.4, 1.5, id_mass, LayerId(0))
                .with_foot_y(0.0)
                .with_grounded(false)
                .with_gravity()
                .with_velocity(Vec2::new(4.0, 0.0)),
        );
    }
    // Even without Gravity marker, a grounded body with support is
    // surface-bound and receives friction.
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(4.0, 0.0), 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true)
            .with_velocity(Vec2::new(4.0, 0.0)),
    );
    step(&mut app, 120);
    let light = body_by_id(&mut app, 1);
    let heavy = body_by_id(&mut app, 2);
    assert_eq!(light.velocity, Vec2::ZERO);
    assert_eq!(heavy.velocity, Vec2::ZERO);
    assert!(
        (light.position.x + 2.0 - heavy.position.x).abs() < 1.0e-3,
        "light={:?} heavy={:?}",
        light.position,
        heavy.position
    );
    let surface_bound = body_by_id(&mut app, 3);
    assert_eq!(surface_bound.velocity, Vec2::ZERO);
    assert!(surface_bound.grounded);
}

#[test]
fn viscosity_slows_lightly_more_and_only_when_grounded() {
    let mut app = new_app(settings_2m());
    app.world_mut().resource_mut::<HeightMap>().0 =
        flat_material_field(SurfaceMaterial::new(0.0, 2.0));
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 0.0), 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(false)
            .with_gravity()
            .with_velocity(Vec2::new(6.0, 0.0)),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 2.0), 0.4, 1.5, 8.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(false)
            .with_gravity()
            .with_velocity(Vec2::new(6.0, 0.0)),
    );
    // Airborne body in the same medium must not be slowed by surface viscosity.
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 4.0), 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity()
            .with_velocity(Vec2::new(6.0, 0.0)),
    );
    step(&mut app, 10);
    let light = body_by_id(&mut app, 1);
    let heavy = body_by_id(&mut app, 2);
    let air = body_by_id(&mut app, 3);
    assert!(light.velocity.x < heavy.velocity.x);
    assert!(light.velocity.x < 6.0);
    assert!(heavy.velocity.x < 6.0);
    assert!(
        (air.velocity.x - 6.0).abs() < 1.0e-4,
        "air velocity {:?}",
        air.velocity
    );
}

#[test]
fn visual_only_bump_changes_model_height_not_collider_or_layers() {
    let mut app = new_app(settings_2m());
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(10.0))),
            LayerId(0),
            0.0,
            1,
        )
        .with_material(SurfaceMaterial::new(1.0, 0.0)),
    );
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(1.0))),
            LayerId(0),
            0.3,
            5,
        )
        .with_material(SurfaceMaterial::new(0.0, 100.0))
        .visual_only(),
    );
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(false)
            .with_gravity()
            .with_velocity(Vec2::new(2.0, 0.0)),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    let surface = surface_by_id(&mut app, 1);
    assert_eq!(body.foot_y, 0.0);
    assert!(body.grounded);
    assert_eq!(surface.collision_y, 0.0);
    assert!((surface.visual_y - 0.3).abs() < 1.0e-4);
    assert_eq!(surface.material.friction, 1.0);
    assert_eq!(surface.material.viscosity, 0.0);
}

#[test]
fn collider_height_derives_multi_layer_membership_on_a_step() {
    let mut app = new_app(settings_2m());
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::new(0.0, 0.0), Vec2::new(5.0, 5.0))),
        LayerId(0),
        0.5,
        1,
    ));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.6, 1.0, LayerId(0))
            .with_foot_y(0.5)
            .with_grounded(false)
            .with_gravity(),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    let surface = surface_by_id(&mut app, 1);
    let both = LayerMask::from_layer(LayerId(0)).union(LayerMask::from_layer(LayerId(1)));
    assert_eq!(body.foot_y, 0.5);
    assert_eq!(body.layers, both);
    assert_eq!(surface.layers, both);

    // A collider fully inside the upper band belongs only to layer 1.
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(2.0, 0.0), 0.4, 1.5, 1.0, LayerId(1))
            .with_foot_y(2.2)
            .with_grounded(false),
    );
    step(&mut app, 1);
    let upper = body_by_id(&mut app, 2);
    assert_eq!(upper.layers, LayerMask::from_layer(LayerId(1)));
    assert_eq!(upper.layer, LayerId(1));
    // Sanity: interval overlap for the step body is [0.5, 2.0).
    let _ = VerticalInterval::new(0.5, 2.0);
}
