//! ECS message types for queued engine commands.

use bevy::prelude::{Entity, Message};
use collision::{LayerId, LayerMask, Obb};
use glam::Vec2;
use height::VerticalInterval;

/// Select a body by ECS entity or stable simulation id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyRef {
    Entity(Entity),
    StableId(u64),
}

/// Queue spawning a circle body.
#[derive(Message, Clone, Debug)]
pub struct SpawnBody {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub height: f32,
    pub foot_y: f32,
    pub mass: f32,
    pub damping: f32,
    pub kinematic: bool,
    pub layer: LayerId,
    pub layers: Option<LayerMask>,
    pub mask: Option<LayerMask>,
    /// Insert the `Gravity` marker component on this body.
    pub gravity: bool,
    pub grounded: bool,
}

impl SpawnBody {
    pub fn dynamic(position: Vec2, radius: f32, height: f32, mass: f32, layer: LayerId) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            radius,
            height,
            foot_y: 0.0,
            mass,
            damping: 0.0,
            kinematic: false,
            layer,
            layers: None,
            mask: None,
            gravity: false,
            grounded: true,
        }
    }

    pub fn kinematic(position: Vec2, radius: f32, height: f32, layer: LayerId) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            radius,
            height,
            foot_y: 0.0,
            mass: 1.0,
            damping: 0.0,
            kinematic: true,
            layer,
            layers: None,
            mask: None,
            gravity: false,
            grounded: true,
        }
    }

    pub fn with_velocity(mut self, velocity: Vec2) -> Self {
        self.velocity = velocity;
        self
    }

    pub fn with_foot_y(mut self, foot_y: f32) -> Self {
        self.foot_y = foot_y;
        self
    }

    pub fn with_damping(mut self, damping: f32) -> Self {
        self.damping = damping;
        self
    }

    pub fn with_mask(mut self, mask: LayerMask) -> Self {
        self.mask = Some(mask);
        self
    }

    /// Set an explicit multi-layer collider membership override.
    pub fn with_layers(mut self, layers: LayerMask) -> Self {
        self.layers = Some(layers);
        self
    }

    /// Insert the `Gravity` marker so the gravity system handles this body.
    pub fn with_gravity(mut self) -> Self {
        self.gravity = true;
        self
    }

    pub fn with_mass(mut self, mass: f32) -> Self {
        self.mass = mass.max(1.0e-6);
        self
    }

    pub fn with_grounded(mut self, grounded: bool) -> Self {
        self.grounded = grounded;
        self
    }
}

/// Queue spawning a static prism.
#[derive(Message, Clone, Debug)]
pub struct SpawnPrism {
    pub footprint: Obb,
    pub interval: VerticalInterval,
    pub layer: LayerId,
    pub layers: Option<LayerMask>,
    pub mask: Option<LayerMask>,
}

impl SpawnPrism {
    pub fn from_rect(
        center: Vec2,
        half_extents: Vec2,
        interval: VerticalInterval,
        layer: LayerId,
    ) -> Self {
        Self {
            footprint: Obb::new(center, half_extents, 0.0),
            interval,
            layer,
            layers: None,
            mask: None,
        }
    }

    pub fn from_obb(footprint: Obb, interval: VerticalInterval, layer: LayerId) -> Self {
        Self {
            footprint,
            interval,
            layer,
            layers: None,
            mask: None,
        }
    }

    pub fn with_mask(mut self, mask: LayerMask) -> Self {
        self.mask = Some(mask);
        self
    }

    /// Set a multi-layer collider membership mask.
    pub fn with_layers(mut self, layers: LayerMask) -> Self {
        self.layers = Some(layers);
        self
    }
}

/// Queue teleporting a body to an XZ position and optional height.
#[derive(Message, Clone, Copy, Debug)]
pub struct TeleportBody {
    pub body: BodyRef,
    pub position: Vec2,
    pub foot_y: Option<f32>,
    pub clear_velocity: bool,
}

/// Queue an explicit layer transition (optionally also moving in XZ).
#[derive(Message, Clone, Copy, Debug)]
pub struct TransitionLayer {
    pub body: BodyRef,
    pub target_layer: LayerId,
    pub position: Option<Vec2>,
    pub foot_y: Option<f32>,
    pub clear_velocity: bool,
}

/// Queue applying a physics impulse to a body.
#[derive(Message, Clone, Copy, Debug)]
pub struct ApplyImpulse {
    pub body: BodyRef,
    pub impulse: Vec2,
}

/// Queue a layer-filtered radial explosion.
#[derive(Message, Clone, Copy, Debug)]
pub struct Explode {
    pub center: Vec2,
    pub radius: f32,
    pub strength: f32,
    pub layer: LayerId,
    pub layers: Option<LayerMask>,
    pub mask: Option<LayerMask>,
    pub vertical: VerticalInterval,
}

impl Explode {
    pub fn new(
        center: Vec2,
        radius: f32,
        strength: f32,
        layer: LayerId,
        vertical: VerticalInterval,
    ) -> Self {
        Self {
            center,
            radius,
            strength,
            layer,
            layers: None,
            mask: None,
            vertical,
        }
    }

    /// Explosion query covering several layers at once.
    pub fn multi_layer(
        center: Vec2,
        radius: f32,
        strength: f32,
        layers: LayerMask,
        vertical: VerticalInterval,
    ) -> Self {
        Self {
            center,
            radius,
            strength,
            layer: layers.first_layer(),
            layers: Some(layers),
            mask: None,
            vertical,
        }
    }

    /// Set multi-layer membership/mask; the default mask matches these layers.
    pub fn with_layers(mut self, layers: LayerMask) -> Self {
        self.layer = layers.first_layer();
        self.layers = Some(layers);
        self
    }
}
