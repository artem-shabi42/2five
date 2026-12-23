//! Ground friction and viscosity applied directly to body velocity.

use crate::components::{PhysicsBody, StableId, SurfaceState};
use crate::resources::PhysicsSettings;
use bevy::prelude::*;
use logging::debug;

fn clamped_dt(dt: f32, settings: &PhysicsSettings) -> f32 {
    dt.clamp(0.0, settings.max_timestep.max(0.0))
}

/// Apply surface friction and viscosity to grounded bodies.
///
/// Input is game-owned: this system never reads input or MoveIntent. It only
/// changes `PhysicsBody.velocity` directly using the current `SurfaceState`
/// material, so the next movement step uses the slowed velocity.
pub fn apply_surface_forces(
    mut query: Query<(&StableId, &mut PhysicsBody, &SurfaceState)>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
) {
    let dt = clamped_dt(time.timestep().as_secs_f32(), &settings);
    if dt <= 0.0 {
        return;
    }

    for (id, mut body, state) in &mut query {
        if !body.grounded || !state.grounded {
            continue;
        }
        let before = body.velocity;
        body.velocity = dynamics::apply_surface_forces(
            body.velocity,
            body.mass,
            state.material,
            settings.gravity,
            dt,
        );
        if (body.velocity - before).length_squared() > 1.0e-12 {
            debug!(
                "surface id={} material={:?} velocity {:?} -> {:?}",
                id.0, state.material, before, body.velocity
            );
        }
    }
}
