//! Particle integration and swept collisions against static prisms / floor.

use collision::{circle_overlaps_obb, Collider, LayerFilter};
use glam::{Vec2, Vec3};
use height::VerticalInterval;

use crate::grid::swept_circle_aabb;
use crate::space::{ParticlePrism, ParticleSpace};
use crate::types::{
    ParticleBody, ParticleHit, ParticleHitKind, ParticleStepConfig, ParticleStepResult,
    MAX_HITS_PER_STEP,
};

const TOI_EPS: f32 = 1.0e-6;
const SURFACE_EPS: f32 = 1.0e-4;
const SIDE_TOLERANCE: f32 = 0.05;

/// Result of a single swept-particle query with broad-phase statistics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSweep {
    pub hit: Option<ParticleHit>,
    pub candidates_checked: usize,
}

impl ParticleSpace {
    pub(crate) fn sweep_internal(
        &self,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: LayerFilter,
        ground_y: Option<f32>,
    ) -> ParticleSweep {
        if !from.is_finite() || !to.is_finite() || !radius.is_finite() || radius <= 0.0 {
            return ParticleSweep {
                hit: None,
                candidates_checked: 0,
            };
        }
        if (to - from).length_squared() <= 1.0e-16 {
            return ParticleSweep {
                hit: None,
                candidates_checked: 0,
            };
        }
        let mut best = floor_hit(from, to, ground_y);
        let mut candidates_checked = 0usize;
        let aabb = swept_circle_aabb(Vec2::new(from.x, from.z), Vec2::new(to.x, to.z), radius);
        self.grid_candidates(filter, aabb, |index| {
            candidates_checked += 1;
            let Some(prism) = self.prism(index) else {
                return;
            };
            if !prism.filter.interacts(filter) {
                return;
            }
            if let Some(hit) = prism_hit(prism, from, to, radius, filter) {
                if is_better(&hit, best.as_ref()) {
                    best = Some(hit);
                }
            }
        });
        ParticleSweep {
            hit: best,
            candidates_checked,
        }
    }

    /// Convenience wrapper: swept query including optional ground plane.
    pub fn sweep_particle(
        &self,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: LayerFilter,
        ground_y: Option<f32>,
    ) -> Option<ParticleHit> {
        self.sweep_particle_with_stats(from, to, radius, filter, ground_y)
            .hit
    }

    /// Same as `sweep_particle`, also returning broad-phase candidate count.
    pub fn sweep_particle_with_stats(
        &self,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: LayerFilter,
        ground_y: Option<f32>,
    ) -> ParticleSweep {
        self.sweep_internal(from, to, radius, filter, ground_y)
    }

    /// Integrate velocity/gravity/drag and resolve static collisions for one step.
    /// Returns up to `MAX_HITS_PER_STEP` events without heap allocation.
    pub fn step_particle(
        &self,
        body: &mut ParticleBody,
        dt: f32,
        config: &ParticleStepConfig,
    ) -> ParticleStepResult {
        let mut result = ParticleStepResult::empty();
        if !dt.is_finite()
            || dt <= 0.0
            || !body.position.is_finite()
            || !body.velocity.is_finite()
            || !body.radius.is_finite()
            || body.radius <= 0.0
        {
            return result;
        }
        let restitution = unit(config.restitution);
        let tangent_keep = 1.0 - unit(config.tangential_damping);
        let gravity = if config.gravity.is_finite() {
            config.gravity
        } else {
            0.0
        };
        let drag = if config.drag.is_finite() && config.drag > 0.0 {
            config.drag
        } else {
            0.0
        };
        let ground_y = config.ground_y.filter(|y| y.is_finite());
        let drag_factor = (1.0 - drag * dt).max(0.0);
        body.velocity.x *= drag_factor;
        body.velocity.z *= drag_factor;
        body.velocity.y = body.velocity.y * drag_factor - gravity * dt;
        if !body.velocity.is_finite() {
            body.velocity = Vec3::ZERO;
            return result;
        }
        let mut remaining = dt;
        for _ in 0..MAX_HITS_PER_STEP {
            if remaining <= 0.0 {
                break;
            }
            let from = body.position;
            let to = from + body.velocity * remaining;
            if !to.is_finite() {
                body.velocity = Vec3::ZERO;
                break;
            }
            let sweep = self.sweep_internal(from, to, body.radius, config.filter, ground_y);
            let Some(hit) = sweep.hit else {
                body.position = to;
                break;
            };
            let toi = hit.toi.clamp(0.0, 1.0);
            let center_at_hit = from + (to - from) * toi;
            let normal = hit.normal.normalize_or_zero();
            body.position = center_at_hit + normal * SURFACE_EPS;
            let vn = body.velocity.dot(normal);
            if vn < 0.0 {
                let tangent = body.velocity - normal * vn;
                let bounce = -vn * restitution;
                body.velocity = tangent * tangent_keep + normal * bounce;
            }
            result.push(hit);
            remaining *= (1.0 - toi).max(0.0);
            if toi <= TOI_EPS && vn >= 0.0 {
                break;
            }
        }
        result
    }
}

fn unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn is_better(candidate: &ParticleHit, current: Option<&ParticleHit>) -> bool {
    let Some(current) = current else {
        return true;
    };
    if candidate.toi < current.toi - TOI_EPS {
        return true;
    }
    if (candidate.toi - current.toi).abs() <= TOI_EPS {
        let c_key = (
            candidate.collider.map_or(u64::MAX, |id| id.0),
            kind_rank(candidate.kind),
        );
        let b_key = (
            current.collider.map_or(u64::MAX, |id| id.0),
            kind_rank(current.kind),
        );
        return c_key < b_key;
    }
    false
}

fn kind_rank(kind: ParticleHitKind) -> u8 {
    match kind {
        ParticleHitKind::Roof => 0,
        ParticleHitKind::Side => 1,
        ParticleHitKind::Floor => 2,
    }
}

fn floor_hit(from: Vec3, to: Vec3, ground_y: Option<f32>) -> Option<ParticleHit> {
    let ground_y = ground_y.filter(|y| y.is_finite())?;
    let dy = to.y - from.y;
    let t = if dy < 0.0 && from.y >= ground_y && to.y <= ground_y {
        ((ground_y - from.y) / dy).clamp(0.0, 1.0)
    } else if from.y < ground_y && dy < 0.0 {
        0.0
    } else {
        return None;
    };
    let x = from.x + (to.x - from.x) * t;
    let z = from.z + (to.z - from.z) * t;
    Some(ParticleHit {
        kind: ParticleHitKind::Floor,
        point: Vec3::new(x, ground_y, z),
        normal: Vec3::Y,
        toi: t,
        collider: None,
    })
}

fn side_active(interval: VerticalInterval, y: f32, tolerance: f32) -> bool {
    y >= interval.min_y - tolerance && y <= interval.max_y + tolerance
}

fn prism_hit(
    prism: &ParticlePrism,
    from: Vec3,
    to: Vec3,
    radius: f32,
    filter: LayerFilter,
) -> Option<ParticleHit> {
    let delta = to - from;
    let mut best: Option<ParticleHit> = None;
    let from_xz = Vec2::new(from.x, from.z);
    let delta_xz = Vec2::new(delta.x, delta.z);
    if delta_xz.length_squared() > 1.0e-12 {
        let collider = Collider::obb(prism.footprint, prism.filter);
        if let Some(hit) = collider.sweep_circle(from_xz, radius, delta_xz, filter) {
            let t = hit.toi.clamp(0.0, 1.0);
            let y = from.y + delta.y * t;
            if side_active(prism.interval, y, SIDE_TOLERANCE) {
                let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.y);
                if normal.length_squared() > 0.0 {
                    let side = ParticleHit {
                        kind: ParticleHitKind::Side,
                        point: Vec3::new(hit.point.x, y, hit.point.y),
                        normal: normal.normalize(),
                        toi: t,
                        collider: Some(prism.id),
                    };
                    if is_better(&side, best.as_ref()) {
                        best = Some(side);
                    }
                }
            }
        }
    }
    let top = prism.interval.max_y;
    if top.is_finite() && from.y >= top && to.y <= top && to.y < from.y {
        let t = ((top - from.y) / (to.y - from.y)).clamp(0.0, 1.0);
        let x = from.x + delta.x * t;
        let z = from.z + delta.z * t;
        if circle_overlaps_obb(Vec2::new(x, z), radius, &prism.footprint) {
            let roof = ParticleHit {
                kind: ParticleHitKind::Roof,
                point: Vec3::new(x, top, z),
                normal: Vec3::Y,
                toi: t,
                collider: Some(prism.id),
            };
            if is_better(&roof, best.as_ref()) {
                best = Some(roof);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::ParticleSpace;
    use crate::types::ParticlePrismId;
    use collision::Obb;

    fn brute_force(
        space: &ParticleSpace,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: LayerFilter,
        ground_y: Option<f32>,
    ) -> Option<ParticleHit> {
        let mut best = floor_hit(from, to, ground_y);
        for prism in space.prisms() {
            if !prism.filter.interacts(filter) {
                continue;
            }
            if let Some(hit) = prism_hit(prism, from, to, radius, filter) {
                if is_better(&hit, best.as_ref()) {
                    best = Some(hit);
                }
            }
        }
        best
    }

    #[test]
    fn broadphase_matches_brute_force_on_a_grid_of_prisms() {
        let mut space = ParticleSpace::with_cell_size(2.0);
        for ix in 0..12 {
            for iz in 0..12 {
                let id = (ix * 12 + iz) as u64 + 1;
                space.add_prism(
                    ParticlePrismId(id),
                    Obb::new(
                        Vec2::new(ix as f32 * 3.0, iz as f32 * 3.0),
                        Vec2::new(0.4, 0.5),
                        0.0,
                    ),
                    VerticalInterval::new(0.0, 2.0),
                    LayerFilter::same_layer(collision::LayerId(0)),
                );
            }
        }
        let filter = LayerFilter::same_layer(collision::LayerId(0));
        let cases = [
            (Vec3::new(-1.0, 0.5, 0.0), Vec3::new(5.0, 0.5, 0.0)),
            (Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, 0.5, 0.0)),
            (Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 9.0, 0.0)),
            (Vec3::new(20.0, 0.5, 20.0), Vec3::new(-10.0, 0.5, 0.0)),
            (Vec3::new(0.0, 2.5, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        ];
        for (from, to) in cases {
            let fast = space.sweep_internal(from, to, 0.2, filter, Some(0.0)).hit;
            let brute = brute_force(&space, from, to, 0.2, filter, Some(0.0));
            assert_eq!(fast, brute, "from={from:?} to={to:?}");
        }
    }
}
