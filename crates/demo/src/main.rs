//! Bevy demo application for the 2five engine.

mod input;
mod scenario;
mod smoke;
mod visuals;

use bevy::prelude::*;
use engine::{EnginePlugin, HeightMap, SpawnBody, SpawnPrism};

fn main() -> AppExit {
    if std::env::args().any(|arg| arg == "--smoke") {
        return smoke::run_smoke();
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "2five — 2.5D collision/physics demo".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EnginePlugin::default())
        .add_systems(
            Startup,
            (setup_scenario, visuals::spawn_decor, setup_camera),
        )
        .add_systems(
            Update,
            (
                input::demo_input,
                visuals::attach_body_visuals,
                visuals::sync_body_visuals,
                visuals::spawn_prism_visuals,
            ),
        )
        .run()
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
    logging::info!("2five demo controls: WASD move, Space explosion, E impulse, R reset");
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
    logging::info!("2five demo scenario ready");
}
