//! Dynamic circles and static solid prisms.

use collision::{LayerFilter, Obb, Rect};
use glam::Vec2;
use height::VerticalInterval;

/// Stable identifier for a dynamic body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BodyId(pub u64);

/// Stable identifier for a static prism.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PrismId(pub u64);

/// A dynamic circle body in the XZ plane with a vertical interval.
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicBody {
    pub id: BodyId,
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub damping: f32,
    /// Restitution [0, 1] for collisions with static prisms (0 = no bounce).
    pub restitution: f32,
    pub interval: VerticalInterval,
    pub filter: LayerFilter,
    pub kinematic: bool,
}

impl DynamicBody {
    pub fn dynamic(
        id: BodyId,
        position: Vec2,
        radius: f32,
        mass: f32,
        filter: LayerFilter,
        interval: VerticalInterval,
    ) -> Self {
        let mass = mass.max(1.0e-6);
        Self {
            id,
            position,
            velocity: Vec2::ZERO,
            radius,
            mass,
            inv_mass: 1.0 / mass,
            damping: 0.0,
            restitution: 0.0,
            interval,
            filter,
            kinematic: false,
        }
    }

    pub fn kinematic(
        id: BodyId,
        position: Vec2,
        radius: f32,
        filter: LayerFilter,
        interval: VerticalInterval,
    ) -> Self {
        Self {
            id,
            position,
            velocity: Vec2::ZERO,
            radius,
            mass: 0.0,
            inv_mass: 0.0,
            damping: 0.0,
            restitution: 0.0,
            interval,
            filter,
            kinematic: true,
        }
    }

    pub fn with_velocity(mut self, velocity: Vec2) -> Self {
        self.velocity = velocity;
        self
    }

    pub fn with_damping(mut self, damping: f32) -> Self {
        self.damping = damping.max(0.0);
        self
    }

    /// Set restitution for static-prism collisions, clamped to [0, 1].
    /// Non-finite values fall back to 0 (no bounce).
    pub fn with_restitution(mut self, restitution: f32) -> Self {
        self.restitution = if restitution.is_finite() {
            restitution.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    pub fn with_interval(mut self, interval: VerticalInterval) -> Self {
        self.interval = interval;
        self
    }

    /// Apply an impulse: velocity change equals `impulse * inverse_mass`.
    pub fn apply_impulse(&mut self, impulse: Vec2) {
        if self.inv_mass > 0.0 {
            self.velocity += impulse * self.inv_mass;
        }
    }

    pub fn layer(&self) -> collision::LayerId {
        self.filter.layer
    }

    /// Full membership mask (may span several layers).
    pub fn layers(&self) -> collision::LayerMask {
        self.filter.layers
    }
}

/// Static solid prism: OBB footprint + vertical interval + layer filter.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticPrism {
    pub id: PrismId,
    pub footprint: Obb,
    pub interval: VerticalInterval,
    pub filter: LayerFilter,
}

impl StaticPrism {
    pub fn new(
        id: PrismId,
        footprint: Obb,
        interval: VerticalInterval,
        filter: LayerFilter,
    ) -> Self {
        Self {
            id,
            footprint,
            interval,
            filter,
        }
    }

    pub fn from_rect(
        id: PrismId,
        rect: Rect,
        interval: VerticalInterval,
        filter: LayerFilter,
    ) -> Self {
        Self::new(id, Obb::from_rect(rect), interval, filter)
    }

    /// Layer and vertical filtering must pass before any narrow-phase test.
    pub fn collides_with(&self, filter: LayerFilter, interval: VerticalInterval) -> bool {
        self.filter.interacts(filter) && self.interval.overlaps(&interval)
    }
}
