//! Bevy plugin wiring commands and fixed-timestep physics systems.

use crate::resources::{EngineStats, HeightMap, HeightSettings, NextStableId, PhysicsSettings};
use bevy::prelude::*;
use std::time::Duration;

/// System sets run in explicit deterministic order inside `FixedUpdate`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicsSet {
    Commands,
    Input,
    Movement,
    Overlap,
    Height,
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
        app.init_resource::<HeightSettings>();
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
                PhysicsSet::Movement,
                PhysicsSet::Overlap,
                PhysicsSet::Height,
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
            crate::systems::apply_move_intent.in_set(PhysicsSet::Input),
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
            crate::systems::update_heights.in_set(PhysicsSet::Height),
        );
        app.add_systems(
            FixedUpdate,
            crate::systems::finalize_tick.in_set(PhysicsSet::Finalize),
        );
    }
}
