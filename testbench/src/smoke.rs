//! Headless smoke run for the engine testbench scenario.

use crate::scenario;
use bevy::app::AppExit;
use bevy::prelude::*;
use collision::LayerId;
use engine::{
    ApplyImpulse, BodyRef, EnginePlugin, EngineStats, Explode, HeightMap, PhysicsBody, PhysicsSet,
    PhysicsSettings, StableId, SurfaceState,
};
use glam::Vec2;
use height::VerticalInterval;

const TOTAL_TICKS: usize = 460;

fn body_by_id(world: &mut World, id: u64) -> PhysicsBody {
    let mut query = world.query::<(&StableId, &PhysicsBody)>();
    query
        .iter(world)
        .find(|(stable, _)| stable.0 == id)
        .map(|(_, body)| body.clone())
        .expect("body exists")
}

fn surface_by_id(world: &mut World, id: u64) -> SurfaceState {
    let mut query = world.query::<(&StableId, &SurfaceState)>();
    query
        .iter(world)
        .find(|(stable, _)| stable.0 == id)
        .map(|(_, state)| state.clone())
        .expect("surface exists")
}

fn smoke_script(
    mut tick: Local<u64>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
    mut bodies: Query<(Entity, &StableId, &mut PhysicsBody)>,
    mut impulses: MessageWriter<ApplyImpulse>,
    mut explosions: MessageWriter<Explode>,
) {
    let current = *tick;
    *tick += 1;
    let tuning = scenario::tuning();
    let dt = time
        .timestep()
        .as_secs_f32()
        .clamp(0.0, settings.max_timestep.max(0.0));

    if current == 30 {
        impulses.write(ApplyImpulse {
            body: BodyRef::StableId(2),
            impulse: Vec2::new(2.0, 0.0),
        });
    }
    if current == 100 {
        explosions.write(Explode::new(
            Vec2::new(0.0, -3.0),
            tuning.explosion_radius,
            tuning.explosion_strength,
            LayerId::new(scenario::GROUND),
            VerticalInterval::new(0.0, 1.9),
        ));
    }

    let mut snapshots: Vec<(Entity, u64, PhysicsBody)> = bodies
        .iter_mut()
        .map(|(entity, id, body)| (entity, id.0, body.clone()))
        .collect();
    snapshots.sort_by_key(|(_, id, _)| *id);
    let Some((player_entity, _, player)) = snapshots
        .iter()
        .find(|(_, id, _)| *id == scenario::PLAYER_ID)
        .cloned()
    else {
        return;
    };

    let desired = if current >= 250 {
        let done = player.layer == LayerId::new(scenario::GROUND) && player.position.x <= -3.0;
        if done {
            Vec2::ZERO
        } else {
            Vec2::NEG_X * tuning.player_speed
        }
    } else {
        let stop = player.layer == LayerId::new(scenario::UPPER) && player.position.x >= 4.2;
        if stop {
            Vec2::ZERO
        } else {
            Vec2::X * tuning.player_speed
        }
    };
    let mut player = player;
    let delta = desired - player.velocity;
    player.velocity += delta.clamp_length_max(tuning.player_accel * dt);
    if let Ok((_, _, mut component)) = bodies.get_mut(player_entity) {
        component.velocity = player.velocity;
    }
}

fn build_smoke_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(EnginePlugin::default());
    app.insert_resource(crate::testbench_settings());
    app.add_systems(FixedUpdate, smoke_script.in_set(PhysicsSet::Input));
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    world.resource_mut::<HeightMap>().0 = scenario::build_field();
    for request in scenario::body_requests() {
        world.write_message(request);
    }
    for request in scenario::prism_requests() {
        world.write_message(request);
    }
    app
}

fn validate(app: &mut App) -> Result<(), String> {
    let stats = app.world().resource::<EngineStats>().clone();
    if stats.fixed_ticks != TOTAL_TICKS as u64 {
        return Err(format!(
            "expected {TOTAL_TICKS} ticks, got {}",
            stats.fixed_ticks
        ));
    }
    let world = app.world_mut();
    let player = body_by_id(world, scenario::PLAYER_ID);
    if player.layer != LayerId::new(scenario::GROUND) || player.foot_y > 0.1 {
        return Err(format!(
            "player did not descend back to ground layer: layer={:?} y={} pos={:?}",
            player.layer, player.foot_y, player.position
        ));
    }
    if player.position.x > -2.5 {
        return Err(format!(
            "player did not walk back down the stairs: {:?}",
            player.position
        ));
    }
    if stats.last_landings < 2 {
        return Err(format!(
            "expected at least two gravity landings, got {}",
            stats.last_landings
        ));
    }
    let faller = body_by_id(world, 8);
    if faller.layer != LayerId::new(scenario::GROUND) || faller.foot_y > 0.1 {
        return Err(format!(
            "falling layer 1 body did not switch to ground layer: layer={:?} y={}",
            faller.layer, faller.foot_y
        ));
    }
    let surface = surface_by_id(world, scenario::PLAYER_ID);
    if (surface.collision_y - player.foot_y).abs() > 1.0e-5 {
        return Err(format!(
            "SurfaceState collision_y={} out of sync with foot_y={}",
            surface.collision_y, player.foot_y
        ));
    }

    let enemy_a = body_by_id(world, 2);
    let enemy_b = body_by_id(world, 3);
    let enemy_c = body_by_id(world, 4);
    let enemy_d = body_by_id(world, 5);
    let enemy_e = body_by_id(world, 6);

    let separation = (enemy_a.position - enemy_b.position).length();
    if separation < 0.45 + 0.45 - 0.01 {
        return Err(format!("layer 0 enemies overlap: distance={separation}"));
    }
    if enemy_c.position.x > 7.4 || enemy_c.position.x < 6.5 {
        return Err(format!(
            "enemy C wall collision failed: {:?}",
            enemy_c.position
        ));
    }
    if enemy_d.position.x <= 4.1 || enemy_d.layer != LayerId::new(scenario::UPPER) {
        return Err(format!(
            "player did not push layer 1 enemy: {:?} layer={:?}",
            enemy_d.position, enemy_d.layer
        ));
    }
    if (enemy_e.position - Vec2::new(3.0, -2.0)).length() > 1.0e-4
        || enemy_e.velocity.length() > 1.0e-4
    {
        return Err(format!(
            "layer 1 enemy was affected by layer 0 explosion: pos={:?} vel={:?}",
            enemy_e.position, enemy_e.velocity
        ));
    }
    if stats.last_explosion_hits != 2 {
        return Err(format!(
            "layer 0 explosion expected 2 hits, got {}",
            stats.last_explosion_hits
        ));
    }
    if enemy_a.position.distance(Vec2::new(0.0, -3.0)) < 1.0
        && enemy_b.position.distance(Vec2::new(0.2, -3.0)) < 1.0
    {
        return Err("explosion/impulse did not move layer 0 enemies".into());
    }
    Ok(())
}

pub fn run_smoke() -> AppExit {
    let mut app = build_smoke_app();
    for _ in 0..TOTAL_TICKS {
        app.world_mut().run_schedule(FixedUpdate);
    }
    match validate(&mut app) {
        Ok(()) => {
            logging::info!(
                "smoke test passed: {} fixed ticks, deterministic layer-filtered scenario OK",
                TOTAL_TICKS
            );
            AppExit::Success
        }
        Err(message) => {
            logging::error!("smoke test failed: {message}");
            AppExit::error()
        }
    }
}
