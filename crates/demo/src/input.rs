//! Interactive keyboard input bridge for the demo.

use crate::scenario;
use bevy::prelude::*;
use collision::{LayerId, LayerMask};
use engine::{ApplyImpulse, BodyRef, Explode, MoveIntent, PhysicsBody, StableId, TransitionLayer};
use glam::Vec2;
use height::VerticalInterval;

pub fn demo_input(
    keys: Res<ButtonInput<KeyCode>>,
    camera: Query<&Transform, With<Camera3d>>,
    mut intents: Query<(&StableId, &mut MoveIntent)>,
    bodies: Query<(&StableId, &PhysicsBody)>,
    mut impulses: MessageWriter<ApplyImpulse>,
    mut explosions: MessageWriter<Explode>,
    mut transitions: MessageWriter<TransitionLayer>,
) {
    // Camera-relative horizontal basis: W is forward/up on screen, S back,
    // A left and D right. With the angled top-down camera this maps to -Z/+Z
    // and -X/+X in the XZ world plane.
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
    let moving = direction.length_squared() > 0.0;
    let tuning = scenario::tuning();
    for (id, mut intent) in &mut intents {
        if id.0 == scenario::PLAYER_ID {
            intent.direction = direction;
            intent.speed = if moving {
                tuning.player_speed + 0.5
            } else {
                0.0
            };
        }
    }

    let Some(player) = bodies
        .iter()
        .find(|(id, _)| id.0 == scenario::PLAYER_ID)
        .map(|(_, body)| body.clone())
    else {
        return;
    };

    if keys.just_pressed(KeyCode::Space) {
        explosions.write(Explode::new(
            player.position,
            tuning.explosion_radius,
            tuning.explosion_strength * 0.83,
            player.layer,
            VerticalInterval::new(player.foot_y, player.foot_y + player.height),
        ));
        logging::info!(
            "demo explosion requested at {:?} on layer {:?}",
            player.position,
            player.layer
        );
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        let layers = LayerMask::from_layer(LayerId::new(scenario::GROUND))
            .union(LayerMask::from_layer(LayerId::new(scenario::UPPER)));
        explosions.write(
            Explode::new(
                player.position,
                3.0,
                8.0,
                player.layer,
                VerticalInterval::new(0.0, 4.5),
            )
            .with_layers(layers),
        );
        logging::info!(
            "demo multi-layer upward strike at {:?} covering layers {}",
            player.position,
            layers.bits()
        );
    }
    if keys.just_pressed(KeyCode::KeyR) {
        transitions.write(TransitionLayer {
            body: BodyRef::StableId(scenario::PLAYER_ID),
            target_layer: LayerId::new(scenario::GROUND),
            position: Some(Vec2::new(-5.0, 0.0)),
            foot_y: Some(0.0),
            clear_velocity: true,
        });
    }
    if keys.just_pressed(KeyCode::KeyE) {
        let nearest = bodies
            .iter()
            .filter(|(id, body)| {
                id.0 != scenario::PLAYER_ID
                    && !body.kinematic
                    && body.layer == player.layer
                    && body.filter().interacts(player.filter())
            })
            .min_by_key(|(_, body)| {
                (body.position.distance_squared(player.position) * 1000.0) as u64
            });
        if let Some((id, body)) = nearest {
            let dir = (body.position - player.position).normalize_or_zero();
            let dir = if dir.length_squared() > 0.5 {
                dir
            } else {
                Vec2::X
            };
            impulses.write(ApplyImpulse {
                body: BodyRef::StableId(id.0),
                impulse: dir * 8.0,
            });
            logging::info!("demo impulse applied to body {}", id.0);
        }
    }
}
