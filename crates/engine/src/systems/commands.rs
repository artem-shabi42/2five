//! Systems that apply queued ECS messages in deterministic order.

use crate::components::{Gravity, PhysicsBody, StableId, StaticCollision, SurfaceState};
use crate::messages::{ApplyImpulse, Explode, MoveBody, SpawnBody, SpawnPrism, TransitionLayer};
use crate::resources::{EngineStats, HeightMap, NextStableId, PhysicsSettings};
use crate::systems::util::{gather_bodies, resolve_body_entity, to_dynamic_bodies, write_back};
use bevy::prelude::*;
use collision::{LayerFilter, LayerId, LayerMask};
use dynamics::{Explosion, PrismId, StaticPrism};
use glam::Vec2;
use height::LayerBands;
use logging::{debug, warn};

pub fn apply_spawn_bodies(
    mut commands: Commands,
    mut reader: MessageReader<SpawnBody>,
    mut next_id: ResMut<NextStableId>,
    heights: Res<HeightMap>,
    settings: Res<PhysicsSettings>,
) {
    let bands = settings.layer_bands();
    for request in reader.read() {
        let id = next_id.next_body;
        next_id.next_body += 1;
        let mut body = if request.kinematic {
            PhysicsBody::kinematic(
                request.position,
                request.radius,
                request.height,
                request.layer,
            )
        } else {
            PhysicsBody::dynamic(
                request.position,
                request.radius,
                request.height,
                request.mass,
                request.layer,
            )
        };
        body.velocity = request.velocity;
        body.mass = request.mass.max(1.0e-6);
        body.foot_y = request.foot_y;
        body.damping = request.damping.max(0.0);
        body.grounded = request.grounded;
        body.mask = request.mask.unwrap_or(LayerMask::ALL);
        body.layers_override = request.layers;
        body.refresh_membership(&bands);
        let layers = body.layers;
        let mut state = SurfaceState::from_body(&body);
        if body.grounded {
            state.material = heights.0.surface_material(body.layer, body.position);
        }
        let mut entity = commands.spawn((StableId(id), body, state));
        if request.gravity {
            entity.insert(Gravity);
        }
        debug!(
            "spawned body id={} layer={:?} layers={} kinematic={} gravity={} pos={:?}",
            id,
            request.layer,
            layers.bits(),
            request.kinematic,
            request.gravity,
            request.position
        );
    }
}

pub fn apply_spawn_prisms(
    mut commands: Commands,
    mut reader: MessageReader<SpawnPrism>,
    mut next_id: ResMut<NextStableId>,
) {
    for request in reader.read() {
        let id = next_id.next_prism;
        next_id.next_prism += 1;
        let layers = request
            .layers
            .unwrap_or_else(|| LayerMask::from_layer(request.layer));
        let mask = request.mask.unwrap_or(layers);
        let prism = StaticPrism::new(
            PrismId(id),
            request.footprint,
            request.interval,
            LayerFilter::from_layers(layers, mask),
        );
        commands.spawn(StaticCollision(prism));
        debug!(
            "spawned prism id={} layer={:?} center={:?}",
            id, request.layer, request.footprint.center
        );
    }
}

pub fn apply_moves(
    mut reader: MessageReader<MoveBody>,
    heights: Res<HeightMap>,
    settings: Res<PhysicsSettings>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    mut surfaces: Query<&mut SurfaceState>,
) {
    let bands = settings.layer_bands();
    for request in reader.read() {
        let Some(entity) = resolve_body_entity(&mut query, request.body) else {
            warn!("move target {:?} not found", request.body);
            continue;
        };
        let Ok((_, id, mut body)) = query.get_mut(entity) else {
            continue;
        };
        body.position = request.position;
        let foot_y = request.foot_y.unwrap_or_else(|| {
            default_foot_y(&heights, &bands, body.layer, request.position)
        });
        body.foot_y = foot_y;
        body.vertical_velocity = 0.0;
        body.grounded = true;
        refresh_move_membership(&mut body, &bands);
        if request.clear_velocity {
            body.velocity = Vec2::ZERO;
        }
        if let Ok(mut state) = surfaces.get_mut(entity) {
            write_command_surface_state(&heights, &body, &mut state);
        }
        debug!(
            "moved body id={} pos={:?} foot_y={}",
            id.0, body.position, body.foot_y
        );
    }
}

fn default_foot_y(
    heights: &HeightMap,
    bands: &LayerBands,
    layer: LayerId,
    position: Vec2,
) -> f32 {
    let height = heights.0.height_at(layer, position);
    let (band_min, _) = bands.band(layer);
    if height < band_min {
        band_min
    } else {
        height
    }
}

fn write_command_surface_state(
    heights: &HeightMap,
    body: &PhysicsBody,
    state: &mut SurfaceState,
) {
    state.collision_y = body.foot_y;
    state.visual_y = if body.grounded {
        heights.0.visual_height_at(body.layer, body.position)
    } else {
        body.foot_y
    };
    state.layer = body.layer;
    state.layers = body.layers;
    state.grounded = body.grounded;
    state.material = if body.grounded {
        heights.0.surface_material(body.layer, body.position)
    } else {
        Default::default()
    };
}

/// MoveBody never changes the primary layer, so keep that layer in the
/// refreshed membership even when a new foot height falls in another band.
fn refresh_move_membership(body: &mut PhysicsBody, bands: &LayerBands) {
    body.layers = body
        .layers_override
        .unwrap_or_else(|| bands.layers_for_interval(&body.interval()))
        .union(body.layer.bit());
}

pub fn apply_layer_transitions(
    mut reader: MessageReader<TransitionLayer>,
    heights: Res<HeightMap>,
    settings: Res<PhysicsSettings>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    mut surfaces: Query<&mut SurfaceState>,
) {
    let bands = settings.layer_bands();
    for request in reader.read() {
        let Some(entity) = resolve_body_entity(&mut query, request.body) else {
            warn!("layer transition target {:?} not found", request.body);
            continue;
        };
        let Ok((_, id, mut body)) = query.get_mut(entity) else {
            continue;
        };
        let target_position = request.position.unwrap_or(body.position);
        let old_layer = body.layer;
        let target_y = request.foot_y.unwrap_or_else(|| {
            default_foot_y(&heights, &bands, request.target_layer, target_position)
        });
        body.position = target_position;
        body.layer = request.target_layer;
        body.foot_y = target_y;
        // Explicit transitions replace any stale multi-layer override with
        // membership derived from the new interval on the target layer.
        body.layers_override = None;
        body.layers = bands
            .layers_for_interval(&body.interval())
            .union(request.target_layer.bit());
        if body.mask == old_layer.bit() {
            body.mask = request.target_layer.bit();
        }
        body.vertical_velocity = 0.0;
        body.grounded = true;
        if request.clear_velocity {
            body.velocity = Vec2::ZERO;
        }
        if let Ok(mut state) = surfaces.get_mut(entity) {
            write_command_surface_state(&heights, &body, &mut state);
        }
        debug!(
            "transitioned body id={} from={:?} to={:?} layers={} pos={:?}",
            id.0,
            old_layer,
            request.target_layer,
            body.layers.bits(),
            body.position
        );
    }
}

pub fn apply_impulses(
    mut reader: MessageReader<ApplyImpulse>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
) {
    for request in reader.read() {
        let Some(entity) = resolve_body_entity(&mut query, request.body) else {
            warn!("impulse target {:?} not found", request.body);
            continue;
        };
        let Ok((_, id, mut body)) = query.get_mut(entity) else {
            continue;
        };
        let inv_mass = body.inv_mass();
        if inv_mass > 0.0 {
            body.velocity += request.impulse * inv_mass;
            debug!(
                "applied impulse to body id={} impulse={:?} velocity={:?}",
                id.0, request.impulse, body.velocity
            );
        } else {
            debug!("ignored impulse on immovable body id={}", id.0);
        }
    }
}

pub fn apply_explosions(
    mut reader: MessageReader<Explode>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
    mut stats: ResMut<EngineStats>,
) {
    for request in reader.read() {
        let layers = request
            .layers
            .unwrap_or_else(|| LayerMask::from_layer(request.layer));
        let mask = request.mask.unwrap_or(layers);
        let explosion = Explosion::new(
            request.center,
            request.radius,
            request.strength,
            LayerFilter::from_layers(layers, mask),
            request.vertical,
        );
        let entries = gather_bodies(&mut query);
        let mut simulated = to_dynamic_bodies(&entries);
        let hits = dynamics::apply_explosion(&mut simulated, &explosion);
        write_back(&mut query, &entries, &simulated);
        stats.last_explosion_hits = hits.len();
        debug!(
            "explosion center={:?} layer={:?} radius={} hits={}",
            request.center,
            request.layer,
            request.radius,
            hits.len()
        );
    }
}
