//! ECS components used by the engine crate.

use bevy::prelude::Component;
use collision::{LayerFilter, LayerId, LayerMask};
use dynamics::{BodyId, DynamicBody, StaticPrism};
use glam::Vec2;
use height::{LayerBands, SurfaceMaterial, VerticalInterval};

/// Stable deterministic id assigned to spawned bodies.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableId(pub u64);

/// Marker component: entities with `Gravity` fall under the configured
/// gravity acceleration when they are not grounded. Mass is ignored.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gravity;

/// Height information written by the engine every fixed tick for other
/// systems (for example a model-placement system).
#[derive(Component, Clone, Debug, PartialEq)]
pub struct SurfaceState {
    /// Current collider bottom height in world units.
    pub collision_y: f32,
    /// Model/visual feet height, including visual-only elevations when grounded.
    pub visual_y: f32,
    /// Active support/band layer.
    pub layer: LayerId,
    /// Multi-layer membership derived from the collider vertical interval.
    pub layers: LayerMask,
    pub grounded: bool,
    pub material: SurfaceMaterial,
}

impl Default for SurfaceState {
    fn default() -> Self {
        Self {
            collision_y: 0.0,
            visual_y: 0.0,
            layer: LayerId(0),
            layers: LayerMask::from_layer(LayerId(0)),
            grounded: false,
            material: SurfaceMaterial::default(),
        }
    }
}

impl SurfaceState {
    pub fn from_body(body: &PhysicsBody) -> Self {
        Self {
            collision_y: body.foot_y,
            visual_y: body.foot_y,
            layer: body.layer,
            layers: body.layers,
            grounded: body.grounded,
            material: SurfaceMaterial::default(),
        }
    }
}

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
    /// Optional explicit membership override; `None` derives membership from
    /// the collider interval and the configured layer bands.
    pub layers_override: Option<LayerMask>,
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
            mask: LayerMask::ALL,
            layers_override: None,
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
            mass: 1.0,
            damping: 0.0,
            kinematic: true,
            layer,
            layers: layer.bit(),
            mask: LayerMask::ALL,
            layers_override: None,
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

    /// Give this body an explicit multi-layer membership override. Without
    /// this, membership is derived from the collider interval and layer bands.
    pub fn with_layers(mut self, layers: LayerMask) -> Self {
        self.layers = layers;
        self.layers_override = Some(layers);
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

    pub fn filter(&self) -> LayerFilter {
        let mut filter = LayerFilter::from_layers(self.layers, self.mask);
        if self.layers.contains(self.layer) {
            filter.layer = self.layer;
        }
        filter
    }

    /// Layers this body can interact with for support and gravity queries:
    /// its membership and active primary layer, limited by its interaction
    /// mask. An explicitly empty mask therefore matches no layer.
    pub(crate) fn interaction_layers(&self) -> LayerMask {
        if self.layers.is_empty() {
            return LayerMask::EMPTY;
        }
        self.layers.union(self.layer.bit()).intersection(self.mask)
    }

    /// Refresh membership from the configured layer bands or an explicit
    /// override and keep the primary layer inside the membership.
    pub(crate) fn refresh_membership(&mut self, bands: &LayerBands) {
        self.layers = self
            .layers_override
            .unwrap_or_else(|| bands.layers_for_interval(&self.interval()));
        if !self.layers.contains(self.layer) {
            self.layer = self.layers.first_layer();
        }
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

/// Static prism attached to an ECS entity.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct StaticCollision(pub StaticPrism);
