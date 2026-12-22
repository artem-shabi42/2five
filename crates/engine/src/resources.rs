//! Engine resources.

use bevy::prelude::Resource;
use height::HeightField;

/// Wrapper around the pure height field so the engine can store it as a Bevy
/// resource. Gameplay rules (climbing, falling, transitions) live in the game.
#[derive(Resource, Clone, Debug, Default)]
pub struct HeightMap(pub HeightField);

/// Global physics tuning and defensive timestep clamp.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct PhysicsSettings {
    pub max_timestep: f32,
    pub collision_iterations: u32,
    pub restitution: f32,
    /// Game-defined step-up allowance in metres. Zero means no stepping up.
    pub step_up: f32,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            max_timestep: 1.0 / 20.0,
            collision_iterations: 4,
            restitution: dynamics::DEFAULT_RESTITUTION,
            step_up: 0.0,
        }
    }
}

/// Deterministic stats updated every fixed tick.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct EngineStats {
    pub fixed_ticks: u64,
    pub body_count: usize,
    pub prism_count: usize,
    pub last_collision_count: usize,
    pub last_explosion_hits: usize,
}

/// Monotonic id counter for deterministic spawns.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct NextStableId {
    pub next_body: u64,
    pub next_prism: u64,
}

impl NextStableId {
    pub fn new() -> Self {
        Self {
            next_body: 1,
            next_prism: 1,
        }
    }
}
