//! Helpers shared by engine systems for stable-order body gathering.

use crate::components::{PhysicsBody, StableId};
use bevy::prelude::{Entity, Query};
use dynamics::{BodyId, DynamicBody};

/// Snapshot of one body while it is simulated outside the ECS borrow.
pub struct BodyEntry {
    pub entity: Entity,
    pub stable_id: u64,
    pub body: PhysicsBody,
}

/// Collect bodies into deterministic ascending stable-id order.
pub fn gather_bodies(query: &mut Query<(Entity, &StableId, &mut PhysicsBody)>) -> Vec<BodyEntry> {
    let mut entries: Vec<BodyEntry> = query
        .iter_mut()
        .map(|(entity, id, body)| BodyEntry {
            entity,
            stable_id: id.0,
            body: body.clone(),
        })
        .collect();
    entries.sort_by_key(|entry| entry.stable_id);
    entries
}

/// Convert gathered snapshots into dynamics bodies with matching ids.
pub fn to_dynamic_bodies(entries: &[BodyEntry]) -> Vec<DynamicBody> {
    entries
        .iter()
        .map(|entry| entry.body.to_dynamic_body(BodyId(entry.stable_id)))
        .collect()
}

/// Write simulated dynamic bodies back to their ECS components by stable id.
pub fn write_back(
    query: &mut Query<(Entity, &StableId, &mut PhysicsBody)>,
    entries: &[BodyEntry],
    simulated: &[DynamicBody],
) {
    for entry in entries {
        let Some(body) = simulated.iter().find(|body| body.id.0 == entry.stable_id) else {
            continue;
        };
        if let Ok((_, _, mut component)) = query.get_mut(entry.entity) {
            component.write_from_dynamic(body);
        }
    }
}

/// Resolve a `BodyRef` into an entity id.
pub fn resolve_body_entity(
    query: &mut Query<(Entity, &StableId, &mut PhysicsBody)>,
    selector: crate::messages::BodyRef,
) -> Option<Entity> {
    use crate::messages::BodyRef;
    match selector {
        BodyRef::Entity(entity) => {
            if query.get(entity).is_ok() {
                Some(entity)
            } else {
                None
            }
        }
        BodyRef::StableId(id) => query
            .iter()
            .find(|(_, stable, _)| stable.0 == id)
            .map(|(entity, _, _)| entity),
    }
}
