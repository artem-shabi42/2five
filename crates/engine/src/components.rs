//! ECS components used by the engine crate.

use bevy::prelude::Component;
use collision::{LayerFilter, LayerId, LayerMask};
use dynamics::{BodyId, DynamicBody, StaticPrism};
use glam::Vec2;
use height::VerticalInterval;

/// Stable deterministic id assigned to spawned bodies.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableId(pub u64);

/// Circle body state stored as an ECS component.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct PhysicsBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub height: f32,
    pub foot_y: f32,
    pub vertical_velocity: f32,
    pub grounded: bool,
    pub mass: f32,
    pub damping: f32,
    pub kinematic: bool,
    pub layer: LayerId,
    pub layers: LayerMask,
    pub mask: LayerMask,
}

impl PhysicsBody {
    pub fn dynamic(position: Vec2, radius: f32, height: f32, mass: f32, layer: LayerId) -> Self {
        let mass = mass.max(1.0e-6);
        Self {
            position,
            velocity: Vec2::ZERO,
            radius,
            height,
            foot_y: 0.0,
            vertical_velocity: 0.0,
            grounded: true,
            mass,
            damping: 0.0,
            kinematic: false,
            layer,
            layers: layer.bit(),
            mask: layer.bit(),
        }
    }

    pub fn kinematic(position: Vec2, radius: f32, height: f32, layer: LayerId) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            radius,
            height,
            foot_y: 0.0,
            vertical_velocity: 0.0,
            grounded: true,
            mass: 0.0,
            damping: 0.0,
            kinematic: true,
            layer,
            layers: layer.bit(),
            mask: layer.bit(),
        }
    }

    pub fn with_foot_y(mut self, foot_y: f32) -> Self {
        self.foot_y = foot_y;
        self
    }

    pub fn with_velocity(mut self, velocity: Vec2) -> Self {
        self.velocity = velocity;
        self
    }

    pub fn with_damping(mut self, damping: f32) -> Self {
        self.damping = damping.max(0.0);
        self
    }

    pub fn with_mask(mut self, mask: LayerMask) -> Self {
        self.mask = mask;
        self
    }

    /// Give this body a multi-layer collider membership mask.
    pub fn with_layers(mut self, layers: LayerMask) -> Self {
        let previous = self.layers;
        self.layers = layers;
        if self.mask == previous {
            self.mask = layers;
        }
        self
    }

    pub fn filter(&self) -> LayerFilter {
        let mut filter = LayerFilter::from_layers(self.layers, self.mask);
        if self.layers.contains(self.layer) {
            filter.layer = self.layer;
        }
        filter
    }

    pub fn interval(&self) -> VerticalInterval {
        VerticalInterval::new(self.foot_y, self.foot_y + self.height)
    }

    pub fn inv_mass(&self) -> f32 {
        if self.kinematic || self.mass <= 0.0 {
            0.0
        } else {
            1.0 / self.mass
        }
    }

    pub fn to_dynamic_body(&self, id: BodyId) -> DynamicBody {
        let mut body = if self.kinematic {
            DynamicBody::kinematic(
                id,
                self.position,
                self.radius,
                self.filter(),
                self.interval(),
            )
        } else {
            DynamicBody::dynamic(
                id,
                self.position,
                self.radius,
                self.mass,
                self.filter(),
                self.interval(),
            )
        };
        body.velocity = self.velocity;
        body.damping = self.damping;
        body
    }

    pub fn write_from_dynamic(&mut self, body: &DynamicBody) {
        self.position = body.position;
        self.velocity = body.velocity;
        self.layers = body.filter.layers;
        self.mask = body.filter.mask;
    }
}

/// Player/gameplay movement intent consumed by the input system.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveIntent {
    pub direction: Vec2,
    pub speed: f32,
}

impl MoveIntent {
    pub const fn new(direction: Vec2, speed: f32) -> Self {
        Self { direction, speed }
    }
}

/// Static prism attached to an ECS entity.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct StaticCollision(pub StaticPrism);
