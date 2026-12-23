//! Bevy plugin wiring commands and fixed-timestep physics systems.

use crate::resources::{EngineStats, HeightMap, NextStableId, PhysicsSettings};
use bevy::prelude::*;
use std::time::Duration;

/// System sets run in explicit deterministic order inside `FixedUpdate`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicsSet {
    /// Engine commands (spawn, teleport, impulses, explosions).
    Commands,
    /// Game-owned input/forces slot; the engine runs no systems here.
    Input,
    /// Engine ground friction and viscosity applied to velocity.
    SurfaceForces,
    /// Engine swept XZ movement and static collisions.
    Movement,
    /// Engine circle-circle overlap response.
    Overlap,
    /// Engine gravity for entities carrying `Gravity`.
    Gravity,
    /// Engine height support, layer bands and `SurfaceState`.
    Support,
    Finalize,
}

/// Bevy integration plugin for the 2five engine.
#[derive(Clone, Copy, Debug)]
pub struct EnginePlugin {
    pub fixed_hz: u32,
}

impl Default for EnginePlugin {
    fn default() -> Self {
        Self { fixed_hz: 60 }
    }
}

impl EnginePlugin {
    pub fn with_fixed_hz(fixed_hz: u32) -> Self {
        Self {
            fixed_hz: fixed_hz.max(1),
        }
    }
}

impl Plugin for EnginePlugin {
    fn build(&self, app: &mut App) {
        let timestep = 1.0 / self.fixed_hz.max(1) as f64;
        app.insert_resource(Time::<Fixed>::from_duration(Duration::from_secs_f64(
            timestep,
        )));
        app.init_resource::<HeightMap>();
        app.init_resource::<PhysicsSettings>();
        app.init_resource::<EngineStats>();
        app.insert_resource(NextStableId::new());

        app.add_message::<crate::messages::SpawnBody>();
        app.add_message::<crate::messages::SpawnPrism>();
        app.add_message::<crate::messages::TeleportBody>();
        app.add_message::<crate::messages::TransitionLayer>();
        app.add_message::<crate::messages::ApplyImpulse>();
        app.add_message::<crate::messages::Explode>();

        app.configure_sets(
            FixedUpdate,
            (
                PhysicsSet::Commands,
                PhysicsSet::Input,
                PhysicsSet::SurfaceForces,
                PhysicsSet::Movement,
                PhysicsSet::Overlap,
                PhysicsSet::Gravity,
                PhysicsSet::Support,
                PhysicsSet::Finalize,
            )
                .chain(),
        );

        app.add_systems(
            FixedUpdate,
            (
                crate::systems::apply_spawn_bodies,
                crate::systems::apply_spawn_prisms,
                crate::systems::apply_teleports,
                crate::systems::apply_layer_transitions,
                crate::systems::apply_impulses,
                crate::systems::apply_explosions,
            )
                .chain()
                .in_set(PhysicsSet::Commands),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::apply_surface_forces.in_set(PhysicsSet::SurfaceForces),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::move_bodies.in_set(PhysicsSet::Movement),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::resolve_overlaps.in_set(PhysicsSet::Overlap),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::apply_gravity.in_set(PhysicsSet::Gravity),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::resolve_support.in_set(PhysicsSet::Support),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::finalize_tick.in_set(PhysicsSet::Finalize),
        );
    }
}
