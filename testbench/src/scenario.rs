//! Testbench scenario: a 2.5D arena with stairs, crates, visual-only bumps
//! and two uniform height layers (2 m each).

use collision::LayerId;
use engine::{SpawnBody, SpawnPrism};
use glam::Vec2;
use height::{
    add_flat, add_stairs, AreaShape, HeightArea, HeightField, HeightLayer, SurfaceMaterial,
    VerticalInterval,
};
use serde::{Deserialize, Serialize};

pub const PLAYER_ID: u64 = 1;
pub const GROUND: u32 = 0;
pub const UPPER: u32 = 1;

/// Tunable scenario parameters loaded from optional RON config text.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ScenarioTuning {
    pub player_speed: f32,
    pub player_accel: f32,
    pub explosion_radius: f32,
    pub explosion_strength: f32,
}

impl Default for ScenarioTuning {
    fn default() -> Self {
        Self {
            player_speed: 4.5,
            player_accel: 60.0,
            explosion_radius: 4.0,
            explosion_strength: 12.0,
        }
    }
}

const DEFAULT_TUNING_RON: &str =
    "(player_speed: 4.5, player_accel: 60.0, explosion_radius: 4.0, explosion_strength: 12.0)";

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
    field.add_layer(HeightLayer::new(layer_upper(), 0.0));

    // The staircase is a collision surface in the lower band. The top step
    // reaches y = 2, where the upper layer platform begins.
    add_stairs(
        &mut field,
        layer_ground(),
        Vec2::new(-2.0, 0.0),
        Vec2::new(2.0, 0.0),
        2.0,
        0.0,
        2.0,
        5,
        10,
    );

    // Raised landing surface on layer 1 above the layer 0 ground footprint.
    add_flat(
        &mut field,
        layer_upper(),
        Vec2::new(4.5, 0.0),
        Vec2::new(2.5, 2.8),
        2.0,
        1,
    );

    // Decorative bump: only the model height changes; collider stays at y = 0.
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(collision::Rect::new(
                Vec2::new(-4.5, 0.0),
                Vec2::new(0.5, 0.5),
            )),
            layer_ground(),
            0.3,
            5,
        )
        .visual_only(),
    );

    // Ice and bush examples using material parameters.
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(collision::Rect::new(
                Vec2::new(-5.5, 2.0),
                Vec2::new(1.0, 0.8),
            )),
            layer_ground(),
            0.0,
            2,
        )
        .with_material(SurfaceMaterial::ice()),
    );
    field.add_area(
        HeightArea::flat(
            AreaShape::Rect(collision::Rect::new(
                Vec2::new(-4.0, -2.0),
                Vec2::new(1.0, 0.8),
            )),
            layer_ground(),
            0.0,
            2,
        )
        .with_material(SurfaceMaterial::new(0.8, 6.0)),
    );
    field
}

pub fn body_requests() -> Vec<SpawnBody> {
    vec![
        SpawnBody::kinematic(Vec2::new(-5.0, 0.0), 0.4, 1.7, layer_ground())
            .with_foot_y(0.0)
            .with_gravity(),
        // Layer 0 enemies A and B start overlapping to demonstrate separation.
        SpawnBody::dynamic(Vec2::new(0.0, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(1.0, 0.3))
            .with_damping(0.15)
            .with_gravity(),
        SpawnBody::dynamic(Vec2::new(0.2, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(-0.5, -0.2))
            .with_damping(0.15)
            .with_gravity(),
        // Layer 0 enemy C drives into the right arena wall.
        SpawnBody::dynamic(Vec2::new(5.5, -3.0), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(0.0)
            .with_velocity(Vec2::new(12.0, 0.0))
            .with_gravity(),
        // Layer 1 enemy D stands on the raised platform and gets pushed by
        // the player after climbing the stairs.
        SpawnBody::dynamic(Vec2::new(3.8, 0.0), 0.45, 1.5, 1.0, layer_upper())
            .with_foot_y(2.0)
            .with_gravity(),
        // Layer 1 enemy E is within the layer 0 explosion radius in XZ, but
        // lives in the upper layer / vertical range.
        SpawnBody::dynamic(Vec2::new(3.0, -2.0), 0.45, 1.5, 1.0, layer_upper())
            .with_foot_y(2.0)
            .with_gravity()
            .with_mask(collision::LayerMask::from_layer(layer_upper())),
        // Falling test body: starts in the air and lands under gravity.
        SpawnBody::dynamic(Vec2::new(-6.0, -3.5), 0.45, 1.5, 1.0, layer_ground())
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity(),
        // Falling from the upper layer outside the platform: lands on ground
        // and switches derived layer membership on landing.
        SpawnBody::dynamic(Vec2::new(-6.0, 4.0), 0.45, 1.5, 1.0, layer_upper())
            .with_foot_y(4.0)
            .with_grounded(false)
            .with_gravity(),
    ]
}

pub fn prism_requests() -> Vec<SpawnPrism> {
    let mut prisms = Vec::new();
    let ground = layer_ground();
    let upper = layer_upper();
    let low = VerticalInterval::new(0.0, 2.0);

    // Layer 0 arena boundary walls.
    for (center, half) in [
        (Vec2::new(-8.0, 0.0), Vec2::new(0.3, 5.5)),
        (Vec2::new(8.0, 0.0), Vec2::new(0.3, 5.5)),
        (Vec2::new(0.0, -5.5), Vec2::new(8.0, 0.3)),
        (Vec2::new(0.0, 5.5), Vec2::new(8.0, 0.3)),
    ] {
        prisms.push(SpawnPrism::from_rect(center, half, low, ground));
    }

    // Layer 0 test blocks / crates.
    for (center, half, interval) in [
        (Vec2::new(-4.0, 3.0), Vec2::new(0.8, 0.8), (0.0, 1.4)),
        (Vec2::new(-1.0, -4.5), Vec2::new(0.8, 0.7), (0.0, 1.2)),
        (Vec2::new(5.0, 4.0), Vec2::new(1.0, 0.8), (0.0, 2.2)),
        (Vec2::new(1.5, 4.2), Vec2::new(0.6, 0.6), (0.0, 1.0)),
    ] {
        prisms.push(SpawnPrism::from_rect(
            center,
            half,
            VerticalInterval::new(interval.0, interval.1),
            ground,
        ));
    }

    // Layer 1 platform rails and a crate, blocking only upper-layer bodies.
    for (center, half, interval) in [
        (Vec2::new(6.8, 0.0), Vec2::new(0.22, 2.8), (2.0, 3.4)),
        (Vec2::new(4.5, -2.8), Vec2::new(2.5, 0.18), (2.0, 3.4)),
        (Vec2::new(4.5, 2.8), Vec2::new(2.5, 0.18), (2.0, 3.4)),
        (Vec2::new(2.0, -1.9), Vec2::new(0.18, 0.9), (2.0, 3.4)),
        (Vec2::new(2.0, 1.9), Vec2::new(0.18, 0.9), (2.0, 3.4)),
        (Vec2::new(5.4, 1.5), Vec2::new(0.45, 0.45), (2.0, 2.9)),
    ] {
        prisms.push(SpawnPrism::from_rect(
            center,
            half,
            VerticalInterval::new(interval.0, interval.1),
            upper,
        ));
    }

    // Solid stair steps: block walking into tall step sides/ends, while the
    // configured step_up allowance lets a grounded character climb low risers.
    for i in 0..5 {
        let height = (i + 1) as f32 * 0.4;
        let x = -2.0 + (i as f32 + 0.5) * 0.8;
        prisms.push(
            SpawnPrism::from_rect(
                Vec2::new(x, 0.0),
                Vec2::new(0.4, 1.0),
                VerticalInterval::new(0.0, height),
                ground,
            )
            .with_layers(
                collision::LayerMask::from_layer(ground)
                    .union(collision::LayerMask::from_layer(upper)),
            ),
        );
    }
    prisms
}
