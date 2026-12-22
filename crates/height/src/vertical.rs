//! Vertical movement: smoothing, step-up blocking, falling and transitions.

use crate::area::HeightKind;
use crate::field::HeightField;
use collision::LayerId;
use glam::Vec2;

/// Tuning for vertical height resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightConfig {
    /// Maximum height difference that can be climbed without blocking, in m.
    pub step_up: f32,
    /// Proportional height smoothing rate in 1/s.
    pub smoothing_rate: f32,
    /// Downward gravity acceleration in m/s^2.
    pub gravity: f32,
}

impl Default for HeightConfig {
    fn default() -> Self {
        Self {
            step_up: 0.5,
            smoothing_rate: 12.0,
            gravity: 20.0,
        }
    }
}

/// Vertical state of an entity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightState {
    pub layer: LayerId,
    pub foot_y: f32,
    pub vertical_velocity: f32,
    pub grounded: bool,
}

impl HeightState {
    pub const fn new(layer: LayerId, foot_y: f32) -> Self {
        Self {
            layer,
            foot_y,
            vertical_velocity: 0.0,
            grounded: true,
        }
    }
}

/// Outcome of one vertical resolution step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalStep {
    pub height: f32,
    pub target_height: f32,
    pub blocked: bool,
    pub transitioned: Option<LayerId>,
    pub grounded: bool,
}

/// Proportional height smoothing: `factor = min(1, rate * dt)`.
pub fn smooth_height(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    let factor = (rate * dt.max(0.0)).clamp(0.0, 1.0);
    current + (target - current) * factor
}

/// Resolve vertical motion for an entity standing on or falling above the
/// height field on its current active layer.
pub fn step_vertical(
    field: &HeightField,
    state: &mut HeightState,
    position: Vec2,
    dt: f32,
    config: &HeightConfig,
) -> VerticalStep {
    let dt = dt.max(0.0);
    let sample = field.sample(state.layer, position);
    let target_height = sample
        .map(|s| s.height)
        .unwrap_or_else(|| field.base_height(state.layer));

    if target_height - state.foot_y > config.step_up + 1.0e-4 {
        return VerticalStep {
            height: state.foot_y,
            target_height,
            blocked: true,
            transitioned: None,
            grounded: state.grounded,
        };
    }

    let mut transitioned = None;
    if target_height >= state.foot_y - 1.0e-5 {
        state.foot_y = smooth_height(state.foot_y, target_height, config.smoothing_rate, dt);
        state.vertical_velocity = 0.0;
        state.grounded = true;
    } else {
        let drop = state.foot_y - target_height;
        if drop <= config.step_up + 1.0e-4 {
            state.foot_y = smooth_height(state.foot_y, target_height, config.smoothing_rate, dt);
            state.vertical_velocity = 0.0;
            state.grounded = true;
        } else {
            state.grounded = false;
            state.vertical_velocity -= config.gravity * dt;
            let new_y = state.foot_y + state.vertical_velocity * dt;
            if new_y <= target_height {
                state.foot_y = target_height;
                state.vertical_velocity = 0.0;
                state.grounded = true;
            } else {
                state.foot_y = new_y;
            }
        }
    }

    if let Some(sample) = sample {
        if let Some(to_layer) = sample.transition_to {
            let tolerance = match sample.kind {
                HeightKind::Flat { .. } => 1.0e-3,
                HeightKind::Ramp { .. } => config.step_up,
            };
            let reach = sample.top_height - tolerance;
            if target_height >= reach - 1.0e-4 {
                state.layer = to_layer;
                state.grounded = true;
                state.vertical_velocity = 0.0;
                transitioned = Some(to_layer);
            }
        }
    }

    VerticalStep {
        height: state.foot_y,
        target_height,
        blocked: false,
        transitioned,
        grounded: state.grounded,
    }
}

/// Teleport a height state onto another layer at an explicit height.
pub fn teleport_state(state: &mut HeightState, layer: LayerId, foot_y: f32) {
    state.layer = layer;
    state.foot_y = foot_y;
    state.vertical_velocity = 0.0;
    state.grounded = true;
}

/// Teleport onto another layer, sampling its surface when `foot_y` is `None`.
pub fn teleport(
    state: &mut HeightState,
    field: &HeightField,
    layer: LayerId,
    position: Vec2,
    foot_y: Option<f32>,
) -> f32 {
    let y = foot_y.unwrap_or_else(|| field.height_at(layer, position));
    teleport_state(state, layer, y);
    y
}
