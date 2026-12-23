//! Engine resources.

use bevy::prelude::Resource;
use height::{HeightField, LayerBands};

/// Wrapper around the pure height field so the engine can store it as a Bevy
/// resource. The engine's support/gravity systems query it each fixed tick.
#[derive(Resource, Clone, Debug, Default)]
pub struct HeightMap(pub HeightField);

/// Global physics tuning and defensive timestep clamp.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct PhysicsSettings {
    pub max_timestep: f32,
    pub collision_iterations: u32,
    pub restitution: f32,
    /// Maximum step-up allowance in metres. Zero means no stepping up.
    pub step_up: f32,
    /// Maximum drop that stays attached to the surface while walking.
    /// Larger drops become airborne and fall under gravity.
    pub step_down: f32,
    /// Downward gravity acceleration in m/s^2 applied to `Gravity` entities.
    pub gravity: f32,
    /// Uniform vertical height of each layer band in metres.
    pub layer_height: f32,
    /// Number of configured layers; the topmost layer extends upward.
    pub layer_count: u32,
}

impl PhysicsSettings {
    pub fn layer_bands(&self) -> LayerBands {
        LayerBands::new(self.layer_height, self.layer_count)
    }
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            max_timestep: 1.0 / 20.0,
            collision_iterations: 4,
            restitution: dynamics::DEFAULT_RESTITUTION,
            step_up: 0.0,
            step_down: 0.0,
            gravity: 9.81,
            layer_height: 1.0,
            layer_count: height::MAX_LAYERS,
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
    pub last_landings: usize,
}

/// Monotonic id counter for deterministic spawns.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct NextStableId {
    pub next_body: u64,
    pub next_prism: u64,
}

impl Default for NextStableId {
    fn default() -> Self {
        Self::new()
    }
}

impl NextStableId {
    pub fn new() -> Self {
        Self {
            next_body: 1,
            next_prism: 1,
        }
    }
}
