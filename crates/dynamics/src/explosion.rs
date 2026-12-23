//! Layer-filtered radial impulses and explosions.

use crate::body::{BodyId, DynamicBody};
use collision::{LayerFilter, LayerMask};
use glam::Vec2;
use height::VerticalInterval;
use std::collections::HashMap;

/// Distance falloff mode used by explosions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Falloff {
    /// Linearly decreasing magnitude from 1 at center to 0 at radius.
    Linear,
}

/// Explosion definition in the XZ plane with a vertical interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Explosion {
    pub center: Vec2,
    pub radius: f32,
    pub strength: f32,
    pub filter: LayerFilter,
    pub vertical: VerticalInterval,
    pub falloff: Falloff,
}

impl Explosion {
    pub fn new(
        center: Vec2,
        radius: f32,
        strength: f32,
        filter: LayerFilter,
        vertical: VerticalInterval,
    ) -> Self {
        Self {
            center,
            radius,
            strength,
            filter,
            vertical,
            falloff: Falloff::Linear,
        }
    }

    /// Explosion/radial query that intentionally hits several layers.
    pub fn multi_layer(
        center: Vec2,
        radius: f32,
        strength: f32,
        layers: LayerMask,
        vertical: VerticalInterval,
    ) -> Self {
        Self::new(
            center,
            radius,
            strength,
            LayerFilter::multi(layers),
            vertical,
        )
    }
}

/// One body affected by an explosion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExplosionHit {
    pub body_id: BodyId,
    pub impulse: Vec2,
    pub distance: f32,
}

/// Compute the impulse vector and distance for a position, if in range.
pub fn explosion_impulse_at(explosion: &Explosion, position: Vec2) -> Option<(Vec2, f32)> {
    if !explosion.radius.is_finite() || explosion.radius <= 0.0 {
        return None;
    }
    let delta = position - explosion.center;
    let distance = delta.length();
    if distance >= explosion.radius {
        return None;
    }
    let direction = if distance > 1.0e-6 {
        delta / distance
    } else {
        Vec2::X
    };
    let factor = match explosion.falloff {
        Falloff::Linear => (1.0 - distance / explosion.radius).clamp(0.0, 1.0),
    };
    Some((direction * (explosion.strength * factor), distance))
}

/// Radial query returning affected bodies sorted deterministically by body id.
pub fn explosion_hits(bodies: &[DynamicBody], explosion: &Explosion) -> Vec<ExplosionHit> {
    let mut sorted: Vec<&DynamicBody> = bodies.iter().collect();
    sorted.sort_by_key(|body| body.id);
    let mut hits = Vec::new();
    for body in sorted {
        if !body.filter.interacts(explosion.filter) || !body.interval.overlaps(&explosion.vertical)
        {
            continue;
        }
        let Some((impulse, distance)) = explosion_impulse_at(explosion, body.position) else {
            continue;
        };
        hits.push(ExplosionHit {
            body_id: body.id,
            impulse,
            distance,
        });
    }
    hits
}

/// Apply an explosion to all eligible bodies and return its hits.
pub fn apply_explosion(bodies: &mut [DynamicBody], explosion: &Explosion) -> Vec<ExplosionHit> {
    let hits = explosion_hits(bodies, explosion);
    let mut index_by_id = HashMap::with_capacity(bodies.len());
    for (index, body) in bodies.iter().enumerate() {
        index_by_id.insert(body.id, index);
    }
    for hit in &hits {
        if let Some(&index) = index_by_id.get(&hit.body_id) {
            bodies[index].apply_impulse(hit.impulse);
        }
    }
    logging::debug!(
        "explosion at {:?} affected {} body/bodies",
        explosion.center,
        hits.len()
    );
    hits
}

/// Convenience wrapper for a linear-falloff radial impulse query.
pub fn radial_impulse(
    bodies: &mut [DynamicBody],
    center: Vec2,
    radius: f32,
    strength: f32,
    filter: LayerFilter,
    vertical: VerticalInterval,
) -> Vec<ExplosionHit> {
    let explosion = Explosion::new(center, radius, strength, filter, vertical);
    apply_explosion(bodies, &explosion)
}
