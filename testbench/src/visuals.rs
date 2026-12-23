//! Angled 3D visualization for the engine testbench.

use crate::scenario::{self, GROUND, UPPER};
use bevy::prelude::*;
use collision::LayerId;
use engine::{PhysicsBody, StableId, StaticCollision, SurfaceState};

fn material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    roughness: f32,
    metallic: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: roughness,
        metallic,
        ..default()
    })
}

fn spawn_cuboid(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    size: Vec3,
    translation: Vec3,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(material),
        Transform::from_translation(translation),
    ));
}

/// Spawn camera, lighting, floor, raised platform, supports and stairs.
pub fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(ClearColor(Color::srgb(0.025, 0.05, 0.05)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.65, 0.82, 0.9),
        brightness: 180.0,
        ..default()
    });

    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 38.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(1.5, 13.0, 17.0).looking_at(Vec3::new(1.5, 0.8, 0.0), Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.86),
            illuminance: 9_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(7.0, 13.0, 9.0).looking_at(Vec3::new(1.0, 0.0, 0.0), Vec3::Y),
    ));

    // Ground slab (top exactly at y = 0).
    let ground_mat = material(&mut materials, Color::srgb(0.1, 0.19, 0.16), 0.95, 0.0);
    spawn_cuboid(
        &mut commands,
        &mut meshes,
        ground_mat,
        Vec3::new(16.8, 0.3, 11.8),
        Vec3::new(0.0, -0.15, 0.0),
    );

    // Subtle grid lines make perspective and scale readable.
    let grid_mat = material(&mut materials, Color::srgb(0.16, 0.3, 0.24), 0.9, 0.0);
    for i in -4..=4 {
        let x = i as f32 * 2.0;
        spawn_cuboid(
            &mut commands,
            &mut meshes,
            grid_mat.clone(),
            Vec3::new(0.035, 0.015, 11.0),
            Vec3::new(x, 0.008, 0.0),
        );
    }
    for j in -2..=2 {
        let z = j as f32 * 2.0;
        spawn_cuboid(
            &mut commands,
            &mut meshes,
            grid_mat.clone(),
            Vec3::new(16.0, 0.015, 0.035),
            Vec3::new(0.0, 0.008, z),
        );
    }

    // Visual-only bump at (-4.5, 0) that only raises the model, not the collider.
    let bump_mat = material(&mut materials, Color::srgb(0.17, 0.3, 0.22), 0.95, 0.0);
    spawn_cuboid(
        &mut commands,
        &mut meshes,
        bump_mat,
        Vec3::new(1.0, 0.3, 1.0),
        Vec3::new(-4.5, 0.15, 0.0),
    );

    // Raised layer-1 platform: top at y = 2.0, slab 0.25 m thick.
    let platform_mat = material(&mut materials, Color::srgb(0.21, 0.23, 0.42), 0.8, 0.05);
    spawn_cuboid(
        &mut commands,
        &mut meshes,
        platform_mat.clone(),
        Vec3::new(5.0, 0.25, 5.6),
        Vec3::new(4.5, 1.875, 0.0),
    );
    let support_mat = material(&mut materials, Color::srgb(0.14, 0.16, 0.3), 0.85, 0.05);
    for (x, z) in [(2.3, -2.4), (2.3, 2.4), (6.6, -2.4), (6.6, 2.4)] {
        spawn_cuboid(
            &mut commands,
            &mut meshes,
            support_mat.clone(),
            Vec3::new(0.32, 1.75, 0.32),
            Vec3::new(x, 0.875, z),
        );
    }
}

/// Create 3D block visuals for static prisms spawned by engine commands.
pub fn spawn_prism_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<&StaticCollision, Added<StaticCollision>>,
) {
    for collision in &query {
        let prism = &collision.0;
        let height = prism.interval.height().max(0.05);
        let size = Vec3::new(
            prism.footprint.half_extents.x * 2.0,
            height,
            prism.footprint.half_extents.y * 2.0,
        );
        let on_ground = prism.filter.layers.contains(LayerId::new(GROUND));
        let on_upper = prism.filter.layers.contains(LayerId::new(UPPER));
        let color = if on_ground && on_upper {
            Color::srgb(0.76, 0.59, 0.24)
        } else if on_upper {
            Color::srgb(0.43, 0.3, 0.72)
        } else if on_ground && prism.interval.max_y < 1.7 {
            Color::srgb(0.62, 0.38, 0.18)
        } else {
            Color::srgb(0.33, 0.39, 0.43)
        };
        let mat = material(&mut materials, color, 0.78, 0.04);
        let y = (prism.interval.min_y + prism.interval.max_y) * 0.5;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mat),
            Transform::from_xyz(prism.footprint.center.x, y, prism.footprint.center.y)
                .with_rotation(Quat::from_rotation_y(-prism.footprint.rotation)),
        ));
    }
}

fn body_color(body: &PhysicsBody) -> Color {
    if body.kinematic {
        Color::srgb(0.2, 0.9, 0.95)
    } else if body.layer == LayerId::new(UPPER) {
        Color::srgb(0.68, 0.46, 1.0)
    } else {
        Color::srgb(1.0, 0.38, 0.28)
    }
}

/// Attach a capsule mesh and material to newly spawned physics bodies.
pub fn attach_body_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<(Entity, &StableId, &PhysicsBody, &SurfaceState), Added<PhysicsBody>>,
) {
    for (entity, _id, body, surface) in &query {
        let color = body_color(body);
        let mat = material(&mut materials, color, 0.42, 0.08);
        let segment = (body.height - body.radius * 2.0).max(0.08);
        let y = surface.visual_y + body.height * 0.5;
        commands.entity(entity).insert((
            Mesh3d(meshes.add(Capsule3d::new(body.radius, segment))),
            MeshMaterial3d(mat),
            Transform::from_xyz(body.position.x, y, body.position.y),
        ));
    }
}

/// Keep capsule visuals aligned with the engine-written `SurfaceState.visual_y`.
pub fn sync_body_visuals(mut query: Query<(&PhysicsBody, &SurfaceState, &mut Transform)>) {
    for (body, surface, mut transform) in &mut query {
        let y = surface.visual_y + body.height * 0.5;
        transform.translation = Vec3::new(body.position.x, y, body.position.y);
    }
}

/// Small helper used by main to log scene setup with scenario constants.
pub fn scene_summary() -> String {
    format!(
        "3D angled camera scene for layers {} and {}",
        scenario::GROUND,
        scenario::UPPER
    )
}
