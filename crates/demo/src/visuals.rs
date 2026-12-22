//! Simple top-down 2D visualization for the interactive demo.

use crate::scenario::{self, WORLD_SCALE};
use bevy::prelude::*;
use collision::LayerId;
use engine::{PhysicsBody, StableId, StaticCollision};
use rand::{rngs::StdRng, RngExt, SeedableRng};

fn world_to_screen(position: glam::Vec2, z: f32) -> Vec3 {
    Vec3::new(position.x * WORLD_SCALE, position.y * WORLD_SCALE, z)
}

fn body_color(body: &PhysicsBody) -> Color {
    if body.kinematic {
        Color::srgb(0.2, 0.9, 0.95)
    } else if body.layer == LayerId::new(scenario::UPPER) {
        Color::srgb(0.65, 0.45, 1.0)
    } else {
        Color::srgb(0.95, 0.35, 0.25)
    }
}

pub fn spawn_decor(mut commands: Commands) {
    // Ground floor visualization.
    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.10, 0.14, 0.12),
            Vec2::new(17.0 * WORLD_SCALE, 12.0 * WORLD_SCALE),
        ),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    // Upper layer footprint overlaps the ground layer.
    commands.spawn((
        Sprite::from_color(
            Color::srgba(0.25, 0.45, 0.95, 0.22),
            Vec2::new(6.5 * WORLD_SCALE, 9.0 * WORLD_SCALE),
        ),
        Transform::from_xyz(4.25 * WORLD_SCALE, 0.0, 1.0),
    ));
    // Stairs footprint.
    commands.spawn((
        Sprite::from_color(
            Color::srgba(0.95, 0.85, 0.35, 0.35),
            Vec2::new(4.0 * WORLD_SCALE, 2.0 * WORLD_SCALE),
        ),
        Transform::from_xyz(0.0, 0.0, 1.5),
    ));
    // Deterministic seeded decorative markers.
    let mut rng = StdRng::seed_from_u64(demo_rng_seed());
    for _ in 0..24 {
        let x = rng.random_range(-7.5..7.5) * WORLD_SCALE;
        let y = rng.random_range(-5.0..5.0) * WORLD_SCALE;
        commands.spawn((
            Sprite::from_color(Color::srgba(0.7, 0.8, 0.7, 0.12), Vec2::splat(2.0)),
            Transform::from_xyz(x, y, 0.5),
        ));
    }
}

fn demo_rng_seed() -> u64 {
    25
}

pub fn spawn_prism_visuals(
    mut commands: Commands,
    query: Query<&StaticCollision, Added<StaticCollision>>,
) {
    for collision in &query {
        let prism = &collision.0;
        let size = prism.footprint.half_extents * 2.0 * WORLD_SCALE;
        let color = if prism.filter.layer == LayerId::new(scenario::UPPER) {
            Color::srgb(0.55, 0.35, 0.85)
        } else {
            Color::srgb(0.45, 0.48, 0.5)
        };
        let rotation = Quat::from_rotation_z(prism.footprint.rotation);
        commands.spawn((
            Sprite::from_color(color, size),
            Transform::from_translation(world_to_screen(prism.footprint.center, 2.0))
                .with_rotation(rotation),
        ));
    }
}

pub fn attach_body_visuals(
    mut commands: Commands,
    query: Query<(Entity, &StableId, &PhysicsBody), Added<PhysicsBody>>,
) {
    for (entity, _id, body) in &query {
        let size = Vec2::splat(body.radius * 2.0 * WORLD_SCALE);
        let z = 3.0 + body.layer.0 as f32 * 0.25;
        commands.entity(entity).insert((
            Sprite::from_color(body_color(body), size),
            Transform::from_translation(world_to_screen(body.position, z)),
        ));
    }
}

pub fn sync_body_visuals(mut query: Query<(&PhysicsBody, &mut Transform)>) {
    for (body, mut transform) in &mut query {
        let z = transform.translation.z;
        transform.translation = world_to_screen(body.position, z);
    }
}
