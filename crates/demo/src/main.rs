//! Bevy 2.5D top-down demo application for the 2five engine.

mod height_policy;
mod input;
mod scenario;
mod smoke;
mod visuals;

use bevy::prelude::*;
use engine::{EnginePlugin, HeightMap, PhysicsSet, PhysicsSettings, SpawnBody, SpawnPrism};

fn main() -> AppExit {
    if std::env::args().any(|arg| arg == "--smoke") {
        return smoke::run_smoke();
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "2five — 2.5D top-down physics demo".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EnginePlugin::default())
        .insert_resource(PhysicsSettings {
            step_up: height_policy::DemoHeightRules::default().step_up,
            ..default()
        })
        .init_resource::<height_policy::DemoHeightRules>()
        .init_resource::<height_policy::DemoStats>()
        .add_systems(Startup, (setup_scenario, visuals::spawn_scene))
        .add_systems(
            Update,
            (
                input::demo_input,
                visuals::spawn_prism_visuals,
                visuals::attach_body_visuals,
                visuals::sync_body_visuals,
            ),
        )
        .add_systems(
            FixedUpdate,
            height_policy::demo_height_system
                .after(PhysicsSet::Overlap)
                .before(PhysicsSet::Finalize),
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
        "2five demo ready: {} — WASD move, Space explosion, Q multi-layer strike, E impulse, R reset",
        visuals::scene_summary()
    );
}
