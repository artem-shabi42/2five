//! Vertical height smoothing, step-up checks and layer transitions.

use crate::components::{PhysicsBody, StableId};
use crate::resources::{EngineStats, HeightMap, HeightSettings};
use crate::systems::util::gather_bodies;
use bevy::prelude::*;
use height::{step_vertical, HeightState};
use logging::debug;

pub fn update_heights(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    heights: Res<HeightMap>,
    settings: Res<HeightSettings>,
    time: Res<Time<Fixed>>,
    mut stats: ResMut<EngineStats>,
) {
    let dt = time.timestep().as_secs_f32().max(0.0);
    let entries = gather_bodies(&mut query);
    for entry in &entries {
        let mut state = HeightState {
            layer: entry.body.layer,
            foot_y: entry.body.foot_y,
            vertical_velocity: entry.body.vertical_velocity,
            grounded: entry.body.grounded,
        };
        let old_layer = entry.body.layer;
        let outcome = step_vertical(&heights.0, &mut state, entry.body.position, dt, &settings.0);
        if let Ok((_, _, mut body)) = query.get_mut(entry.entity) {
            body.layer = state.layer;
            if body.layers == old_layer.bit() {
                body.layers = state.layer.bit();
                if body.mask == old_layer.bit() {
                    body.mask = state.layer.bit();
                }
            }
            body.foot_y = state.foot_y;
            body.vertical_velocity = state.vertical_velocity;
            body.grounded = state.grounded;
        }
        if let Some(target) = outcome.transitioned {
            stats.last_layer_transitions += 1;
            debug!(
                "body id={} transitioned to layer {:?} at height {}",
                entry.stable_id, target, outcome.height
            );
        }
        if outcome.blocked {
            stats.last_step_blocks += 1;
            debug!(
                "body id={} blocked by step-up threshold target_height={}",
                entry.stable_id, outcome.target_height
            );
        }
    }
}
