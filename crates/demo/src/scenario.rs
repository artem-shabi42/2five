//! Demo scenario: two overlapping height layers, stairs, walls and bodies.

use collision::Rect;
use collision::{LayerId, LayerMask};
use engine::{SpawnBody, SpawnPrism};
use glam::Vec2;
use height::{
    add_stairs_transition, AreaShape, HeightArea, HeightField, HeightLayer, VerticalInterval,
};
use serde::{Deserialize, Serialize};

pub const PLAYER_ID: u64 = 1;
pub const GROUND: u32 = 0;
pub const UPPER: u32 = 1;
pub const WORLD_SCALE: f32 = 40.0;

/// Tunable scenario parameters loaded from optional RON config text.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ScenarioTuning {
    pub player_speed: f32,
    pub explosion_radius: f32,
    pub explosion_strength: f32,
}

impl Default for ScenarioTuning {
    fn default() -> Self {
        Self {
            player_speed: 4.5,
            explosion_radius: 4.0,
            explosion_strength: 12.0,
        }
    }
}

const DEFAULT_TUNING_RON: &str =
    "(player_speed: 4.5, explosion_radius: 4.0, explosion_strength: 12.0)";

/// Parse the built-in RON tuning snippet, falling back to defaults.
pub fn tuning() -> ScenarioTuning {
    ron::from_str(DEFAULT_TUNING_RON).unwrap_or_default()
}

pub fn layer_ground() -> LayerId {
    LayerId::new(GROUND)
}

pub fn layer_upper() -> LayerId {
    LayerId::new(UPPER)
}

pub fn build_field() -> HeightField {
    let mut field = HeightField::new();
    field.add_layer(HeightLayer::new(layer_ground(), 0.0));
    field.add_layer(HeightLayer::new(layer_upper(), 2.0));

    // Stairs from layer 0 to layer 1 along +X. Each step rises 0.4 m, under
    // the default 0.5 m step-up threshold.
    add_stairs_transition(
        &mut field,
        layer_ground(),
        layer_upper(),
        Vec2::new(-2.0, 0.0),
        Vec2::new(2.0, 0.0),
        2.0,
        0.0,
        2.0,
        5,
        10,
    );

    // A flat upper-layer landing pad overlapping the ground layer area.
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::new(5.25, 0.0), Vec2::new(2.75, 4.5))),
        layer_upper(),
        2.0,
        1,
    ));
    field
}

pub fn body_requests() -> Vec<SpawnBody> {
    vec![
        SpawnBody::kinematic(Vec2::new(-5.0, 0.0), 0.4, 1.7, layer_ground()).with_foot_y(0.0),
        // Layer 0 enemies A and B start overlapping to demonstrate separation.
        SpawnBody::dynamic(Vec2::new(0.0, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(1.0, 0.3))
            .with_damping(0.15),
        SpawnBody::dynamic(Vec2::new(0.2, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(-0.5, -0.2))
            .with_damping(0.15),
        // Layer 0 enemy C drives into the right wall.
        SpawnBody::dynamic(Vec2::new(6.0, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(4.0, 0.0)),
        // Layer 1 enemy D sits above a layer 0 obstacle, then gets pushed by
        // the player on layer 1.
        SpawnBody::dynamic(Vec2::new(4.0, 0.0), 0.45, 1.5, 1.0, layer_upper()).with_foot_y(2.0),
        // Layer 1 enemy E shares XZ with the layer 0 explosion center.
        SpawnBody::dynamic(Vec2::new(0.0, -3.0), 0.45, 1.5, 1.0, layer_upper())
            .with_foot_y(2.0)
            .with_mask(LayerMask::from_layer(layer_upper())),
    ]
}

pub fn prism_requests() -> Vec<SpawnPrism> {
    let mut prisms = Vec::new();
    let ground = layer_ground();
    let upper = layer_upper();
    let low = VerticalInterval::new(0.0, 3.0);
    let high = VerticalInterval::new(1.5, 4.0);

    // Layer 0 arena walls.
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(-8.0, 0.0),
        Vec2::new(0.3, 5.5),
        low,
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(8.0, 0.0),
        Vec2::new(0.3, 5.5),
        low,
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(0.0, -5.5),
        Vec2::new(8.0, 0.3),
        low,
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(0.0, 5.5),
        Vec2::new(8.0, 0.3),
        low,
        ground,
    ));

    // Layer 0 obstacle overlapping layer 1 space. Layer 1 bodies ignore it.
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(4.0, 0.0),
        Vec2::new(0.8, 0.8),
        low,
        ground,
    ));

    // Layer 1 wall that only upper-layer bodies collide with.
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(7.5, 0.0),
        Vec2::new(0.3, 5.5),
        high,
        upper,
    ));
    prisms
}
