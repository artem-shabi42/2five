//! Layer-filtered swept movement against static prisms.

use crate::components::{PhysicsBody, StableId, StaticCollision};
use crate::resources::{EngineStats, PhysicsSettings};
use crate::systems::util::{gather_bodies, to_dynamic_bodies, write_back};
use bevy::prelude::*;
use logging::debug;

fn clamped_dt(dt: f32, settings: &PhysicsSettings) -> f32 {
    dt.clamp(0.0, settings.max_timestep.max(0.0))
}

pub fn move_bodies(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    prisms_query: Query<&StaticCollision>,
    time: Res<Time<Fixed>>,
    settings: Res<PhysicsSettings>,
    mut stats: ResMut<EngineStats>,
) {
    let dt = clamped_dt(time.timestep().as_secs_f32(), &settings);
    let mut prisms: Vec<dynamics::StaticPrism> = prisms_query.iter().map(|c| c.0.clone()).collect();
    prisms.sort_by_key(|prism| prism.id);

    let entries = gather_bodies(&mut query);
    let mut simulated = to_dynamic_bodies(&entries);
    let mut hit_count = 0;
    for (entry, body) in entries.iter().zip(simulated.iter_mut()) {
        let step_up = if entry.body.grounded {
            settings.step_up.max(0.0)
        } else {
            0.0
        };
        let hits = dynamics::step_dynamic_against_static_with_step_up(body, dt, &prisms, step_up);
        if !hits.is_empty() {
            hit_count += hits.len();
            debug!(
                "body id={} hit {} static prism(s), pos={:?}",
                body.id.0,
                hits.len(),
                body.position
            );
        }
    }
    write_back(&mut query, &entries, &simulated);
    stats.last_collision_count += hit_count;
}
