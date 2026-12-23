//! Separate gravity system for entities marked with `Gravity`.

use crate::components::{Gravity, PhysicsBody, StableId};
use crate::resources::{HeightMap, PhysicsSettings};
use bevy::prelude::*;
use height::{gravity_integrate, VerticalInterval};
use logging::debug;

fn clamped_dt(dt: f32, settings: &PhysicsSettings) -> f32 {
    dt.clamp(0.0, settings.max_timestep.max(0.0))
}

/// Integrate vertical velocity and position for airborne bodies carrying the
/// `Gravity` marker. Gravity is vacuum physics: mass and air drag are ignored.
/// The collider follows layers/prisms only through the height field; there is
/// no instant vertical snap to a lower surface.
pub fn apply_gravity(
    mut query: Query<(&StableId, &mut PhysicsBody, Option<&Gravity>)>,
    heights: Res<HeightMap>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
    mut stats: ResMut<crate::resources::EngineStats>,
) {
    let dt = clamped_dt(time.timestep().as_secs_f32(), &settings);
    if dt <= 0.0 {
        return;
    }
    let bands = settings.layer_bands();

    for (id, mut body, gravity) in &mut query {
        if gravity.is_none() || body.grounded {
            continue;
        }
        let old_foot = body.foot_y;
        let (new_y, new_velocity) =
            gravity_integrate(old_foot, body.vertical_velocity, settings.gravity, dt);
        let travel = (old_foot - new_y).max(0.0);
        // Include layers the collider enters during this vertical step so a
        // landing surface at a band boundary is visible.
        let swept = VerticalInterval::new(old_foot.min(new_y), old_foot.max(new_y) + body.height);
        let swept_layers = bands.layers_for_interval(&swept);
        let mask = body
            .interaction_layers()
            .union(swept_layers.intersection(body.mask));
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
                    id.0, support.layer, support.height, old_foot
                );
            } else {
                body.foot_y = new_y;
                body.vertical_velocity = new_velocity;
            }
        } else {
            body.foot_y = new_y;
            body.vertical_velocity = new_velocity;
        }
    }
}
