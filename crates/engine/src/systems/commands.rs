//! Systems that apply queued ECS messages in deterministic order.

use crate::components::{PhysicsBody, StableId, StaticCollision};
use crate::messages::{
    ApplyImpulse, Explode, SpawnBody, SpawnPrism, TeleportBody, TransitionLayer,
};
use crate::resources::{EngineStats, HeightMap, NextStableId};
use crate::systems::util::{gather_bodies, resolve_body_entity, to_dynamic_bodies, write_back};
use bevy::prelude::*;
use collision::{LayerFilter, LayerMask};
use dynamics::{Explosion, PrismId, StaticPrism};
use glam::Vec2;
use height::HeightState;
use logging::{debug, warn};

pub fn apply_spawn_bodies(
    mut commands: Commands,
    mut reader: MessageReader<SpawnBody>,
    mut next_id: ResMut<NextStableId>,
) {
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
        body.foot_y = request.foot_y;
        body.damping = request.damping;
        let layers = request.layers.unwrap_or_else(|| request.layer.bit());
        body.layers = layers;
        body.mask = request.mask.unwrap_or(layers);
        let mut entity = commands.spawn((StableId(id), body));
        if let Some(intent) = request.move_intent {
            entity.insert(intent);
        }
        debug!(
            "spawned body id={} layer={:?} kinematic={} pos={:?}",
            id, request.layer, request.kinematic, request.position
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

pub fn apply_teleports(
    mut reader: MessageReader<TeleportBody>,
    heights: Res<HeightMap>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
) {
    for request in reader.read() {
        let Some(entity) = resolve_body_entity(&mut query, request.body) else {
            warn!("teleport target {:?} not found", request.body);
            continue;
        };
        let Ok((_, id, mut body)) = query.get_mut(entity) else {
            continue;
        };
        body.position = request.position;
        let foot_y = request
            .foot_y
            .unwrap_or_else(|| heights.0.height_at(body.layer, request.position));
        body.foot_y = foot_y;
        body.vertical_velocity = 0.0;
        body.grounded = true;
        if request.clear_velocity {
            body.velocity = Vec2::ZERO;
        }
        debug!(
            "teleported body id={} pos={:?} foot_y={}",
            id.0, body.position, body.foot_y
        );
    }
}

pub fn apply_layer_transitions(
    mut reader: MessageReader<TransitionLayer>,
    heights: Res<HeightMap>,
    mut query: Query<(Entity, &StableId, &mut PhysicsBody)>,
) {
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
        let mut state = HeightState {
            layer: body.layer,
            foot_y: body.foot_y,
            vertical_velocity: body.vertical_velocity,
            grounded: body.grounded,
        };
        height::teleport(
            &mut state,
            &heights.0,
            request.target_layer,
            target_position,
            request.foot_y,
        );
        body.position = target_position;
        body.layer = state.layer;
        if body.layers == old_layer.bit() {
            body.layers = state.layer.bit();
            if body.mask == old_layer.bit() {
                body.mask = state.layer.bit();
            }
        }
        body.foot_y = state.foot_y;
        body.vertical_velocity = 0.0;
        body.grounded = true;
        if request.clear_velocity {
            body.velocity = Vec2::ZERO;
        }
        debug!(
            "transitioned body id={} from={:?} to={:?} pos={:?}",
            id.0, old_layer, request.target_layer, body.position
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
