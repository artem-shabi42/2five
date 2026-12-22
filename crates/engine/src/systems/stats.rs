//! Tick finalization and statistics.

use crate::components::{PhysicsBody, StableId, StaticCollision};
use crate::resources::EngineStats;
use bevy::prelude::*;
use logging::debug;

pub fn finalize_tick(
    mut stats: ResMut<EngineStats>,
    bodies: Query<&StableId, With<PhysicsBody>>,
    prisms: Query<&StaticCollision>,
) {
    stats.fixed_ticks += 1;
    stats.body_count = bodies.iter().count();
    stats.prism_count = prisms.iter().count();
    if stats.fixed_ticks.is_multiple_of(60) {
        debug!(
            "tick={} bodies={} prisms={} collisions={}",
            stats.fixed_ticks, stats.body_count, stats.prism_count, stats.last_collision_count
        );
    }
}
