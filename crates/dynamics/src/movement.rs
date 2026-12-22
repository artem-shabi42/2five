//! Layer-filtered swept movement, sliding and static depenetration.

use crate::body::{DynamicBody, PrismId, StaticPrism};
use collision::{circle_obb_contact, sweep_circle_vs_obb, LayerFilter};
use glam::Vec2;
use height::VerticalInterval;

const SLIDE_ITERATIONS: u32 = 4;
const SURFACE_EPS: f32 = 1.0e-4;

/// A contact hit against a static prism during movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveHit {
    pub prism_id: PrismId,
    pub toi: f32,
    pub point: Vec2,
    pub normal: Vec2,
}

/// Result of swept sliding movement.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveResult {
    pub position: Vec2,
    pub velocity: Vec2,
    pub hits: Vec<MoveHit>,
}

/// Push a circle out of any static prisms it already overlaps.
pub fn depenetrate_circle_from_static(
    position: &mut Vec2,
    radius: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
) -> usize {
    let mut count = 0;
    for _ in 0..2 {
        let mut any = false;
        for prism in prisms {
            if !prism.collides_with(filter, interval) {
                continue;
            }
            let Some(contact) = circle_obb_contact(*position, radius, &prism.footprint) else {
                continue;
            };
            *position += contact.normal * (contact.depth + SURFACE_EPS);
            count += 1;
            any = true;
        }
        if !any {
            break;
        }
    }
    count
}

/// Sweep a circle along `velocity * dt` against static prisms and slide along
/// contacted surfaces. Layer filtering happens before every sweep.
pub fn move_circle_sliding(
    start: Vec2,
    radius: f32,
    velocity: Vec2,
    dt: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
) -> MoveResult {
    let dt = dt.clamp(0.0, 0.1);
    let mut position = start;
    depenetrate_circle_from_static(&mut position, radius, filter, interval, prisms);
    let mut velocity = velocity;
    let mut remaining = velocity * dt;
    let mut hits = Vec::new();

    for _ in 0..SLIDE_ITERATIONS {
        if remaining.length_squared() < 1.0e-12 {
            break;
        }
        let mut earliest: Option<(f32, PrismId, collision::SweepHit, &StaticPrism)> = None;
        for prism in prisms {
            if !prism.collides_with(filter, interval) {
                continue;
            }
            let Some(hit) = sweep_circle_vs_obb(position, radius, remaining, &prism.footprint)
            else {
                continue;
            };
            let better = match earliest {
                None => true,
                Some((best_toi, best_id, _, _)) => {
                    hit.toi < best_toi - 1.0e-6
                        || ((hit.toi - best_toi).abs() <= 1.0e-6 && prism.id < best_id)
                }
            };
            if better {
                earliest = Some((hit.toi, prism.id, hit, prism));
            }
        }

        let Some((toi, prism_id, hit, prism)) = earliest else {
            position += remaining;
            break;
        };
        let _ = prism;

        let toi = toi.clamp(0.0, 1.0);
        position += remaining * toi;
        let normal_velocity = velocity.dot(hit.normal);
        if normal_velocity < 0.0 {
            velocity -= hit.normal * normal_velocity;
        }
        let leftover = remaining * (1.0 - toi);
        let normal_leftover = leftover.dot(hit.normal);
        remaining = if normal_leftover < 0.0 {
            leftover - hit.normal * normal_leftover
        } else {
            leftover
        };
        position += hit.normal * SURFACE_EPS;
        hits.push(MoveHit {
            prism_id,
            toi,
            point: hit.point + hit.normal * SURFACE_EPS,
            normal: hit.normal,
        });
        if toi >= 1.0 - 1.0e-5 {
            break;
        }
        remaining += hit.normal * SURFACE_EPS;
    }

    MoveResult {
        position,
        velocity,
        hits,
    }
}

/// Advance one body against static prisms, applying damping after movement.
pub fn step_dynamic_against_static(
    body: &mut DynamicBody,
    dt: f32,
    prisms: &[StaticPrism],
) -> Vec<MoveHit> {
    let dt = dt.clamp(0.0, 0.1);
    let result = move_circle_sliding(
        body.position,
        body.radius,
        body.velocity,
        dt,
        body.filter,
        body.interval,
        prisms,
    );
    body.position = result.position;
    body.velocity = result.velocity;
    if !body.kinematic && body.damping > 0.0 {
        let factor = (1.0 - body.damping * dt).max(0.0);
        body.velocity *= factor;
    }
    result.hits
}
