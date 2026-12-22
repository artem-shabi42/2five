//! Demo-defined vertical rules: climbing, descending, falling and layer changes.
//!
//! The height crate only answers geometric queries. This game system decides
//! which thresholds, smoothing rate, gravity and transition zones to use.

use crate::scenario;
use bevy::prelude::*;
use collision::LayerMask;
use engine::{HeightMap, PhysicsBody, StableId};
use height::{gravity_integrate, smoothing_step};
use logging::debug;

/// Gameplay tuning for the demo level.
#[derive(Resource, Clone, Copy, Debug)]
pub struct DemoHeightRules {
    /// Maximum step up that is treated as climbing rather than blocked.
    pub step_up: f32,
    /// Maximum drop that is smoothed/stuck to the ground while walking.
    pub step_down: f32,
    /// Proportional smoothing rate in 1/s.
    pub smoothing_rate: f32,
    /// Downward gravity acceleration in m/s^2.
    pub gravity: f32,
    /// How far down the game looks for a landing surface while falling.
    pub fall_probe_distance: f32,
}

impl Default for DemoHeightRules {
    fn default() -> Self {
        Self {
            step_up: 0.5,
            step_down: 0.5,
            smoothing_rate: 20.0,
            gravity: 20.0,
            fall_probe_distance: 64.0,
        }
    }
}

/// Simple demo counters proving that the game policy ran.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct DemoStats {
    pub layer_transitions: u32,
    pub landings: u32,
}

pub fn demo_height_system(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    heights: Res<HeightMap>,
    rules: Res<DemoHeightRules>,
    time: Res<Time<Fixed>>,
    mut stats: ResMut<DemoStats>,
) {
    let dt = time.timestep().as_secs_f32().clamp(0.0, 1.0 / 20.0);
    let field = &heights.0;
    let mut entries: Vec<(Entity, u64, PhysicsBody)> = query
        .iter_mut()
        .map(|(entity, id, body)| (entity, id.0, body.clone()))
        .collect();
    entries.sort_by_key(|(_, id, _)| *id);

    for (entity, id, mut body) in entries {
        // Game rule: the stair top switches to the upper layer, the stair
        // bottom switches back to the ground layer.
        let old_layer = body.layer;
        let current_surface = field.height_at(old_layer, body.position);
        if let Some(target) =
            scenario::layer_transition_for(old_layer, body.position, current_surface)
        {
            body.layer = target;
            if body.layers == old_layer.bit() {
                body.layers = target.bit();
                if body.mask == old_layer.bit() {
                    body.mask = target.bit();
                }
            }
            stats.layer_transitions += 1;
            debug!(
                "game height rule: body id={} switched layer {:?} -> {:?}",
                id, old_layer, target
            );
        }

        let surface = field.height_at(body.layer, body.position);
        if body.grounded && surface > body.foot_y + rules.step_up + 1.0e-4 {
            // Game rule: a surface above the step threshold is not climbed.
            body.vertical_velocity = 0.0;
            body.grounded = true;
            debug!(
                "game height rule: body id={} blocked by step threshold surface={} foot={}",
                id, surface, body.foot_y
            );
        } else if body.grounded {
            // Ask the height field: is there a surface under the feet within
            // the game's step-up / step-down allowances?
            let probe_origin = body.foot_y + rules.step_up;
            let max_probe = rules.step_up + rules.step_down;
            let support = field.support_below(
                LayerMask::from_layer(body.layer),
                body.position,
                probe_origin,
                max_probe,
            );
            match support {
                Some(support) => {
                    body.foot_y =
                        smoothing_step(body.foot_y, support.height, rules.smoothing_rate, dt);
                    body.vertical_velocity = 0.0;
                    body.grounded = true;
                }
                None => {
                    // Nothing under the feet within range: the game decides
                    // this is a fall.
                    body.grounded = false;
                    let (new_y, new_vy) =
                        gravity_integrate(body.foot_y, body.vertical_velocity, rules.gravity, dt);
                    body.foot_y = new_y.max(surface);
                    body.vertical_velocity = new_vy;
                }
            }
        } else {
            // Falling: integrate gravity and ask the height field which layer
            // has support below. A character stepping off a staircase or a
            // platform falls onto the ground layer instead of hanging in air.
            let playable_layers = LayerMask::from_layer(scenario::layer_ground())
                .union(LayerMask::from_layer(scenario::layer_upper()));
            let landing = field.support_below(
                playable_layers,
                body.position,
                body.foot_y,
                rules.fall_probe_distance,
            );
            let (new_y, new_vy) =
                gravity_integrate(body.foot_y, body.vertical_velocity, rules.gravity, dt);
            if let Some(landing) = landing {
                if new_y <= landing.height {
                    body.foot_y = landing.height;
                    body.vertical_velocity = 0.0;
                    body.grounded = true;
                    if landing.layer != body.layer {
                        let old_layer = body.layer;
                        body.layer = landing.layer;
                        if body.layers == old_layer.bit() {
                            body.layers = landing.layer.bit();
                            if body.mask == old_layer.bit() {
                                body.mask = landing.layer.bit();
                            }
                        }
                        stats.layer_transitions += 1;
                        debug!(
                            "game height rule: body id={} landed on layer {:?} after fall",
                            id, landing.layer
                        );
                    }
                    stats.landings += 1;
                    debug!(
                        "game height rule: body id={} landed at y={} on layer {:?}",
                        id, landing.height, body.layer
                    );
                } else {
                    body.foot_y = new_y;
                    body.vertical_velocity = new_vy;
                }
            } else {
                // Nothing below at all: keep falling.
                body.foot_y = new_y;
                body.vertical_velocity = new_vy;
            }
        }

        if let Ok((_, _, mut component)) = query.get_mut(entity) {
            component.foot_y = body.foot_y;
            component.vertical_velocity = body.vertical_velocity;
            component.grounded = body.grounded;
            component.layer = body.layer;
            component.layers = body.layers;
            component.mask = body.mask;
        }
    }
}
