//! Separate gravity system for entities marked with `Gravity`.

use crate::components::{Gravity, PhysicsBody, StableId};
use crate::resources::{HeightMap, PhysicsSettings};
use bevy::prelude::*;
use collision::LayerMask;
use height::gravity_integrate;
use logging::debug;

fn clamped_dt(dt: f32, settings: &PhysicsSettings) -> f32 {
    dt.clamp(0.0, settings.max_timestep.max(0.0))
}

/// Integrate vertical velocity and position for airborne bodies carrying the
/// `Gravity` marker. Gravity is vacuum physics: mass and air drag are ignored.
/// The collider follows layers/prisms only through the height field; there is
/// no instant vertical snap to a lower surface.
pub fn apply_gravity(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody, Option<&Gravity>)>,
    heights: Res<HeightMap>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
    mut stats: ResMut<crate::resources::EngineStats>,
) {
    let dt = clamped_dt(time.timestep().as_secs_f32(), &settings);
    if dt <= 0.0 {
        return;
    }
    let mut entries: Vec<(Entity, u64, PhysicsBody, bool)> = query
        .iter_mut()
        .map(|(entity, id, body, gravity)| (entity, id.0, body.clone(), gravity.is_some()))
        .collect();
    entries.sort_by_key(|(_, id, _, _)| *id);

    for (entity, id, mut body, has_gravity) in entries {
        if !has_gravity || body.grounded {
            continue;
        }
        let old_foot = body.foot_y;
        let (new_y, new_velocity) =
            gravity_integrate(old_foot, body.vertical_velocity, settings.gravity, dt);
        let travel = (old_foot - new_y).max(0.0);
        let mask = if body.mask.is_empty() {
            LayerMask::ALL
        } else {
            body.mask
        };
        let landing = heights
            .0
            .support_below(mask, body.position, old_foot, travel + 1.0e-3);
        if let Some(support) = landing {
            if new_y <= support.height + 1.0e-4 {
                body.foot_y = support.height;
                body.vertical_velocity = 0.0;
                body.grounded = true;
                body.layer = support.layer;
                stats.last_landings += 1;
                debug!(
                    "gravity id={} landed on layer={:?} y={} after falling from {}",
                    id, support.layer, support.height, old_foot
                );
            } else {
                body.foot_y = new_y;
                body.vertical_velocity = new_velocity;
            }
        } else {
            body.foot_y = new_y;
            body.vertical_velocity = new_velocity;
        }
        if let Ok((_, _, mut component, _)) = query.get_mut(entity) {
            component.foot_y = body.foot_y;
            component.vertical_velocity = body.vertical_velocity;
            component.grounded = body.grounded;
            component.layer = body.layer;
        }
    }
}
