//! Height-layer support resolution, layer membership and `SurfaceState`.

use crate::components::{PhysicsBody, StableId, SurfaceState};
use crate::resources::{HeightMap, PhysicsSettings};
use bevy::prelude::*;
use collision::{LayerId, LayerMask};
use height::{LayerBands, SurfaceMaterial};
use logging::debug;

/// Layers whose band top lies exactly at `foot_y`, allowing a supported
/// collider that sits on a band boundary to keep interacting with the layer
/// below its derived membership.
fn boundary_layer_mask(bands: &LayerBands, foot_y: f32) -> LayerMask {
    let mut mask = LayerMask::EMPTY;
    for index in 0..bands.layer_count {
        let layer = LayerId(index);
        let (_, top) = bands.band(layer);
        if top.is_finite() && (foot_y - top).abs() <= 1.0e-4 {
            mask = mask.union(layer.bit());
        }
    }
    mask
}

/// Resolve grounded support, derive layer membership from collider height
/// bands, and write collision/model heights for other systems.
pub fn resolve_support(
    mut query: Query<(&StableId, &mut PhysicsBody, &mut SurfaceState)>,
    heights: Res<HeightMap>,
    settings: Res<PhysicsSettings>,
) {
    let bands = settings.layer_bands();
    for (id, mut body, mut state) in &mut query {
        let old_grounded = body.grounded;
        let old_layer = body.layer;
        let mut material = SurfaceMaterial::default();
        let mut support_layer = body.layer;

        if body.grounded {
            let step_up = settings.step_up.max(0.0);
            let step_down = settings.step_down.max(0.0);
            let probe_origin = body.foot_y + step_up;
            let max_distance = step_up + step_down + 1.0e-3;
            let mask = body.interaction_layers();
            let mut support =
                heights
                    .0
                    .support_below(mask, body.position, probe_origin, max_distance);
            if support.is_none() && body.layers_override.is_none() {
                // A collider standing on the top boundary of a band can be
                // supported by a surface on that lower layer even though its
                // interval already derives membership in the next band.
                let boundary = boundary_layer_mask(&bands, body.foot_y).intersection(body.mask);
                if !boundary.is_empty() {
                    support = heights.0.support_below(
                        mask.union(boundary),
                        body.position,
                        probe_origin,
                        max_distance,
                    );
                }
            }
            match support {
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
        let mut layers = body.layers_override.unwrap_or(derived);
        if body.grounded && !layers.contains(support_layer) {
            layers = layers.union(support_layer.bit());
        }
        body.layers = layers;
        if body.grounded {
            body.layer = support_layer;
        } else if body.layers_override.is_none() {
            body.layer = body.layers.first_layer();
        }
        if !body.layers.contains(body.layer) {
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
                id.0,
                body.grounded,
                body.layer,
                body.layers.bits(),
                body.foot_y,
                visual_y
            );
        }
    }
}
