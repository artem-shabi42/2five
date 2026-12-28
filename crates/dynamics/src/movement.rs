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

fn prism_blocks(
    prism: &StaticPrism,
    filter: LayerFilter,
    interval: VerticalInterval,
    step_up: f32,
) -> bool {
    if !prism.collides_with(filter, interval) {
        return false;
    }
    if step_up > 0.0
        && prism.interval.min_y <= interval.min_y + 1.0e-4
        && prism.interval.max_y - interval.min_y <= step_up + 1.0e-4
    {
        // Low obstacle top is within the game's step-up allowance.
        return false;
    }
    true
}

fn depenetrate_circle_from_static_with_step_up(
    position: &mut Vec2,
    radius: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
    step_up: f32,
) -> usize {
    let mut count = 0;
    for _ in 0..2 {
        let mut any = false;
        for prism in prisms {
            if !prism_blocks(prism, filter, interval, step_up) {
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

/// Push a circle out of any static prisms it already overlaps.
pub fn depenetrate_circle_from_static(
    position: &mut Vec2,
    radius: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
) -> usize {
    depenetrate_circle_from_static_with_step_up(position, radius, filter, interval, prisms, 0.0)
}

/// Sweep a circle along `velocity * dt` against static prisms and slide along
/// contacted surfaces. Layer filtering happens before every sweep. Restitution
/// defaults to zero (no bounce).
pub fn move_circle_sliding(
    start: Vec2,
    radius: f32,
    velocity: Vec2,
    dt: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
) -> MoveResult {
    move_circle_sliding_with_step_up_and_restitution(
        start, radius, velocity, dt, filter, interval, prisms, 0.0, 0.0,
    )
}

/// Swept sliding movement with a game-provided step-up allowance. Static
/// prisms whose top is no higher than `interval.min_y + step_up` do not block.
/// Restitution defaults to zero (no bounce).
#[allow(clippy::too_many_arguments)]
pub fn move_circle_sliding_with_step_up(
    start: Vec2,
    radius: f32,
    velocity: Vec2,
    dt: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
    step_up: f32,
) -> MoveResult {
    move_circle_sliding_with_step_up_and_restitution(
        start, radius, velocity, dt, filter, interval, prisms, step_up, 0.0,
    )
}

/// Swept sliding movement with restitution against static prisms.
/// `restitution` is clamped to [0, 1] and applied to the normal velocity and
/// remaining normal displacement on each contact.
#[allow(clippy::too_many_arguments)]
pub fn move_circle_sliding_with_restitution(
    start: Vec2,
    radius: f32,
    velocity: Vec2,
    dt: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
    restitution: f32,
) -> MoveResult {
    move_circle_sliding_with_step_up_and_restitution(
        start,
        radius,
        velocity,
        dt,
        filter,
        interval,
        prisms,
        0.0,
        restitution,
    )
}

/// Swept sliding movement with both a step-up allowance and restitution.
/// Restitution is applied only to prisms that pass layer/interval/step-up
/// filtering; contact selection remains deterministic by `toi` then prism id.
#[allow(clippy::too_many_arguments)]
pub fn move_circle_sliding_with_step_up_and_restitution(
    start: Vec2,
    radius: f32,
    velocity: Vec2,
    dt: f32,
    filter: LayerFilter,
    interval: VerticalInterval,
    prisms: &[StaticPrism],
    step_up: f32,
    restitution: f32,
) -> MoveResult {
    let restitution = if restitution.is_finite() {
        restitution.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dt = dt.clamp(0.0, 0.1);
    let mut position = start;
    depenetrate_circle_from_static_with_step_up(
        &mut position,
        radius,
        filter,
        interval,
        prisms,
        step_up,
    );
    let mut velocity = velocity;
    let mut remaining = velocity * dt;
    let mut hits = Vec::new();

    for _ in 0..SLIDE_ITERATIONS {
        if remaining.length_squared() < 1.0e-12 {
            break;
        }
        let mut earliest: Option<(f32, PrismId, collision::SweepHit)> = None;
        for prism in prisms {
            if !prism_blocks(prism, filter, interval, step_up) {
                continue;
            }
            let Some(hit) = sweep_circle_vs_obb(position, radius, remaining, &prism.footprint)
            else {
                continue;
            };
            let better = match earliest {
                None => true,
                Some((best_toi, best_id, _)) => {
                    hit.toi < best_toi - 1.0e-6
                        || ((hit.toi - best_toi).abs() <= 1.0e-6 && prism.id < best_id)
                }
            };
            if better {
                earliest = Some((hit.toi, prism.id, hit));
            }
        }

        let Some((toi, prism_id, hit)) = earliest else {
            position += remaining;
            break;
        };

        let toi = toi.clamp(0.0, 1.0);
        position += remaining * toi;
        let normal_velocity = velocity.dot(hit.normal);
        if normal_velocity < 0.0 {
            velocity -= hit.normal * ((1.0 + restitution) * normal_velocity);
        }
        let leftover = remaining * (1.0 - toi);
        let normal_leftover = leftover.dot(hit.normal);
        remaining = if normal_leftover < 0.0 {
            leftover - hit.normal * ((1.0 + restitution) * normal_leftover)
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
    step_dynamic_against_static_with_step_up(body, dt, prisms, 0.0)
}

/// Advance one body using a game-provided step-up allowance.
pub fn step_dynamic_against_static_with_step_up(
    body: &mut DynamicBody,
    dt: f32,
    prisms: &[StaticPrism],
    step_up: f32,
) -> Vec<MoveHit> {
    let dt = dt.clamp(0.0, 0.1);
    let result = move_circle_sliding_with_step_up_and_restitution(
        body.position,
        body.radius,
        body.velocity,
        dt,
        body.filter,
        body.interval,
        prisms,
        step_up,
        body.restitution,
    );
    body.position = result.position;
    body.velocity = result.velocity;
    if !body.kinematic && body.damping > 0.0 {
        let factor = (1.0 - body.damping * dt).max(0.0);
        body.velocity *= factor;
    }
    result.hits
}
