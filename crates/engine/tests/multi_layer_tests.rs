use bevy::prelude::*;
use collision::{LayerId, LayerMask};
use engine::{
    EnginePlugin, Explode, PhysicsBody, PhysicsSettings, SpawnBody, SpawnPrism, StableId,
};
use glam::Vec2;
use height::VerticalInterval;

fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(EnginePlugin::default());
    app.insert_resource(PhysicsSettings {
        layer_height: 2.0,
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

fn both_0_1() -> LayerMask {
    LayerMask::from_layer(LayerId::new(0)).union(LayerMask::from_layer(LayerId::new(1)))
}

#[test]
fn multi_layer_explosion_hits_bodies_on_several_layers() {
    let mut app = new_app();
    for (layer, foot_y) in [(0, 0.0), (1, 2.0), (2, 4.0)] {
        app.world_mut().write_message(
            SpawnBody::dynamic(Vec2::new(1.0, 0.0), 0.4, 1.8, 1.0, LayerId::new(layer))
                .with_foot_y(foot_y),
        );
    }
    step(&mut app, 1);
    app.world_mut().write_message(Explode::multi_layer(
        Vec2::ZERO,
        5.0,
        10.0,
        both_0_1(),
        VerticalInterval::new(0.0, 4.0),
    ));
    step(&mut app, 1);
    assert!(body_by_id(&mut app, 1).velocity.length() > 0.1);
    assert!(body_by_id(&mut app, 2).velocity.length() > 0.1);
    assert!(body_by_id(&mut app, 3).velocity.length() < 1.0e-5);
}

#[test]
fn multi_layer_prism_blocks_bodies_on_each_covered_layer() {
    let mut app = new_app();
    app.world_mut().write_message(
        SpawnPrism::from_rect(
            Vec2::new(2.0, 0.0),
            Vec2::new(0.25, 5.0),
            VerticalInterval::new(0.0, 4.0),
            LayerId::new(0),
        )
        .with_layers(both_0_1()),
    );
    for layer in 0..=2 {
        app.world_mut().write_message(
            SpawnBody::dynamic(Vec2::ZERO, 0.4, 1.8, 1.0, LayerId::new(layer))
                .with_foot_y(2.0 * layer as f32)
                .with_velocity(Vec2::new(10.0, 0.0)),
        );
    }
    step(&mut app, 30);
    assert!(body_by_id(&mut app, 1).position.x < 1.6);
    assert!(body_by_id(&mut app, 2).position.x < 1.6);
    assert!(body_by_id(&mut app, 3).position.x > 4.0);
}

#[test]
fn multi_layer_body_collider_hits_both_layers() {
    let mut app = new_app();
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(1.0, 0.0), 0.5, 3.0, 1.0, LayerId::new(3))
            .with_foot_y(0.0)
            .with_layers(both_0_1()),
    );
    app.world_mut().write_message(SpawnBody::dynamic(
        Vec2::new(1.1, 0.0),
        0.5,
        1.8,
        1.0,
        LayerId::new(0),
    ));
    app.world_mut().write_message(
        SpawnBody::dynamic(Vec2::new(1.1, 0.0), 0.5, 1.8, 1.0, LayerId::new(1)).with_foot_y(2.0),
    );
    step(&mut app, 3);
    let multi = body_by_id(&mut app, 1);
    let a = body_by_id(&mut app, 2);
    let b = body_by_id(&mut app, 3);
    assert!(multi.position.distance(a.position) >= 0.99);
    assert!(multi.position.distance(b.position) >= 0.99);
}
