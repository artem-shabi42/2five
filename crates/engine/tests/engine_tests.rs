use bevy::prelude::*;
use collision::{LayerFilter, LayerId};
use engine::{
    ApplyImpulse, BodyRef, EnginePlugin, EngineStats, Explode, HeightMap, MoveIntent, PhysicsBody,
    SpawnBody, SpawnPrism, StableId, TeleportBody, TransitionLayer,
};
use glam::Vec2;
use height::{add_stairs_transition, HeightField, HeightLayer, VerticalInterval};

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(EnginePlugin::default());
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

fn body_count(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut query = world.query::<&PhysicsBody>();
    query.iter(world).count()
}

fn spawn_wall(app: &mut App, x: f32, layer: u32) {
    let prism = SpawnPrism::from_rect(
        Vec2::new(x, 0.0),
        Vec2::new(0.5, 5.0),
        VerticalInterval::new(0.0, 3.0),
        LayerId::new(layer),
    );
    app.world_mut().write_message(prism);
}

#[test]
fn headless_layers_filter_movement_and_explosions() {
    let mut app = new_app();
    spawn_wall(&mut app, 2.0, 0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 0.0), 0.4, 1.8, 1.0, LayerId::new(0))
            .with_velocity(Vec2::new(10.0, 0.0)),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 0.0), 0.4, 1.8, 1.0, LayerId::new(1))
            .with_velocity(Vec2::new(10.0, 0.0)),
    );
    step(&mut app, 30);
    assert_eq!(body_count(&mut app), 2);
    let layer0 = body_by_id(&mut app, 1);
    let layer1 = body_by_id(&mut app, 2);
    assert!(layer0.position.x < 1.2, "layer 0 body stopped at wall");
    assert!(layer1.position.x > 4.0, "layer 1 body ignored layer 0 wall");
    assert!(layer1.velocity.x > 9.0);

    // Explosion on layer 0 must not touch the layer 1 body.
    let before_layer1 = body_by_id(&mut app, 2);
    app.world_mut().write_message(Explode::new(
        Vec2::new(0.0, 0.0),
        6.0,
        12.0,
        LayerId::new(0),
        VerticalInterval::new(0.0, 2.0),
    ));
    step(&mut app, 1);
    let layer1_after = body_by_id(&mut app, 2);
    assert!((layer1_after.velocity - before_layer1.velocity).length() < 1.0e-5);

    // Spawn a fresh layer-0 body and explode it; it must react.
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::new(0.5, 1.0),
        0.4,
        1.8,
        1.0,
        LayerId::new(0),
    ));
    step(&mut app, 1);
    let layer0_before = body_by_id(&mut app, 3);
    app.world_mut().write_message(Explode::new(
        Vec2::new(0.0, 1.0),
        4.0,
        8.0,
        LayerId::new(0),
        VerticalInterval::new(0.0, 2.0),
    ));
    step(&mut app, 1);
    let layer0_after = body_by_id(&mut app, 3);
    assert!((layer0_after.velocity - layer0_before.velocity).length() > 1.0);
}

#[test]
fn overlapping_bodies_on_different_layers_never_separate() {
    let mut app = new_app();
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::ZERO,
        0.5,
        1.8,
        1.0,
        LayerId::new(0),
    ));
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::new(0.05, 0.0),
        0.5,
        1.8,
        1.0,
        LayerId::new(1),
    ));
    step(&mut app, 5);
    let a = body_by_id(&mut app, 1);
    let b = body_by_id(&mut app, 2);
    assert!((a.position - Vec2::ZERO).length() < 1.0e-6);
    assert!((b.position - Vec2::new(0.05, 0.0)).length() < 1.0e-6);
}

#[test]
fn stairs_command_and_teleport_transition_layers() {
    let mut app = new_app();
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId::new(0), 0.0));
    field.add_layer(HeightLayer::new(LayerId::new(1), 2.0));
    add_stairs_transition(
        &mut field,
        LayerId::new(0),
        LayerId::new(1),
        Vec2::new(0.0, 0.0),
        Vec2::new(5.0, 0.0),
        2.0,
        0.0,
        2.0,
        5,
        10,
    );
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    app.world_mut().write_message(SpawnBody::kinematic(
        Vec2::new(-0.5, 0.0),
        0.4,
        1.7,
        LayerId::new(0),
    ));
    step(&mut app, 1);
    {
        let world = app.world_mut();
        let mut query = world.query::<(&StableId, &mut MoveIntent)>();
        let (_, mut intent) = query
            .iter_mut(world)
            .find(|(stable, _)| stable.0 == 1)
            .expect("player intent exists");
        intent.direction = Vec2::X;
        intent.speed = 5.0;
    }
    let mut moved = false;
    for _ in 0..240 {
        step(&mut app, 1);
        let body = body_by_id(&mut app, 1);
        if body.layer == LayerId::new(1) && body.foot_y > 1.5 {
            moved = true;
            break;
        }
    }
    assert!(moved, "body climbed stairs and transitioned to layer 1");

    {
        let world = app.world_mut();
        let mut query = world.query::<(&StableId, &mut MoveIntent)>();
        let (_, mut intent) = query
            .iter_mut(world)
            .find(|(stable, _)| stable.0 == 1)
            .expect("player intent exists");
        intent.direction = Vec2::ZERO;
        intent.speed = 0.0;
    }

    // Teleport helper and explicit layer transition work through messages.
    app.world_mut().write_message(TeleportBody {
        body: BodyRef::StableId(1),
        position: Vec2::new(6.0, 0.0),
        foot_y: Some(2.0),
        clear_velocity: true,
    });
    step(&mut app, 1);
    let teleported = body_by_id(&mut app, 1);
    assert!((teleported.position.x - 6.0).abs() < 1.0e-5);
    app.world_mut().write_message(TransitionLayer {
        body: BodyRef::StableId(1),
        target_layer: LayerId::new(0),
        position: Some(Vec2::new(-1.0, 0.0)),
        foot_y: Some(0.0),
        clear_velocity: true,
    });
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert_eq!(body.layer, LayerId::new(0));
    assert!((body.foot_y).abs() < 1.0e-5);
}

#[test]
fn impulse_command_changes_velocity_by_inverse_mass() {
    let mut app = new_app();
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::ZERO,
        0.4,
        1.8,
        2.0,
        LayerId::new(0),
    ));
    step(&mut app, 1);
    app.world_mut().write_message(ApplyImpulse {
        body: BodyRef::StableId(1),
        impulse: Vec2::new(6.0, 0.0),
    });
    step(&mut app, 1);
    let body = body_by_id(&mut app, 1);
    assert!((body.velocity.x - 3.0).abs() < 1.0e-4);
}

fn deterministic_scenario() -> App {
    let mut app = new_app();
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(LayerId::new(0), 0.0));
    field.add_layer(HeightLayer::new(LayerId::new(1), 2.0));
    app.world_mut().resource_mut::<HeightMap>().0 = field;
    spawn_wall(&mut app, 4.0, 0);
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.0, 0.0), 0.45, 1.8, 1.0, LayerId::new(0))
            .with_velocity(Vec2::new(2.0, 0.4))
            .with_damping(0.2),
    );
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(0.2, 0.1), 0.45, 1.8, 1.0, LayerId::new(0))
            .with_velocity(Vec2::new(-1.0, 0.2)),
    );
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::new(1.0, -1.0),
        0.4,
        1.8,
        1.0,
        LayerId::new(1),
    ));
    step(&mut app, 25);
    app.world_mut().write_message(Explode::new(
        Vec2::new(1.0, -1.0),
        5.0,
        9.0,
        LayerId::new(0),
        VerticalInterval::new(0.0, 2.0),
    ));
    step(&mut app, 75);
    app
}

#[test]
fn deterministic_fixed_tick_simulation_repeats_bitwise() {
    let mut app_a = deterministic_scenario();
    let mut app_b = deterministic_scenario();
    let stats_a = app_a.world().resource::<EngineStats>().clone();
    let stats_b = app_b.world().resource::<EngineStats>().clone();
    assert_eq!(stats_a.fixed_ticks, 100);
    assert_eq!(stats_a, stats_b);
    for id in 1..=3 {
        let a = body_by_id(&mut app_a, id);
        let b = body_by_id(&mut app_b, id);
        assert_eq!(a.position, b.position);
        assert_eq!(a.velocity, b.velocity);
        assert_eq!(a.layer, b.layer);
        assert_eq!(a.foot_y, b.foot_y);
    }
    assert_eq!(
        LayerFilter::same_layer(LayerId::new(0)).layer,
        LayerId::new(0)
    );
}
