use bevy::prelude::*;
use collision::{LayerId, LayerMask, Rect};
use engine::{
    EnginePlugin, HeightMap, PhysicsBody, PhysicsSettings, SpawnBody, StableId, SurfaceState,
};
use glam::Vec2;
use height::{AreaShape, HeightArea, HeightField, HeightLayer, SurfaceMaterial};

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

#[test]
fn support_does_not_snap_layer_zero_body_to_layer_one_surface() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 2.0,
        layer_count: 8,
        step_up: 0.5,
        gravity: 0.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_layer(HeightLayer::new(LayerId(1), 0.0));
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(10.0))),
            LayerId(1),
            0.3,
            1,
        )
        .with_material(SurfaceMaterial::ice()),
    );
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.0, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    let surface = surface_by_id(&mut app, 1);
    assert_eq!(body.foot_y, 0.0);
    assert_eq!(body.layer, LayerId(0));
    assert_eq!(body.layers, LayerMask::from_layer(LayerId(0)));
    assert_eq!(surface.layer, LayerId(0));
    assert!(body.grounded);
}

#[test]
fn gravity_does_not_land_layer_zero_body_on_unrelated_layer_surface() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 10.0,
        layer_count: 8,
        gravity: 20.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_layer(HeightLayer::new(LayerId(1), 0.0));
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(10.0))),
        LayerId(1),
        1.5,
        1,
    ));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity(),
    );
    step(&mut app, 120);
    let body = body_by_id(&mut app, 1);
    assert!(body.grounded);
    assert_eq!(body.foot_y, 0.0);
    assert_eq!(body.layer, LayerId(0));
    assert_eq!(body.layers, LayerMask::from_layer(LayerId(0)));
    assert_eq!(surface_by_id(&mut app, 1).layer, LayerId(0));
}

#[test]
fn empty_mask_matches_no_support() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 2.0,
        layer_count: 8,
        gravity: 0.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true)
            .with_mask(LayerMask::EMPTY),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert!(!body.grounded);
    assert!(!surface_by_id(&mut app, 1).grounded);
}

#[test]
fn empty_mask_gravity_falls_through_all_layers() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 10.0,
        layer_count: 8,
        gravity: 20.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_mask(LayerMask::EMPTY)
            .with_gravity(),
    );
    step(&mut app, 120);
    let body = body_by_id(&mut app, 1);
    assert!(!body.grounded);
    assert!(body.foot_y < -1.0, "foot_y={}", body.foot_y);
}

#[test]
fn empty_membership_matches_no_support() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 2.0,
        layer_count: 8,
        gravity: 0.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.5, 1.0, LayerId(0))
            .with_foot_y(0.0)
            .with_grounded(true)
            .with_layers(LayerMask::EMPTY),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert_eq!(body.layers, LayerMask::EMPTY);
    assert!(!body.grounded);
}

#[test]
fn collider_on_band_boundary_can_be_supported_by_lower_layer_surface() {
    let mut app = new_app(PhysicsSettings {
        layer_height: 2.0,
        layer_count: 8,
        gravity: 20.0,
        ..default()
    });
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId(0), 0.0));
    field.add_layer(HeightLayer::new(LayerId(1), 0.0));
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::ZERO, Vec2::splat(10.0))),
        LayerId(0),
        2.0,
        2,
    ));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.0, 1.0, LayerId(1))
            .with_foot_y(2.0)
            .with_grounded(true),
    );
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert!(body.grounded);
    assert_eq!(body.foot_y, 2.0);
    assert_eq!(body.layer, LayerId(0));
    assert!(body.layers.contains(LayerId(0)));
    assert!(body.layers.contains(LayerId(1)));
}
