//! Height-layer support resolution, layer membership and `SurfaceState`.

use crate::components::{PhysicsBody, StableId, SurfaceState};
use crate::resources::{HeightMap, PhysicsSettings};
use bevy::prelude::*;
use collision::LayerMask;
use height::SurfaceMaterial;
use logging::debug;

/// Resolve grounded support, derive layer membership from collider height
/// bands, and write collision/model heights for other systems.
pub fn resolve_support(
    mut query: Query<(Entity, &StableId, &mut PhysicsBody, &mut SurfaceState)>,
    heights: Res<HeightMap>,
    settings: Res<PhysicsSettings>,
) {
    let bands = settings.layer_bands();
    let mut entries: Vec<(Entity, u64, PhysicsBody, SurfaceState)> = query
        .iter_mut()
        .map(|(entity, id, body, state)| (entity, id.0, body.clone(), state.clone()))
        .collect();
    entries.sort_by_key(|(_, id, _, _)| *id);

    for (entity, id, mut body, mut state) in entries {
        let old_grounded = body.grounded;
        let old_layer = body.layer;
        let mut material = SurfaceMaterial::default();
        let mut support_layer = body.layer;

        if body.grounded {
            let step_up = settings.step_up.max(0.0);
            let step_down = settings.step_down.max(0.0);
            let probe_origin = body.foot_y + step_up;
            let max_distance = step_up + step_down + 1.0e-3;
            let mask = if body.mask.is_empty() {
                LayerMask::ALL
            } else {
                body.mask
            };
            match heights
                .0
                .support_below(mask, body.position, probe_origin, max_distance)
            {
                Some(support) => {
                    let climb = support.height - body.foot_y;
                    let drop = body.foot_y - support.height;
                    if climb <= step_up + 1.0e-4 && drop <= step_down + 1.0e-4 {
                        body.foot_y = support.height;
                        body.vertical_velocity = 0.0;
                        body.grounded = true;
                        support_layer = support.layer;
                        material = support.material;
                    } else {
                        body.grounded = false;
                    }
                }
                None => {
                    body.grounded = false;
                }
            }
        }

        let derived = bands.layers_for_interval(&body.interval());
        body.layers = body.layers_override.unwrap_or(derived);
        if body.grounded {
            body.layer = support_layer;
        } else if body.layers_override.is_none() {
            body.layer = body.layers.first_layer();
        }

        let visual_y = if body.grounded {
            heights.0.visual_height_at(support_layer, body.position)
        } else {
            body.foot_y
        };
        state.collision_y = body.foot_y;
        state.visual_y = visual_y;
        state.layer = body.layer;
        state.layers = body.layers;
        state.grounded = body.grounded;
        state.material = material;

        if old_grounded != body.grounded || old_layer != body.layer {
            debug!(
                "support id={} grounded={} layer={:?} layers={} collision_y={} visual_y={}",
                id,
                body.grounded,
                body.layer,
                body.layers.bits(),
                body.foot_y,
                visual_y
            );
        }

        if let Ok((_, _, mut component, mut surface)) = query.get_mut(entity) {
            component.foot_y = body.foot_y;
            component.vertical_velocity = body.vertical_velocity;
            component.grounded = body.grounded;
            component.layer = body.layer;
            component.layers = body.layers;
            *surface = state;
        }
    }
}
