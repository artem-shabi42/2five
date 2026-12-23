//! Testbench binary for the 2five engine (not part of the engine API).

mod input;
mod scenario;
mod smoke;
mod visuals;

use bevy::prelude::*;
use engine::{EnginePlugin, HeightMap, PhysicsSet, PhysicsSettings, SpawnBody, SpawnPrism};

fn testbench_settings() -> PhysicsSettings {
    PhysicsSettings {
        step_up: 0.5,
        step_down: 0.5,
        gravity: 20.0,
        layer_height: 2.0,
        layer_count: 2,
        ..default()
    }
}

fn main() -> AppExit {
    if std::env::args().any(|arg| arg == "--smoke") {
        return smoke::run_smoke();
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "2five — engine testbench".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EnginePlugin::default())
        .insert_resource(testbench_settings())
        .add_systems(Startup, (setup_scenario, visuals::spawn_scene))
        .add_systems(
            Update,
            (
                visuals::spawn_prism_visuals,
                visuals::attach_body_visuals,
                visuals::sync_body_visuals,
            ),
        )
        .add_systems(
            FixedUpdate,
            input::testbench_input.in_set(PhysicsSet::Input),
        )
        .run()
}

fn setup_scenario(
    mut height: ResMut<HeightMap>,
    mut bodies: MessageWriter<SpawnBody>,
    mut prisms: MessageWriter<SpawnPrism>,
) {
    height.0 = scenario::build_field();
    for request in scenario::body_requests() {
        bodies.write(request);
    }
    for request in scenario::prism_requests() {
        prisms.write(request);
    }
    logging::info!(
        "2five testbench ready: {} — WASD move, Space explosion, Q multi-layer strike, E impulse, R reset",
        visuals::scene_summary()
    );
}
