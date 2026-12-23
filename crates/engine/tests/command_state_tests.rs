use bevy::prelude::*;
use collision::{LayerId, LayerMask, Rect};
use engine::{
    BodyRef, EnginePlugin, HeightMap, MoveBody, PhysicsBody, PhysicsSettings, SpawnBody,
    SpawnPrism, StableId, SurfaceState, TransitionLayer,
};
use glam::Vec2;
use height::{AreaShape, HeightArea, HeightField, HeightLayer, SurfaceMaterial, VerticalInterval};

fn new_app(layer_height: f32, gravity: f32) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(EnginePlugin::default());
    app.insert_resource(PhysicsSettings {
        layer_height,
        layer_count: 8,
        gravity,
        ..default()
    });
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

fn both_0_1() -> LayerMask {
    LayerMask::from_layer(LayerId(0)).union(LayerMask::from_layer(LayerId(1)))
}

#[test]
fn spawn_keeps_primary_layer_inside_membership() {
    let mut app = new_app(2.0, 0.0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 3.0, 1.0, LayerId(3))
            .with_foot_y(0.0)
            .with_grounded(false),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(2.0, 0.0), 0.4, 1.8, 1.0, LayerId(3))
            .with_foot_y(0.0)
            .with_grounded(false)
            .with_layers(both_0_1()),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(4.0, 0.0), 0.4, 1.8, 1.0, LayerId(1))
            .with_foot_y(0.0)
            .with_grounded(false)
            .with_layers(both_0_1()),
    );
    step(&mut app, 1);

    let derived = body_by_id(&mut app, 1);
    assert_eq!(derived.layers, both_0_1());
    assert_eq!(derived.layer, LayerId(0));
    assert_eq!(derived.layers_override, None);
    assert_eq!(derived.filter().layer, derived.layer);
    assert_eq!(derived.filter().layers, derived.layers);
    let derived_state = surface_by_id(&mut app, 1);
    assert_eq!(derived_state.layer, derived.layer);
    assert_eq!(derived_state.layers, derived.layers);

    let override_missing = body_by_id(&mut app, 2);
    assert_eq!(override_missing.layers, both_0_1());
    assert_eq!(override_missing.layer, LayerId(0));
    assert_eq!(override_missing.layers_override, Some(both_0_1()));
    assert_eq!(override_missing.filter().layer, override_missing.layer);

    let override_present = body_by_id(&mut app, 3);
    assert_eq!(override_present.layers, both_0_1());
    assert_eq!(override_present.layer, LayerId(1));
    assert_eq!(override_present.layers_override, Some(both_0_1()));
    assert_eq!(override_present.filter().layer, override_present.layer);
}

#[test]
fn transition_clears_multi_layer_override_and_refreshes_before_movement() {
    let mut app = new_app(2.0, 0.0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.8, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_layers(both_0_1())
            .with_velocity(Vec2::new(60.0, 0.0)),
    );
    app.world_mut().write_message(SpawnPrism::from_rect(
        Vec2::new(1.0, 0.0),
        Vec2::new(0.25, 5.0),
        VerticalInterval::new(4.0, 6.0),
        LayerId(2),
    ));
    step(&mut app, 1);

    app.world_mut().write_message(TransitionLayer {
        body: BodyRef::StableId(1),
        target_layer: LayerId(2),
        position: Some(Vec2::ZERO),
        foot_y: Some(4.0),
        clear_velocity: false,
    });
    step(&mut app, 1);

    let body = body_by_id(&mut app, 1);
    assert!(
        body.position.x < 0.5,
        "transition membership was stale during movement: x={}",
        body.position.x
    );
    assert_eq!(body.layer, LayerId(2));
    assert_eq!(body.layers, LayerMask::from_layer(LayerId(2)));
    assert_eq!(body.layers_override, None);
    let state = surface_by_id(&mut app, 1);
    assert_eq!(state.layer, body.layer);
    assert_eq!(state.layers, body.layers);
}

#[test]
fn move_refreshes_membership_before_movement() {
    let mut app = new_app(2.0, 0.0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.8, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(60.0, 0.0)),
    );
    app.world_mut().write_message(SpawnPrism::from_rect(
        Vec2::new(1.0, 0.0),
        Vec2::new(0.25, 5.0),
        VerticalInterval::new(4.0, 6.0),
        LayerId(2),
    ));
    step(&mut app, 1);

    app.world_mut().write_message(MoveBody {
        body: BodyRef::StableId(1),
        position: Vec2::ZERO,
        foot_y: Some(4.0),
        clear_velocity: false,
    });
    step(&mut app, 1);

    let body = body_by_id(&mut app, 1);
    assert!(
        body.position.x < 0.5,
        "move membership was stale during movement: x={}",
        body.position.x
    );
    assert_eq!(body.layer, LayerId(2));
    assert_eq!(body.layers, LayerMask::from_layer(LayerId(2)));
    let state = surface_by_id(&mut app, 1);
    assert_eq!(state.layer, body.layer);
    assert_eq!(state.layers, body.layers);
}

#[test]
fn move_keeps_primary_layer_membership_for_same_tick_movement() {
    let mut app = new_app(2.0, 0.0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.8, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(60.0, 0.0)),
    );
    app.world_mut().write_message(SpawnPrism::from_rect(
        Vec2::new(1.0, 0.0),
        Vec2::new(0.25, 5.0),
        VerticalInterval::new(4.0, 6.0),
        LayerId(0),
    ));
    step(&mut app, 1);

    app.world_mut().write_message(MoveBody {
        body: BodyRef::StableId(1),
        position: Vec2::ZERO,
        foot_y: Some(4.0),
        clear_velocity: false,
    });
    step(&mut app, 1);

    let body = body_by_id(&mut app, 1);
    assert!(
        body.position.x < 0.5,
        "MoveBody dropped its primary layer before movement: x={}",
        body.position.x
    );
}

#[test]
fn move_updates_surface_material_before_surface_forces() {
    let mut app = new_app(2.0, 20.0);
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(100.0))),
            LayerId(0),
            0.0,
            1,
        )
        .with_material(SurfaceMaterial::new(1.0, 0.0)),
    );
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::new(5.0, 0.0), Vec2::splat(1.0))),
            LayerId(0),
            0.0,
            10,
        )
        .with_material(SurfaceMaterial::frictionless()),
    );
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true)
            .with_velocity(Vec2::new(10.0, 0.0)),
    );
    step(&mut app, 1);
    let after_ground = body_by_id(&mut app, 1).velocity.x;
    assert!(after_ground < 10.0, "ground friction must act");

    app.world_mut().write_message(MoveBody {
        body: BodyRef::StableId(1),
        position: Vec2::new(5.0, 0.0),
        foot_y: Some(0.0),
        clear_velocity: false,
    });
    step(&mut app, 1);
    let after_ice = body_by_id(&mut app, 1).velocity.x;
    assert!(
        (after_ice - after_ground).abs() < 1.0e-5,
        "same-tick surface forces used stale material: before={after_ground} after={after_ice}"
    );
}

#[test]
fn transition_default_height_clamps_to_target_band() {
    let mut app = new_app(2.0, 0.0);
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(SpawnBody::kinematic(
        Vec2::new(-0.5, 0.0),
        0.4,
        1.5,
        LayerId(0),
    ));
    step(&mut app, 1);

    app.world_mut().write_message(TransitionLayer {
        body: BodyRef::StableId(1),
        target_layer: LayerId(1),
        position: Some(Vec2::new(3.0, 0.0)),
        foot_y: None,
        clear_velocity: true,
    });
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert_eq!(body.layer, LayerId(1));
    assert!((body.foot_y - 2.0).abs() < 1.0e-5);
    assert!(body.layers.contains(LayerId(1)));
}

#[test]
fn spawn_clamps_negative_damping() {
    let request = SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0)).with_damping(-2.0);
    assert_eq!(request.damping, 0.0);

    let mut app = new_app(2.0, 0.0);
    let mut raw = SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0));
    raw.damping = -5.0;
    app.world_mut().write_message(raw);
    step(&mut app, 1);
    assert_eq!(body_by_id(&mut app, 1).damping, 0.0);
}

#[test]
fn spawn_initializes_surface_material_from_height_map() {
    let mut app = new_app(2.0, 20.0);
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(10.0))),
            LayerId(0),
            0.0,
            1,
        )
        .with_material(SurfaceMaterial::frictionless()),
    );
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true)
            .with_velocity(Vec2::new(10.0, 0.0)),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert!(
        (body.velocity.x - 10.0).abs() < 1.0e-4,
        "first tick used default material: velocity={:?}",
        body.velocity
    );
    assert_eq!(surface_by_id(&mut app, 1).material.friction, 0.0);
}
