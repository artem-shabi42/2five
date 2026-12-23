mod components;
mod messages;
mod plugin;
mod resources;
mod systems;

pub use components::{Gravity, PhysicsBody, StableId, StaticCollision, SurfaceState};
pub use messages::{
    ApplyImpulse, BodyRef, Explode, MoveBody, SpawnBody, SpawnPrism, TransitionLayer,
};
pub use plugin::{EnginePlugin, PhysicsSet};
pub use resources::{EngineStats, HeightMap, NextStableId, PhysicsSettings};
