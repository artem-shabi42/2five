//! Deterministic overlap separation and circle-circle response.

use crate::components::{PhysicsBody, StableId};
use crate::resources::{EngineStats, PhysicsSettings};
use crate::systems::util::{gather_bodies, to_dynamic_bodies, write_back};
use bevy::prelude::*;
use logging::debug;

pub fn resolve_overlaps(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    settings: Res<PhysicsSettings>,
    mut stats: ResMut<EngineStats>,
) {
    let entries = gather_bodies(&mut query);
    let mut simulated = to_dynamic_bodies(&entries);
    let contacts = dynamics::resolve_body_pairs(
        &mut simulated,
        settings.collision_iterations,
        settings.restitution,
    );
    write_back(&mut query, &entries, &simulated);
    if !contacts.is_empty() {
        stats.last_collision_count += contacts.len();
        debug!("resolved {} circle-circle contact(s)", contacts.len());
    }
}
