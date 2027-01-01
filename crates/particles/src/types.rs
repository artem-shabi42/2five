//! Particle state, collision events and step configuration.

use collision::LayerFilter;
use glam::Vec3;

/// Stable identifier of a static particle collider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParticlePrismId(pub u64);

/// State of one sphere-like particle in the 2.5D world.
///
/// `position` is the particle center in world coordinates: X/Z are the ground
/// plane and Y is height up. `radius` is the XZ collision circle radius; height
/// collisions use the center height against prism tops / the ground plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleBody {
    pub position: Vec3,
    pub velocity: Vec3,
    pub radius: f32,
}

impl ParticleBody {
    pub fn new(position: Vec3, velocity: Vec3, radius: f32) -> Self {
        Self {
            position,
            velocity,
            radius,
        }
    }
}

/// Kind of a particle collision event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ParticleHitKind {
    /// Side wall contact with a static prism in XZ.
    Side,
    /// Landing on the top (`max_y`) of a static prism from above.
    Roof,
    /// Contact with the `ground_y` plane.
    Floor,
}

/// One particle collision event.
///
/// `toi` is the fraction in `[0, 1]` of the swept step from `from` to `to`.
/// `normal` is a unit vector pointing from the obstacle toward the particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleHit {
    pub kind: ParticleHitKind,
    pub point: Vec3,
    pub normal: Vec3,
    pub toi: f32,
    pub collider: Option<ParticlePrismId>,
}

/// Maximum collision events recorded per particle step (stack-allocated).
pub const MAX_HITS_PER_STEP: usize = 8;

const EMPTY_HIT: ParticleHit = ParticleHit {
    kind: ParticleHitKind::Side,
    point: Vec3::ZERO,
    normal: Vec3::Y,
    toi: 0.0,
    collider: None,
};

/// Fixed-capacity collision event list for one particle step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleStepResult {
    hits: [ParticleHit; MAX_HITS_PER_STEP],
    len: usize,
}

impl ParticleStepResult {
    pub const fn empty() -> Self {
        Self {
            hits: [EMPTY_HIT; MAX_HITS_PER_STEP],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn first(&self) -> Option<&ParticleHit> {
        self.as_slice().first()
    }

    pub fn as_slice(&self) -> &[ParticleHit] {
        &self.hits[..self.len]
    }

    pub fn iter(&self) -> impl Iterator<Item = &ParticleHit> {
        self.as_slice().iter()
    }

    pub(crate) fn push(&mut self, hit: ParticleHit) {
        if self.len < MAX_HITS_PER_STEP {
            self.hits[self.len] = hit;
            self.len += 1;
        }
    }
}

impl Default for ParticleStepResult {
    fn default() -> Self {
        Self::empty()
    }
}

/// Parameters for one particle integration/collision step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleStepConfig {
    /// Downward gravity acceleration in m/s² (Y is up).
    pub gravity: f32,
    /// Linear drag coefficient (1/s); velocity is scaled by `max(0, 1 - drag*dt)`.
    pub drag: f32,
    /// Optional floor plane height in Y (`None` disables floor collision).
    pub ground_y: Option<f32>,
    /// Restitution in `[0, 1]` applied to the incoming normal velocity.
    pub restitution: f32,
    /// Fraction of tangential velocity removed on impact in `[0, 1]`.
    pub tangential_damping: f32,
    /// Layer membership/interaction filter for particle collisions.
    pub filter: LayerFilter,
}

impl Default for ParticleStepConfig {
    fn default() -> Self {
        Self {
            gravity: 0.0,
            drag: 0.0,
            ground_y: None,
            restitution: 0.0,
            tangential_damping: 0.0,
            filter: LayerFilter::same_layer(collision::LayerId(0)),
        }
    }
}
