//! Interactive keyboard input bridge for the testbench.
//!
//! Input is game/testbench logic: it changes body velocities directly in the
//! `PhysicsSet::Input` slot so engine friction and viscosity can act on them.

use crate::scenario;
use bevy::prelude::*;
use collision::LayerMask;
use engine::{
    ApplyImpulse, BodyRef, Explode, PhysicsBody, PhysicsSettings, StableId, TransitionLayer,
};
use glam::Vec2;
use height::VerticalInterval;

#[allow(clippy::too_many_arguments)]
pub fn testbench_input(
    keys: Res<ButtonInput<KeyCode>>,
    camera: Query<&Transform, With<Camera3d>>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
    mut bodies: Query<(Entity, &StableId, &mut PhysicsBody)>,
    mut impulses: MessageWriter<ApplyImpulse>,
    mut explosions: MessageWriter<Explode>,
    mut transitions: MessageWriter<TransitionLayer>,
) {
    let dt = time
        .timestep()
        .as_secs_f32()
        .clamp(0.0, settings.max_timestep.max(0.0));
    let (forward, right) = camera
        .iter()
        .next()
        .map(|transform| {
            let f = transform.rotation * Vec3::NEG_Z;
            let r = transform.rotation * Vec3::X;
            let f2 = Vec2::new(f.x, f.z).normalize_or_zero();
            let r2 = Vec2::new(r.x, r.z).normalize_or_zero();
            (
                if f2.length_squared() > 0.5 {
                    f2
                } else {
                    Vec2::NEG_Y
                },
                if r2.length_squared() > 0.5 {
                    r2
                } else {
                    Vec2::X
                },
            )
        })
        .unwrap_or((Vec2::NEG_Y, Vec2::X));

    let mut forward_input = 0.0;
    if keys.pressed(KeyCode::KeyW) {
        forward_input += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        forward_input -= 1.0;
    }
    let mut right_input = 0.0;
    if keys.pressed(KeyCode::KeyD) {
        right_input += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        right_input -= 1.0;
    }
    let direction = forward * forward_input + right * right_input;
    let tuning = scenario::tuning();
    let desired = direction.normalize_or_zero() * tuning.player_speed;

    let mut player_state = None;
    for (_, id, mut body) in bodies.iter_mut() {
        if id.0 != scenario::PLAYER_ID {
            continue;
        }
        let delta = desired - body.velocity;
        body.velocity += delta.clamp_length_max(tuning.player_accel * dt);
        if player_state.is_none() {
            player_state = Some((
                body.position,
                body.layer,
                body.foot_y,
                body.height,
                body.filter(),
            ));
        }
    }
    let Some((player_position, player_layer, player_foot_y, player_height, player_filter)) =
        player_state
    else {
        return;
    };

    if keys.just_pressed(KeyCode::Space) {
        explosions.write(Explode::new(
            player_position,
            tuning.explosion_radius,
            tuning.explosion_strength * 0.83,
            player_layer,
            VerticalInterval::new(player_foot_y, player_foot_y + player_height),
        ));
        logging::info!(
            "testbench explosion requested at {:?} on layer {:?}",
            player_position,
            player_layer
        );
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        let layers = LayerMask::from_layer(scenario::layer_ground())
            .union(LayerMask::from_layer(scenario::layer_upper()));
        explosions.write(
            Explode::new(
                player_position,
                3.0,
                8.0,
                player_layer,
                VerticalInterval::new(0.0, 4.5),
            )
            .with_layers(layers),
        );
        logging::info!(
            "testbench multi-layer upward strike at {:?} covering layers {}",
            player_position,
            layers.bits()
        );
    }
    if keys.just_pressed(KeyCode::KeyR) {
        transitions.write(TransitionLayer {
            body: BodyRef::StableId(scenario::PLAYER_ID),
            target_layer: scenario::layer_ground(),
            position: Some(Vec2::new(-5.0, 0.0)),
            foot_y: Some(0.0),
            clear_velocity: true,
        });
    }
    if keys.just_pressed(KeyCode::KeyE) {
        let mut snapshots: Vec<(u64, PhysicsBody)> = bodies
            .iter()
            .map(|(_, id, body)| (id.0, body.clone()))
            .collect();
        snapshots.sort_by_key(|(id, _)| *id);
        let nearest = snapshots
            .iter()
            .filter(|(id, body)| {
                *id != scenario::PLAYER_ID
                    && !body.kinematic
                    && body.layer == player_layer
                    && body.filter().interacts(player_filter)
            })
            .min_by_key(|(_, body)| {
                (body.position.distance_squared(player_position) * 1000.0) as u64
            });
        if let Some((id, body)) = nearest {
            let dir = (body.position - player_position).normalize_or_zero();
            let dir = if dir.length_squared() > 0.5 {
                dir
            } else {
                Vec2::X
            };
            impulses.write(ApplyImpulse {
                body: BodyRef::StableId(*id),
                impulse: dir * 8.0,
            });
            logging::info!("testbench impulse applied to body {}", id);
        }
    }
}
