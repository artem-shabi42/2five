//! Demo scenario: a 2.5D top-down arena with stairs, crates and two layers.

use collision::{LayerId, LayerMask, Rect};
use engine::{SpawnBody, SpawnPrism};
use glam::Vec2;
use height::{
    add_stairs_transition, AreaShape, HeightArea, HeightField, HeightLayer, VerticalInterval,
};
use serde::{Deserialize, Serialize};

pub const PLAYER_ID: u64 = 1;
pub const GROUND: u32 = 0;
pub const UPPER: u32 = 1;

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

    // Visible staircase from layer 0 to layer 1 along +X. Each step rises
    // 0.4 m, which is below the default 0.5 m step-up threshold.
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

    // Raised landing surface on layer 1 above the layer 0 ground footprint.
    field.add_area(HeightArea::flat(
        AreaShape::Rect(Rect::new(Vec2::new(4.5, 0.0), Vec2::new(2.5, 2.8))),
        layer_upper(),
        2.0,
        1,
    ));

    // Matching staircase traversal on layer 1 so the player can walk back
    // down automatically. The bottom step explicitly transitions to layer 0.
    for i in 0..5 {
        let x = -2.0 + (i as f32 + 0.5) * 0.8;
        let height = (i + 1) as f32 * 0.4;
        let mut area = HeightArea::flat(
            AreaShape::Rect(Rect::new(Vec2::new(x, 0.0), Vec2::new(0.4, 1.0))),
            layer_upper(),
            height,
            20,
        );
        if i == 0 {
            area = area.with_transition(layer_ground());
        }
        field.add_area(area);
    }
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
        // Layer 0 enemy C drives into the right arena wall.
        SpawnBody::dynamic(Vec2::new(5.5, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(4.0, 0.0)),
        // Layer 1 enemy D stands on the raised platform and gets pushed by
        // the player after climbing the stairs.
        SpawnBody::dynamic(Vec2::new(3.8, 0.0), 0.45, 1.5, 1.0, layer_upper()).with_foot_y(2.0),
        // Layer 1 enemy E is within the layer 0 explosion radius in XZ, but
        // must not react because it lives on another layer / vertical range.
        SpawnBody::dynamic(Vec2::new(3.0, -2.0), 0.45, 1.5, 1.0, layer_upper())
            .with_foot_y(2.0)
            .with_mask(LayerMask::from_layer(layer_upper())),
    ]
}

pub fn prism_requests() -> Vec<SpawnPrism> {
    let mut prisms = Vec::new();
    let ground = layer_ground();
    let upper = layer_upper();
    let low = VerticalInterval::new(0.0, 2.0);
    let high = VerticalInterval::new(2.0, 3.4);

    // Layer 0 arena boundary walls.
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

    // Layer 0 test blocks / crates.
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(-4.0, 3.0),
        Vec2::new(0.8, 0.8),
        VerticalInterval::new(0.0, 1.4),
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(-1.0, -4.5),
        Vec2::new(0.8, 0.7),
        VerticalInterval::new(0.0, 1.2),
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(5.0, 4.0),
        Vec2::new(1.0, 0.8),
        VerticalInterval::new(0.0, 2.2),
        ground,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(1.5, 4.2),
        Vec2::new(0.6, 0.6),
        VerticalInterval::new(0.0, 1.0),
        ground,
    ));

    // Layer 1 platform rails and a crate, blocking only upper-layer bodies.
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(6.8, 0.0),
        Vec2::new(0.22, 2.8),
        high,
        upper,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(4.5, -2.8),
        Vec2::new(2.5, 0.18),
        high,
        upper,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(4.5, 2.8),
        Vec2::new(2.5, 0.18),
        high,
        upper,
    ));
    // Left rails leave a gap for the stairs at z in [-1, 1].
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(2.0, -1.9),
        Vec2::new(0.18, 0.9),
        high,
        upper,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(2.0, 1.9),
        Vec2::new(0.18, 0.9),
        high,
        upper,
    ));
    prisms.push(SpawnPrism::from_rect(
        Vec2::new(5.4, 1.5),
        Vec2::new(0.45, 0.45),
        VerticalInterval::new(2.0, 2.9),
        upper,
    ));
    prisms
}
